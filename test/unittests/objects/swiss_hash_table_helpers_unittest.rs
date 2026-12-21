// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-hash-table-helpers-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::tuple::tuple_1_2;
use crate::lib::vector::vector;
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::src::objects::swiss_hash_table_helpers::{
    BitMask, DELETED, EMPTY, GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill, SENTINEL,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are, elements_are_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_2_matchers, elements_are_with_6_matchers, elements_are_with_matcher, expect_that_2,
    expect_that_6, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp, expect_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_11, Construct_12, Construct_13, TypeParameterizedTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types2;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] SwissTableGroupTest<T>, base: Test);

impl SwissTableGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE));
    }
}

impl<T: Copy> SwissTableGroupTest<T> {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

impl SwissTableGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE));
    }
}

impl SwissTableGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestVtable<T> {
    pub destroy: unsafe fn(*mut SwissTableGroupTest<T>),
    pub delete: unsafe fn(*mut SwissTableGroupTest<T>),
    pub set_up: unsafe fn(*mut SwissTableGroupTest<T>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTest<T>),
    pub test_body: unsafe fn(*mut SwissTableGroupTest<T>),
    pub setup: unsafe fn(*mut SwissTableGroupTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub static SWISS_TABLE_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupPortableImpl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupSse2Impl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestVtable::<GroupSse2Polyfill> {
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
        _of: PhantomData,
    },
},));

// Tests imported from Abseil's raw_hash_set_test.cc, modified to be
// parameterized.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>, base: SwissTableGroupTest<gtest_TypeParam_>);

impl SwissTableGroupTestEmptyGroupTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE));
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(&self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                expect_false!(GroupPortableImpl::new(EMPTY_GROUP.p().cast()).match_(h));
            }
            h = h.wrapping_add(1);
        }
    }
}

impl<gtest_TypeParam_: Copy> SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { SwissTableGroupTest::<gtest_TypeParam_>::destroy(self); }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE));
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(&self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                expect_false!(GroupSse2Impl::new(EMPTY_GROUP.p().cast()).match_(h));
            }
            h = h.wrapping_add(1);
        }
    }
}

impl SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE));
        // Tests imported from Abseil's raw_hash_set_test.cc, modified to be
        // parameterized.
    }

    pub unsafe fn test_body(&self) {
        let mut h: u8 = 0;
        while h != 128 {
            {
                expect_false!(GroupSse2Polyfill::new(EMPTY_GROUP.p().cast()).match_(h));
            }
            h = h.wrapping_add(1);
        }
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_empty_group_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 31));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names());
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>,
            SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>,
            SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>,
        >(a, t_2.p(), c"SwissTableGroupTest".p(), c"EmptyGroup".p(), 0, t_3)
    };
}

rt::forward!(SwissTableGroupTestEmptyGroupTest<GroupPortableImpl> as Construct_11: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestEmptyGroupTest<GroupSse2Impl> as Construct_11: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill> as Construct_11: construct(&self) = Self::construct);

pub static EMPTY_GROUP: rt::Const<[i8; 16]> = rt::Const::new([
    SENTINEL, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupPortableImpl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupSse2Impl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestEmptyGroupTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestEmptyGroupTestVtable::<GroupSse2Polyfill> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SwissTableGroupTestMatchTest<gtest_TypeParam_>, base: SwissTableGroupTest<gtest_TypeParam_>);

impl SwissTableGroupTestMatchTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupPortableImpl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_2!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(0)), elements_are(), BitMask<usize, 8, 3>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 43);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(1, 11, 12, 13, 14, 15)).call_2::<BitMask<usize, 8, 3>, i32, (), 0>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            44,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(3, 10)).call_2::<BitMask<usize, 8, 3>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(3)".p(), Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(3))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            45,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(5, 9)).call_2::<BitMask<usize, 8, 3>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(5)".p(), Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(5))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            46,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(7)), elements_are_with_2_matchers::<_, TupleI32I32>(7, 8), BitMask<usize, 8, 3>, c"TypeParam{group}.Match(7)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 47);
        } else if GroupPortableImpl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_2!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(0)), elements_are(), BitMask<usize, 8, 3>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 50);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(1, 5, 7)).call_2::<BitMask<usize, 8, 3>, Matcher<Ptr<i32>, i32>, i32, 3>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            51,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_(2)), elements_are_with_2_matchers::<_, TupleI32I32>(2, 4), BitMask<usize, 8, 3>, c"TypeParam{group}.Match(2)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 52);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupPortableImpl::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        54,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

impl<gtest_TypeParam_: Copy> SwissTableGroupTestMatchTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { SwissTableGroupTest::<gtest_TypeParam_>::destroy(self); }
}

impl SwissTableGroupTestMatchTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupSse2Impl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_2!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(0)), elements_are(), BitMask<u32, 16>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 43);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(1, 11, 12, 13, 14, 15)).call_2::<BitMask<u32, 16>, i32, (), 0>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            44,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(3, 10)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(3)".p(), Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(3))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            45,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(5, 9)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(5)".p(), Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(5))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            46,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(7)), elements_are_with_2_matchers::<_, TupleI32I32>(7, 8), BitMask<u32, 16>, c"TypeParam{group}.Match(7)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 47);
        } else if GroupSse2Impl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_2!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(0)), elements_are(), BitMask<u32, 16>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 50);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(1, 5, 7)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 3>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            51,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_(2)), elements_are_with_2_matchers::<_, TupleI32I32>(2, 4), BitMask<u32, 16>, c"TypeParam{group}.Match(2)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 52);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupSse2Impl::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        54,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

impl SwissTableGroupTestMatchTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupSse2Polyfill::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_2!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(0)), elements_are(), BitMask<u32, 16>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 43);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_6_matchers::<i32>(1, 11, 12, 13, 14, 15)).call_2::<BitMask<u32, 16>, i32, (), 0>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            44,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(3, 10)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(3)".p(), Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(3))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            45,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(5, 9)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 0>(c"TypeParam{group}.Match(5)".p(), Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(5))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            46,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(7)), elements_are_with_2_matchers::<_, TupleI32I32>(7, 8), BitMask<u32, 16>, c"TypeParam{group}.Match(7)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 47);
        } else if GroupSse2Polyfill::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_2!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(0)), elements_are(), BitMask<u32, 16>, c"TypeParam{group}.Match(0)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 50);
            {
                rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(1, 5, 7)).call_2::<BitMask<u32, 16>, Matcher<Ptr<i32>, i32>, i32, 3>(c"TypeParam{group}.Match(1)".p(), Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(1))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                            51,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_that_6!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_(2)), elements_are_with_2_matchers::<_, TupleI32I32>(2, 4), BitMask<u32, 16>, c"TypeParam{group}.Match(2)", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 52);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupSse2Polyfill::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        54,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_match_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 39));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names());
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestMatchTest<GroupSse2Impl>,
            SwissTableGroupTestMatchTest<GroupSse2Polyfill>,
            SwissTableGroupTestMatchTest<GroupPortableImpl>,
        >(a, t_2.p(), c"SwissTableGroupTest".p(), c"Match".p(), 0, t_3)
    };
}

rt::forward!(SwissTableGroupTestMatchTest<GroupPortableImpl> as Construct_13: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestMatchTest<GroupSse2Impl> as Construct_13: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestMatchTest<GroupSse2Polyfill> as Construct_13: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupPortableImpl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupSse2Impl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchTestVtable::<GroupSse2Polyfill> {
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
        _of: PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

rt::derives!([gtest_TypeParam_: Copy] SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>, base: SwissTableGroupTest<gtest_TypeParam_>);

impl SwissTableGroupTestMatchEmptyTest<GroupPortableImpl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupPortableImpl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupPortableImpl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_6!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_empty()), elements_are_with_2_matchers::<_, TupleI32I32>(0, 4), BitMask<usize, 8, 3>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 62);
        } else if GroupPortableImpl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_6!(Ptr::to(&mut GroupPortableImpl::new(group.p().cast()).match_empty()), elements_are_with_matcher::<_, tuple_1_2>(0), BitMask<usize, 8, 3>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 65);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupPortableImpl::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        67,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

impl<gtest_TypeParam_: Copy> SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_> {
    #[inline]
    pub unsafe fn destroy(&self) { SwissTableGroupTest::<gtest_TypeParam_>::destroy(self); }
}

impl SwissTableGroupTestMatchEmptyTest<GroupSse2Impl> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Impl>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupSse2Impl::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_6!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_empty()), elements_are_with_2_matchers::<_, TupleI32I32>(0, 4), BitMask<u32, 16>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 62);
        } else if GroupSse2Impl::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_6!(Ptr::to(&mut GroupSse2Impl::new(group.p().cast()).match_empty()), elements_are_with_matcher::<_, tuple_1_2>(0), BitMask<u32, 16>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 65);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupSse2Impl::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        67,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

impl SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill> {
    #[inline]
    pub unsafe fn construct(&self) {
        SwissTableGroupTest::<GroupSse2Polyfill>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE));
    }

    pub unsafe fn test_body(&self) {
        if GroupSse2Polyfill::WIDTH == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            expect_that_6!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_empty()), elements_are_with_2_matchers::<_, TupleI32I32>(0, 4), BitMask<u32, 16>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 62);
        } else if GroupSse2Polyfill::WIDTH == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            expect_that_6!(Ptr::to(&mut GroupSse2Polyfill::new(group.p().cast()).match_empty()), elements_are_with_matcher::<_, tuple_1_2>(0), BitMask<u32, 16>, c"TypeParam{group}.MatchEmpty()", c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc", 65);
        } else {
            {
                rt::object!(t = Message::construct());
                let a = t
                    .shl_i8_array::<30>(Ptr::new(rt::literal(b"No test coverage for kWidth==\0")))
                    .shl(GroupSse2Polyfill::WIDTH);
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                        67,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
    }
}

pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_swiss_table_group_test_match_empty_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 58));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names());
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestMatchEmptyTest<GroupSse2Impl>,
            SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill>,
            SwissTableGroupTestMatchEmptyTest<GroupPortableImpl>,
        >(a, t_2.p(), c"SwissTableGroupTest".p(), c"MatchEmpty".p(), 0, t_3)
    };
}

rt::forward!(SwissTableGroupTestMatchEmptyTest<GroupPortableImpl> as Construct_12: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestMatchEmptyTest<GroupSse2Impl> as Construct_12: construct(&self) = Self::construct);
rt::forward!(SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill> as Construct_12: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_PORTABLE_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupPortableImpl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupPortableImpl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_IMPL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Impl>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Impl> {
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
        _of: PhantomData,
    },
},));

pub static SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_TEST_GROUP_SSE2_POLYFILL_VTABLE: rt::Const<(
    rt::VTable<SwissTableGroupTestMatchEmptyTestVtable<GroupSse2Polyfill>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissTableGroupTestMatchEmptyTestVtable::<GroupSse2Polyfill> {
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
        _of: PhantomData,
    },
},));
