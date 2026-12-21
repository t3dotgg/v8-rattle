// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/small-vector-unittest.cc

use crate::include::v8_maybe::New;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, expect_eq, expect_eq_2, expect_eq_6, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrSmallVectorTestAccessorsNonTrivialTest, UniquePtrSmallVectorTestAccessorsTrivialTest,
    UniquePtrSmallVectorTestAssignNonTrivialTest, UniquePtrSmallVectorTestAssignTrivialTest,
    UniquePtrSmallVectorTestClearNonTrivialTest, UniquePtrSmallVectorTestClearTrivialTest,
    UniquePtrSmallVectorTestConstructFromListNonTrivialTest, UniquePtrSmallVectorTestConstructFromListTrivialTest,
    UniquePtrSmallVectorTestConstructFromVectorNonTrivialTest, UniquePtrSmallVectorTestConstructFromVectorTrivialTest,
    UniquePtrSmallVectorTestCopyConstructNonTrivialTest, UniquePtrSmallVectorTestCopyConstructTrivialTest,
    UniquePtrSmallVectorTestCopySeparationTest, UniquePtrSmallVectorTestEmplacePopNonTrivialTest,
    UniquePtrSmallVectorTestEmplacePopTrivialTest, UniquePtrSmallVectorTestEraseNonTrivialTest,
    UniquePtrSmallVectorTestEraseOneTrivialTest, UniquePtrSmallVectorTestEraseRangeTrivialTest,
    UniquePtrSmallVectorTestEraseTrivialTest, UniquePtrSmallVectorTestImplicitLifetimeNonTrivialConstructorTest,
    UniquePtrSmallVectorTestInsertIterNonTrivialTest, UniquePtrSmallVectorTestInsertIterTrivialTest,
    UniquePtrSmallVectorTestInsertListNonTrivialTest, UniquePtrSmallVectorTestInsertListTrivialTest,
    UniquePtrSmallVectorTestInsertMultipleNonTrivialTest, UniquePtrSmallVectorTestInsertMultipleTrivialTest,
    UniquePtrSmallVectorTestInsertSimpleNonTrivialTest, UniquePtrSmallVectorTestInsertSimpleTrivialTest,
    UniquePtrSmallVectorTestIteratorsNonTrivialTest, UniquePtrSmallVectorTestIteratorsTrivialTest,
    UniquePtrSmallVectorTestMoveAssignNonTrivialTest, UniquePtrSmallVectorTestMoveAssignTrivialTest,
    UniquePtrSmallVectorTestMoveConstructNonTrivialTest, UniquePtrSmallVectorTestMoveConstructTrivialTest,
    UniquePtrSmallVectorTestNoAssignTest, UniquePtrSmallVectorTestPushPopNonTrivialTest,
    UniquePtrSmallVectorTestPushPopTrivialTest, UniquePtrSmallVectorTestReserveNonTrivialTest,
    UniquePtrSmallVectorTestReserveTrivialTest, UniquePtrSmallVectorTestResizeInitNonTrivialTest,
    UniquePtrSmallVectorTestResizeInitTrivialTest, UniquePtrSmallVectorTestResizeNonTrivialTest,
    UniquePtrSmallVectorTestResizeTrivialTest, UniquePtrSmallVectorTestSimpleConstructNonTrivialTest,
    UniquePtrSmallVectorTestSimpleConstructTrivialTest, UniquePtrSmallVectorTestStackTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::{
    NonTrivial, eq, make_int_list_1000_, make_int_list_1007_, make_int_list_1017_, make_int_list_18_, make_int_list_1_,
    make_int_list_2, make_int_list_8_, make_int_list_impl_0_, make_int_list_impl_10, make_int_list_impl_14,
    make_int_list_impl_15, make_int_list_impl_17_, make_int_list_impl_19, make_int_list_impl_3, make_int_list_impl_3_,
    make_int_list_impl_4, make_int_list_impl_5_, make_int_list_impl_7_, make_int_list_impl_9,
    make_non_trivial_array_10, make_non_trivial_array_14, make_non_trivial_array_15, make_non_trivial_array_19,
    make_non_trivial_array_3, make_non_trivial_array_4, make_non_trivial_array_9, test_accessors_trivial_17,
    test_accessors_trivial_2, test_assign_non_trivial_0_, test_assign_non_trivial_17, test_assign_non_trivial_17_,
    test_clear_trivial_0, test_clear_trivial_10, test_emplace_pop_trivial_10, test_emplace_pop_trivial_17,
    test_erase_range_trivial_0, test_iterators_trivial_17, test_iterators_trivial_2, test_move_assign_non_trivial_0_,
    test_move_assign_non_trivial_17, test_move_assign_non_trivial_17_, test_push_pop_trivial_10,
    test_push_pop_trivial_17,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{integer_sequence_14, integer_sequence_15, integer_sequence_17};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_i32_i32;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    expect_eq_4, expect_le, expect_le_2, expect_le_3, expect_le_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{max, min};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array_0_3;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::stack::stack;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{
    __empty, integer_sequence, integer_sequence_10, integer_sequence_19, integer_sequence_2, integer_sequence_3,
    integer_sequence_4, integer_sequence_5, integer_sequence_7, integer_sequence_9,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{EqUsize, unreachable};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::{NewWithOther, SmallVector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{vector_of_3, vector_of_array, vector_of_initializer_list, vector_of_with_size};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::small_vector::{INLINE_SIZE_10, INLINE_SIZE_4};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{EqHelper, TestSetupShouldBeSpelledSetUp};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
rt::forward!(integer_sequence<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_0_);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_10<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_10);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_14 as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_14);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_15 as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_15);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_17 as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_17_);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_19<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_19);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_2<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_3_);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_3<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_3);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_4<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_4);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_5<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_5_);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_7<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_7_);
#[cfg(feature = "unittests")]
rt::forward!(integer_sequence_9<i32> as MakeIntListImpl: make_int_list_impl(s: Self) -> initializer_list<i32> = make_int_list_impl_9);

pub trait MakeIntListImpl: Sized {
    unsafe fn make_int_list_impl(s: Self) -> initializer_list<i32>;
}

#[inline]
pub unsafe fn make_int_list<T: Copy>() -> initializer_list<i32>
where
    T: MakeIntListImpl,
{
    <T as MakeIntListImpl>::make_int_list_impl(rt::zeroed::<T>())
}

// Tests with vector elements that are trivially constructible/destructible.

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestSimpleConstructTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestSimpleConstructTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestSimpleConstructTrivialTest {
    pub unsafe fn test_body(&self) {
        // A vector with zero capacity.
        {
            rt::object!(v = SmallVector::<i32, 0, i8>::construct());
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                39
            );
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"0UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                40
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 41);
        }
        // An implicitly empty small vector.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct());
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                47
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                48
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 49);
        }
        // An explicitly empty small vector.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(0, rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                55
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                56
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 57);
        }
        // A non-empty, default-initialized small vector.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(5, rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 5),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"5UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                63
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                64
            );
            expect_false_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 65);
        }
        // A non-empty, default-initialized big vector.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(15, rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"15UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                71
            );
            expect_le!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.capacity()),
                c"15UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                72
            );
            expect_false_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 73);
        }
        // A non-empty, explicitly initialized small vector.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_size_and_initial_value::<{ INLINE_SIZE_10 }>(5, Ptr::to(&mut 42), rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 5),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"5UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                79
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                80
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 81);
            expect_eq_2!(
                Ptr::to(&mut 42),
                v.index_mut(3),
                i32,
                i32,
                c"42",
                c"v[3]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                82
            );
        }
        // A non-empty, explicitly initialized big vector.
        rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_size_and_initial_value::<{ INLINE_SIZE_10 }>(15, Ptr::to(&mut 42), rt::zeroed!(allocator<i32>)));
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"15UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            88
        );
        expect_le!(
            Ptr::to(&mut 15),
            Ptr::to(&mut v.capacity()),
            c"15UL",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            89
        );
        expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 90);
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(13),
            i32,
            i32,
            c"42",
            c"v[13]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            91
        );
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleConstructTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 35), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestSimpleConstructTrivialTest>(TestFactoryImpl::<SmallVectorTestSimpleConstructTrivialTest>::new_small_vector_test_simple_construct_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestSimpleConstructTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_TRIVIAL_TEST_VTABLE));
        // Tests with vector elements that are trivially constructible/destructible.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestSimpleConstructTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestSimpleConstructTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestSimpleConstructTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestSimpleConstructTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromListTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestConstructFromListTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromListTrivialTest {
    pub unsafe fn test_body(&self) {
        // Constructor from initializer list, small.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"7UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                99
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                100
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 101);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v.index_mut(5),
                i32,
                i32,
                c"5",
                c"v[5]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                102
            );
        }
        // Constructor from initializer list, big.
        rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_14>(), rt::zeroed!(allocator<i32>)));
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"14UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            108
        );
        expect_le!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v.capacity()),
            c"14UL",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            109
        );
        expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 110);
        expect_eq!(
            Ptr::to(&mut 3),
            v.index_mut(3),
            i32,
            i32,
            c"3",
            c"v[3]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            111
        );
        expect_eq_2!(
            Ptr::to(&mut 11),
            v.index_mut(11),
            i32,
            i32,
            c"11",
            c"v[11]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            112
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_construct_from_list_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructFromListTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 95), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestConstructFromListTrivialTest>(TestFactoryImpl::<SmallVectorTestConstructFromListTrivialTest>::new_small_vector_test_construct_from_list_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromListTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromListTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestConstructFromListTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestConstructFromListTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestConstructFromListTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromVectorTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestConstructFromVectorTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromVectorTrivialTest {
    pub unsafe fn test_body(&self) {
        // Constructor from base::Vector, small.
        {
            rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init_span_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_initializer_list(make_int_list::<integer_sequence_7<i32>>())), rt::zeroed!(allocator<i32>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"7UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                120
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                121
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 122);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v.index_mut(5),
                i32,
                i32,
                c"5",
                c"v[5]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                123
            );
        }
        // Constructor from base::Vector, big.
        rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init_span_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_initializer_list(make_int_list::<integer_sequence_14>())), rt::zeroed!(allocator<i32>)));
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"14UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            129
        );
        expect_le!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v.capacity()),
            c"14UL",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            130
        );
        expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 131);
        expect_eq!(
            Ptr::to(&mut 3),
            v.index_mut(3),
            i32,
            i32,
            c"3",
            c"v[3]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            132
        );
        expect_eq_2!(
            Ptr::to(&mut 11),
            v.index_mut(11),
            i32,
            i32,
            c"11",
            c"v[11]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            133
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_construct_from_vector_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructFromVectorTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 116), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestConstructFromVectorTrivialTest>(TestFactoryImpl::<SmallVectorTestConstructFromVectorTrivialTest>::new_small_vector_test_construct_from_vector_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromVectorTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromVectorTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestConstructFromVectorTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestConstructFromVectorTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestConstructFromVectorTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopyConstructTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestCopyConstructTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestCopyConstructTrivialTest {
    pub unsafe fn test_body(&self) {
        // Copy constructor, small.
        {
            rt::object!(SmallVector<i32, 10>, v1 = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
            rt::object!(SmallVector<i32, 10>, v2 = <SmallVector<i32, 10>>::construct_copy::<{ INLINE_SIZE_10 }>(v1));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"7UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                142
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v1.capacity()),
                usize,
                usize,
                c"10UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                143
            );
            expect_false!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 144);
            expect_eq!(
                Ptr::to(&mut 5),
                v1.index_mut(5),
                i32,
                i32,
                c"5",
                c"v1[5]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                145
            );
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"7UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                146
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v2.capacity()),
                usize,
                usize,
                c"10UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                147
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 148);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v2.index_mut(5),
                i32,
                i32,
                c"5",
                c"v2[5]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                149
            );
        }
        // Copy constructor, big.
        rt::object!(SmallVector<i32, 10>, v1 = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_14>(), rt::zeroed!(allocator<i32>)));
        rt::object!(SmallVector<i32, 10>, v2 = <SmallVector<i32, 10>>::construct_copy::<{ INLINE_SIZE_10 }>(v1));
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v1.size()),
            usize,
            usize,
            c"14UL",
            c"v1.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            156
        );
        expect_le!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v1.capacity()),
            c"14UL",
            c"v1.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            157
        );
        expect_false!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 158);
        expect_eq!(
            Ptr::to(&mut 3),
            v1.index_mut(3),
            i32,
            i32,
            c"3",
            c"v1[3]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            159
        );
        expect_eq!(
            Ptr::to(&mut 11),
            v1.index_mut(11),
            i32,
            i32,
            c"11",
            c"v1[11]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v2.size()),
            usize,
            usize,
            c"14UL",
            c"v2.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            161
        );
        expect_le!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v2.capacity()),
            c"14UL",
            c"v2.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            162
        );
        expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 163);
        expect_eq!(
            Ptr::to(&mut 3),
            v2.index_mut(3),
            i32,
            i32,
            c"3",
            c"v2[3]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            164
        );
        expect_eq_2!(
            Ptr::to(&mut 11),
            v2.index_mut(11),
            i32,
            i32,
            c"11",
            c"v2[11]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            165
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_CONSTRUCT_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_copy_construct_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_COPY_CONSTRUCT_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyConstructTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 137)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 137), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 137), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestCopyConstructTrivialTest>(TestFactoryImpl::<SmallVectorTestCopyConstructTrivialTest>::new_small_vector_test_copy_construct_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestCopyConstructTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_COPY_CONSTRUCT_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopyConstructTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestCopyConstructTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_CONSTRUCT_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestCopyConstructTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestCopyConstructTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveConstructTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestMoveConstructTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveConstructTrivialTest {
    pub unsafe fn test_body(&self) {
        // Move constructor, small.
        {
            rt::object!(SmallVector<i32, 10>, v1 = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
            rt::object!(SmallVector<i32, 10>, v2 = <SmallVector<i32, 10>>::construct_move_small_vector_move::<{ INLINE_SIZE_10 }>(v1));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"0UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                174
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v1.capacity()),
                usize,
                usize,
                c"10UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                175
            );
            expect_true!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 176);
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"7UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                177
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v2.capacity()),
                usize,
                usize,
                c"10UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                178
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 179);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v2.index_mut(5),
                i32,
                i32,
                c"5",
                c"v2[5]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                180
            );
        }
        // Move constructor, big.
        rt::object!(SmallVector<i32, 10>, v1 = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_14>(), rt::zeroed!(allocator<i32>)));
        rt::object!(SmallVector<i32, 10>, v2 = <SmallVector<i32, 10>>::construct_move_small_vector_move::<{ INLINE_SIZE_10 }>(v1));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v1.size()),
            usize,
            usize,
            c"0UL",
            c"v1.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            187
        );
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut v1.capacity()),
            usize,
            usize,
            c"10UL",
            c"v1.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            188
        );
        expect_true!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 189);
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v2.size()),
            usize,
            usize,
            c"14UL",
            c"v2.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            190
        );
        expect_le!(
            Ptr::to(&mut 14),
            Ptr::to(&mut v2.capacity()),
            c"14UL",
            c"v2.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            191
        );
        expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 192);
        expect_eq!(
            Ptr::to(&mut 3),
            v2.index_mut(3),
            i32,
            i32,
            c"3",
            c"v2[3]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            193
        );
        expect_eq_2!(
            Ptr::to(&mut 11),
            v2.index_mut(11),
            i32,
            i32,
            c"11",
            c"v2[11]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            194
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_CONSTRUCT_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_move_construct_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_MOVE_CONSTRUCT_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveConstructTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 169), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestMoveConstructTrivialTest>(TestFactoryImpl::<SmallVectorTestMoveConstructTrivialTest>::new_small_vector_test_move_construct_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveConstructTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_MOVE_CONSTRUCT_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveConstructTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestMoveConstructTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_CONSTRUCT_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestMoveConstructTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestMoveConstructTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_assign_trivial_0<const SRC_SIZE: usize, const N: i32, T: Copy, const M: bool>()
where
    T: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, src = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 0, i8>, trg = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1000_(), rt::zeroed!(allocator<i32>)));
    trg.assign(src);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        205
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        206
    );
    expect_true!(
        M == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        207
    );
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        208
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        209
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        210
    );
    expect_true!(
        M == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        211
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                213
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                214
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_assign_trivial_17<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: bool,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
    U: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, src = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list::<U>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, CAPACITY, T>, trg = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_1017_(), rt::zeroed!(allocator<i32>)));
    trg.assign(src);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        205
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        206
    );
    expect_true!(
        K == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        207
    );
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        208
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        209
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        210
    );
    expect_true!(
        K == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        211
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                213
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                214
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_assign_trivial<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    U: Copy,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
    U: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, src = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list::<U>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, CAPACITY, T>, trg = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_1007_(), rt::zeroed!(allocator<i32>)));
    trg.assign(src);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        205
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        206
    );
    expect_true!(
        false == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        207
    );
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        208
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        209
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        210
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        211
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                213
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                214
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAssignTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestAssignTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestAssignTrivialTest {
    pub unsafe fn test_body(&self) {
        // Small vectors.
        test_assign_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_7<i32>>();
        test_assign_trivial::<10, 5, 5, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_5<i32>>();
        test_assign_trivial::<10, 9, 9, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_9<i32>>();
        test_assign_trivial_0::<0, 0, integer_sequence<i32>, true>();
        // Big vectors.
        test_assign_trivial_17::<10, 17, 17, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_17, false>();
        test_assign_trivial_17::<10, 15, 15, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_15, false>();
        test_assign_trivial_17::<10, 19, 19, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_19<i32>, false>();
        test_assign_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }, integer_sequence_7<i32>>();
        small_vector_unittest::test_assign_trivial();
        test_assign_trivial::<0, 5, 5, i8, { INLINE_SIZE_0 }, integer_sequence_5<i32>>();
        // Small assigned to big.
        test_assign_trivial::<10, 17, 17, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_17>();
        test_assign_trivial_0::<17, 17, integer_sequence_17, false>();
        // Big assigned to small.
        test_assign_trivial_17::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }, integer_sequence_7<i32>, false>();
        test_assign_trivial_17::<0, 0, 0, i8, { INLINE_SIZE_0 }, integer_sequence<i32>, true>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ASSIGN_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_assign_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ASSIGN_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AssignTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    219,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                219,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                219,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestAssignTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestAssignTrivialTest>::new_small_vector_test_assign_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestAssignTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ASSIGN_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAssignTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestAssignTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestAssignTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestAssignTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestAssignTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestAssignTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestAssignTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ASSIGN_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestAssignTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestAssignTrivialTestVtable {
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

pub trait AssignMove<const N: usize>: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
pub unsafe fn test_move_assign_trivial_0<const SRC_SIZE: usize, const N: i32, T: Copy, const M: bool>()
where
    T: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, src = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 0, i8>, trg = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1000_(), rt::zeroed!(allocator<i32>)));
    trg.assign_move(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        247
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        248
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 249);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        250
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        251
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        252
    );
    expect_true!(
        M == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        253
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                255
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_move_assign_trivial_17<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    const L: bool,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy + AssignMove<K>,
    U: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, src = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list::<U>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, CAPACITY, T>, trg = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_1017_(), rt::zeroed!(allocator<i32>)));
    <SmallVector<i32, CAPACITY, T> as AssignMove<K>>::assign_move(&trg, src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        247
    );
    expect_eq!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        248
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 249);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        250
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        251
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        252
    );
    expect_true!(
        L == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        253
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                255
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_move_assign_trivial<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy + AssignMove<K>,
    U: MakeIntListImpl,
{
    let src_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, src = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list::<U>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, CAPACITY, T>, trg = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_1007_(), rt::zeroed!(allocator<i32>)));
    <SmallVector<i32, CAPACITY, T> as AssignMove<K>>::assign_move(&trg, src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        247
    );
    expect_eq!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        248
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 249);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        250
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        251
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        252
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        253
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                255
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveAssignTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestMoveAssignTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveAssignTrivialTest {
    pub unsafe fn test_body(&self) {
        // Small vectors.
        test_move_assign_trivial::<
            10,
            7,
            7,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_7<i32>,
            { INLINE_SIZE_10 },
        >();
        test_move_assign_trivial::<
            10,
            5,
            5,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_5<i32>,
            { INLINE_SIZE_10 },
        >();
        test_move_assign_trivial::<
            10,
            9,
            9,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_9<i32>,
            { INLINE_SIZE_10 },
        >();
        test_move_assign_trivial_0::<0, 0, integer_sequence<i32>, true>();
        // Big vectors.
        test_move_assign_trivial_17::<
            10,
            17,
            17,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_17,
            { INLINE_SIZE_10 },
            false,
        >();
        test_move_assign_trivial_17::<
            10,
            15,
            15,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_15,
            { INLINE_SIZE_10 },
            false,
        >();
        test_move_assign_trivial_17::<
            10,
            19,
            19,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_19<i32>,
            { INLINE_SIZE_10 },
            false,
        >();
        test_move_assign_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }, integer_sequence_7<i32>, _>();
        small_vector_unittest::test_move_assign_trivial();
        test_move_assign_trivial::<0, 5, 5, i8, { INLINE_SIZE_0 }, integer_sequence_5<i32>, _>();
        // Small assigned to big.
        test_move_assign_trivial::<
            10,
            17,
            17,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_17,
            { INLINE_SIZE_10 },
        >();
        test_move_assign_trivial_0::<17, 17, integer_sequence_17, false>();
        // Big assigned to small.
        test_move_assign_trivial_17::<
            10,
            7,
            7,
            rt::Room<i32>,
            { INLINE_SIZE_10 },
            integer_sequence_7<i32>,
            { INLINE_SIZE_10 },
            false,
        >();
        test_move_assign_trivial_17::<0, 0, 0, i8, { INLINE_SIZE_0 }, integer_sequence<i32>, _, true>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_ASSIGN_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_move_assign_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_MOVE_ASSIGN_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveAssignTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 260)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 260), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 260), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestMoveAssignTrivialTest>(TestFactoryImpl::<SmallVectorTestMoveAssignTrivialTest>::new_small_vector_test_move_assign_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveAssignTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_MOVE_ASSIGN_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveAssignTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestMoveAssignTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_ASSIGN_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestMoveAssignTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestMoveAssignTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_copy_separation<const N: i32, T: Copy>()
where
    T: MakeIntListImpl,
{
    let src_isize: i32 = N;
    // Copy constructor results in vector with different backing store.
    {
        rt::object!(SmallVector<i32, 10>, src = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
        rt::object!(SmallVector<i32, 10>, trg = <SmallVector<i32, 10>>::construct_copy::<{ INLINE_SIZE_10 }>(src));
        let mut i: i32 = 0;
        while i < src_isize {
            {
                expect_eq!(
                    i.p(),
                    src.index_mut(i as usize),
                    i32,
                    i32,
                    c"i",
                    c"src[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    293
                );
                expect_eq_2!(
                    i.p(),
                    trg.index_mut(i as usize),
                    i32,
                    i32,
                    c"i",
                    c"trg[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    294
                );
            }
            i = i.wrapping_add(1);
        }
        *src.index_mut(1).m() = 17;
        *trg.index_mut(2).m() = 42;
        expect_eq!(
            Ptr::to(&mut 17),
            src.index_mut(1),
            i32,
            i32,
            c"17",
            c"src[1]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            298
        );
        expect_eq!(
            Ptr::to(&mut 2),
            src.index_mut(2),
            i32,
            i32,
            c"2",
            c"src[2]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            299
        );
        expect_eq!(
            Ptr::to(&mut 1),
            trg.index_mut(1),
            i32,
            i32,
            c"1",
            c"trg[1]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            300
        );
        expect_eq_2!(
            Ptr::to(&mut 42),
            trg.index_mut(2),
            i32,
            i32,
            c"42",
            c"trg[2]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            301
        );
    }
    // Copy assignment results in vector with different backing store.
    rt::object!(SmallVector<i32, 10>, src = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 10>, trg = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_1017_(), rt::zeroed!(allocator<i32>)));
    trg.assign(src);
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                310
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                311
            );
        }
        i = i.wrapping_add(1);
    }
    *src.index_mut(1).m() = 17;
    *trg.index_mut(2).m() = 42;
    expect_eq!(
        Ptr::to(&mut 17),
        src.index_mut(1),
        i32,
        i32,
        c"17",
        c"src[1]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        315
    );
    expect_eq!(
        Ptr::to(&mut 2),
        src.index_mut(2),
        i32,
        i32,
        c"2",
        c"src[2]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        316
    );
    expect_eq!(
        Ptr::to(&mut 1),
        trg.index_mut(1),
        i32,
        i32,
        c"1",
        c"trg[1]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        317
    );
    expect_eq_2!(
        Ptr::to(&mut 42),
        trg.index_mut(2),
        i32,
        i32,
        c"42",
        c"trg[2]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        318
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn test_copy_separation_7<const N: i32, T: Copy>()
where
    T: MakeIntListImpl,
{
    let src_isize: i32 = N;
    // Copy constructor results in vector with different backing store.
    {
        rt::object!(SmallVector<i32, 10>, src = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
        rt::object!(SmallVector<i32, 10>, trg = <SmallVector<i32, 10>>::construct_copy::<{ INLINE_SIZE_10 }>(src));
        let mut i: i32 = 0;
        while i < src_isize {
            {
                expect_eq!(
                    i.p(),
                    src.index_mut(i as usize),
                    i32,
                    i32,
                    c"i",
                    c"src[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    293
                );
                expect_eq_2!(
                    i.p(),
                    trg.index_mut(i as usize),
                    i32,
                    i32,
                    c"i",
                    c"trg[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    294
                );
            }
            i = i.wrapping_add(1);
        }
        *src.index_mut(1).m() = 17;
        *trg.index_mut(2).m() = 42;
        expect_eq!(
            Ptr::to(&mut 17),
            src.index_mut(1),
            i32,
            i32,
            c"17",
            c"src[1]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            298
        );
        expect_eq!(
            Ptr::to(&mut 2),
            src.index_mut(2),
            i32,
            i32,
            c"2",
            c"src[2]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            299
        );
        expect_eq!(
            Ptr::to(&mut 1),
            trg.index_mut(1),
            i32,
            i32,
            c"1",
            c"trg[1]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            300
        );
        expect_eq_2!(
            Ptr::to(&mut 42),
            trg.index_mut(2),
            i32,
            i32,
            c"42",
            c"trg[2]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            301
        );
    }
    // Copy assignment results in vector with different backing store.
    rt::object!(SmallVector<i32, 10>, src = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<T>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 10>, trg = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_1007_(), rt::zeroed!(allocator<i32>)));
    trg.assign(src);
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                310
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                311
            );
        }
        i = i.wrapping_add(1);
    }
    *src.index_mut(1).m() = 17;
    *trg.index_mut(2).m() = 42;
    expect_eq!(
        Ptr::to(&mut 17),
        src.index_mut(1),
        i32,
        i32,
        c"17",
        c"src[1]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        315
    );
    expect_eq!(
        Ptr::to(&mut 2),
        src.index_mut(2),
        i32,
        i32,
        c"2",
        c"src[2]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        316
    );
    expect_eq!(
        Ptr::to(&mut 1),
        trg.index_mut(1),
        i32,
        i32,
        c"1",
        c"trg[1]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        317
    );
    expect_eq_2!(
        Ptr::to(&mut 42),
        trg.index_mut(2),
        i32,
        i32,
        c"42",
        c"trg[2]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        318
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopySeparationTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestCopySeparationTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestCopySeparationTest {
    pub unsafe fn test_body(&self) {
        // Small vectors.
        test_copy_separation_7::<7, integer_sequence_7<i32>>();
        test_copy_separation_7::<5, integer_sequence_5<i32>>();
        test_copy_separation_7::<9, integer_sequence_9<i32>>();
        // Big vectors.
        test_copy_separation::<17, integer_sequence_17>();
        test_copy_separation::<15, integer_sequence_15>();
        test_copy_separation::<19, integer_sequence_19<i32>>();
        // Small assigned to big.
        test_copy_separation_7::<17, integer_sequence_17>();
        // Big assigned to small.
        test_copy_separation::<7, integer_sequence_7<i32>>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_SEPARATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_copy_separation_test_test_info() {
    *SMALL_VECTOR_TEST_COPY_SEPARATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopySeparation".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    323,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                323,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                323,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestCopySeparationTest>(
                    TestFactoryImpl::<SmallVectorTestCopySeparationTest>::new_small_vector_test_copy_separation_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestCopySeparationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_COPY_SEPARATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopySeparationTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestCopySeparationTest),
    pub delete: unsafe fn(*mut SmallVectorTestCopySeparationTest),
    pub set_up: unsafe fn(*mut SmallVectorTestCopySeparationTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestCopySeparationTest),
    pub test_body: unsafe fn(*mut SmallVectorTestCopySeparationTest),
    pub setup: unsafe fn(*mut SmallVectorTestCopySeparationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_SEPARATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestCopySeparationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestCopySeparationTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_iterators_trivial<const CAPACITY: usize, T: Copy, const N: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let isize_: i32 = 7;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<N>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    // Forward.
    {
        let mut it = v.begin_mut();
        for i in 0..isize_ {
            if i == 0 {
                expect_eq_2!(
                    it,
                    v.front(),
                    i32,
                    i32,
                    c"*it",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    348
                );
            }
            if i == 7 - 1 {
                expect_eq_2!(
                    it,
                    v.back_mut(),
                    i32,
                    i32,
                    c"*it",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    349
                );
            }
            expect_eq!(
                it,
                v.index_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                350
            );
            expect_eq!(
                it,
                v.at_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                351
            );
            expect_eq!(
                it,
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*it",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                352
            );
            it = it.add(1);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.end()".p(), it.p(), Ptr::to(&mut v.end_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        355,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut i: i32 = 7 - 1;
        while i >= 0 {
            {
                it = it.sub(1);
                if i == 0 {
                    expect_eq_2!(
                        it,
                        v.front(),
                        i32,
                        i32,
                        c"*it",
                        c"v.front()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        358
                    );
                }
                if i == 7 - 1 {
                    expect_eq_2!(
                        it,
                        v.back_mut(),
                        i32,
                        i32,
                        c"*it",
                        c"v.back()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        359
                    );
                }
                expect_eq!(
                    it,
                    v.index_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    360
                );
                expect_eq!(
                    it,
                    v.at_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v.at(i)",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    361
                );
                expect_eq_2!(
                    it,
                    Ptr::to(&mut i.wrapping_add(1)),
                    i32,
                    i32,
                    c"*it",
                    c"i + 1",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    362
                );
            }
            i -= 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.begin()".p(), it.p(), Ptr::to(&mut v.begin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    364,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Reverse.
    {
        let rit = v.rbegin_mut();
        let mut i: i32 = 7 - 1;
        while i >= 0 {
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    371
                );
            }
            if i == 7 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    372
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                373
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                374
            );
            expect_eq!(
                rit.deref(),
                Ptr::to(&mut i.wrapping_add(1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                375
            );
            rit.inc();
            i -= 1;
        }
        expect_eq_6!(rit.p(), Ptr::to(&mut v.rend_mut()), i32, 378);
        for i in 0..isize_ {
            rit.dec();
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    381
                );
            }
            if i == 7 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    382
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                383
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                384
            );
            expect_eq_2!(
                rit.deref(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                385
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"rit".p(), c"v.rbegin()".p(), rit.p(), Ptr::to(&mut v.rbegin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    387,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for x in rt::values(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(x);
    }
    expect_eq!(
        Ptr::to(&mut (7 * 8 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        394
    );
    s = 0;
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(*x);
    }
    expect_eq!(
        Ptr::to(&mut (7 * 8 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        397
    );
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        *x.m() = (*x).wrapping_add(1000);
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            399
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestIteratorsTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestIteratorsTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestIteratorsTrivialTest {
    pub unsafe fn test_body(&self) {
        test_iterators_trivial_2();
        test_iterators_trivial_2();
        test_iterators_trivial::<10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_iterators_trivial_17();
        test_iterators_trivial::<0, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ITERATORS_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_iterators_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ITERATORS_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorsTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 404), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestIteratorsTrivialTest>(TestFactoryImpl::<SmallVectorTestIteratorsTrivialTest>::new_small_vector_test_iterators_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestIteratorsTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ITERATORS_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestIteratorsTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestIteratorsTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ITERATORS_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestIteratorsTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestIteratorsTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_accessors_trivial<const CAPACITY: usize, T: Copy, const N: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let isize_: i32 = 7;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<N>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    // Front.
    {
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            421
        );
        expect_eq!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            422
        );
        let p = v.front();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            424
        );
        expect_eq!(
            Ptr::to(&mut 1001),
            v.front(),
            i32,
            i32,
            c"1001",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            425
        );
        let p_2 = v.front();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            427
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            428
        );
    }
    // Back.
    {
        expect_eq!(
            v.index_mut(7 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            433
        );
        expect_eq!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            434
        );
        let p = v.back_mut();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(7 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            436
        );
        expect_eq!(
            Ptr::to(&mut (1000 + 7)),
            v.back_mut(),
            i32,
            i32,
            c"1000 + isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            437
        );
        let p_2 = v.back_mut();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(7 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            439
        );
        expect_eq_2!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            440
        );
    }
    // At, operator[].
    for i in 0..isize_ {
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            446
        );
        expect_eq!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            447
        );
        let p = v.at_mut(i as usize);
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            449
        );
        expect_eq!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            450
        );
        let p_2 = v.at_mut(i as usize);
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            452
        );
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            453
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAccessorsTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestAccessorsTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestAccessorsTrivialTest {
    pub unsafe fn test_body(&self) {
        test_accessors_trivial_2();
        test_accessors_trivial::<10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_accessors_trivial_17();
        test_accessors_trivial::<0, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ACCESSORS_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_accessors_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ACCESSORS_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorsTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 459), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestAccessorsTrivialTest>(TestFactoryImpl::<SmallVectorTestAccessorsTrivialTest>::new_small_vector_test_accessors_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestAccessorsTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ACCESSORS_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAccessorsTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestAccessorsTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ACCESSORS_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestAccessorsTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestAccessorsTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_push_pop_trivial_0<const ADDED: usize, const N: i32>() {
    let iadded: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.push_back(1000i32.wrapping_add(i));
        expect_eq!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            477
        );
        expect_le!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            478
        );
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i",
            c"v[size + i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            479
        );
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + N - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        483
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (0 + ADDED - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        485
    );
    expect_le!(
        Ptr::to(&mut (0 + ADDED - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        486
    );
    expect_eq!(
        Ptr::to(&mut (1000 + N - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        487
    );
    // Pop the remaining elements that were added.
    v.pop_back(ADDED - 1);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        491
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        492
    );
    // Pop all elements.
    v.pop_back(0);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        497
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        498
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 499);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    500,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                501,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_push_pop_trivial<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 7;
    let iadded: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.push_back(1000i32.wrapping_add(i));
        expect_eq!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            477
        );
        expect_le!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            478
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(7usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    479,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + N - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        483
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (7 + ADDED - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        485
    );
    expect_le!(
        Ptr::to(&mut (7 + ADDED - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        486
    );
    expect_eq!(
        Ptr::to(&mut (1000 + N - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        487
    );
    // Pop the remaining elements that were added.
    v.pop_back(ADDED - 1);
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        491
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        492
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    493,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(7);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        497
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        498
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 499);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    500,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                501,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestPushPopTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestPushPopTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestPushPopTrivialTest {
    pub unsafe fn test_body(&self) {
        test_push_pop_trivial::<2, 2>();
        test_push_pop_trivial::<3, 3>();
        test_push_pop_trivial::<5, 5>();
        test_push_pop_trivial_10();
        test_push_pop_trivial_17();
        test_push_pop_trivial_0::<7, 7>();
        test_push_pop_trivial_0::<17, 17>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_PUSH_POP_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_push_pop_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_PUSH_POP_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PushPopTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    505,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                505,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                505,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestPushPopTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestPushPopTrivialTest>::new_small_vector_test_push_pop_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestPushPopTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_PUSH_POP_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestPushPopTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestPushPopTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestPushPopTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestPushPopTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestPushPopTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestPushPopTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestPushPopTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_PUSH_POP_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestPushPopTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestPushPopTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_emplace_pop_trivial_0<const ADDED: usize, const N: i32>() {
    let iadded: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            526
        );
        expect_le!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            527
        );
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i",
            c"v[size + i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            528
        );
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + N - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        532
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (0 + ADDED - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        534
    );
    expect_le!(
        Ptr::to(&mut (0 + ADDED - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        535
    );
    expect_eq!(
        Ptr::to(&mut (1000 + N - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        536
    );
    // Pop the remaining elements that were added.
    v.pop_back(ADDED - 1);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        540
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        541
    );
    // Pop all elements.
    v.pop_back(0);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        546
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        547
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 548);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    549,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                550,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_emplace_pop_trivial<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 7;
    let iadded: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            526
        );
        expect_le!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            527
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(7usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    528,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + N - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        532
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (7 + ADDED - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        534
    );
    expect_le!(
        Ptr::to(&mut (7 + ADDED - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        535
    );
    expect_eq!(
        Ptr::to(&mut (1000 + N - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        536
    );
    // Pop the remaining elements that were added.
    v.pop_back(ADDED - 1);
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        540
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        541
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    542,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(7);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        546
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        547
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 548);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    549,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                550,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEmplacePopTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEmplacePopTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEmplacePopTrivialTest {
    pub unsafe fn test_body(&self) {
        test_emplace_pop_trivial::<2, 2>();
        test_emplace_pop_trivial::<3, 3>();
        test_emplace_pop_trivial::<5, 5>();
        test_emplace_pop_trivial_10();
        test_emplace_pop_trivial_17();
        test_emplace_pop_trivial_0::<7, 7>();
        test_emplace_pop_trivial_0::<17, 17>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_EMPLACE_POP_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_emplace_pop_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_EMPLACE_POP_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmplacePopTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 554)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 554), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 554), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEmplacePopTrivialTest>(TestFactoryImpl::<SmallVectorTestEmplacePopTrivialTest>::new_small_vector_test_emplace_pop_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEmplacePopTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_EMPLACE_POP_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEmplacePopTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEmplacePopTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_EMPLACE_POP_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestEmplacePopTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEmplacePopTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_simple_trivial<
    const CAPACITY: usize,
    const POS: usize,
    const N: i32,
    T: Copy,
    const M: usize,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    v.insert(v.begin_mut().add(POS), Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut 7usize.wrapping_add(1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        573
    );
    expect_le!(
        Ptr::to(&mut 7usize.wrapping_add(1)),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        574
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            575
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(POS),
        i32,
        i32,
        c"1000",
        c"v[pos]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        576
    );
    let mut i: i32 = N + 1;
    while i < 7 + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                577
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_simple_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    v.insert(v.begin_mut().add(POS), Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut 10usize.wrapping_add(1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        573
    );
    expect_le!(
        Ptr::to(&mut 10usize.wrapping_add(1)),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        574
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            575
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(POS),
        i32,
        i32,
        c"1000",
        c"v[pos]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        576
    );
    let mut i: i32 = N + 1;
    while i < 10 + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                577
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_simple_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    v.insert(v.begin_mut().add(POS), Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut 17usize.wrapping_add(1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        573
    );
    expect_le!(
        Ptr::to(&mut 17usize.wrapping_add(1)),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        574
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            575
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(POS),
        i32,
        i32,
        c"1000",
        c"v[pos]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        576
    );
    let mut i: i32 = N + 1;
    while i < 17 + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                577
            );
        }
        i = i.wrapping_add(1);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertSimpleTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertSimpleTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertSimpleTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_simple_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_simple_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_simple_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_simple_trivial_10::<0, 0>();
        test_insert_simple_trivial_10::<4, 4>();
        test_insert_simple_trivial_10::<7, 7>();
        test_insert_simple_trivial_17::<0, 0>();
        test_insert_simple_trivial_17::<13, 13>();
        test_insert_simple_trivial_17::<17, 17>();
        small_vector_unittest::test_insert_simple_trivial();
        test_insert_simple_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_insert_simple_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_insert_simple_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_SIMPLE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_simple_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_SIMPLE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertSimpleTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 581)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 581), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 581), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertSimpleTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertSimpleTrivialTest>::new_small_vector_test_insert_simple_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertSimpleTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_SIMPLE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertSimpleTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertSimpleTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_SIMPLE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertSimpleTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertSimpleTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_multiple_trivial<
    const CAPACITY: usize,
    const POS: usize,
    const ADDED: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    let iadded: i32 = M;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<K>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    v.insert_usize(v.begin_mut().add(POS), ADDED, Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        607
    );
    expect_le!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        608
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            609
        );
    }
    for i in ipos..N + M {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            610
        );
    }
    for i in N + M..7i32 + M {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            612
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_multiple_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    v.insert_usize(v.begin_mut().add(POS), 2, Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        607
    );
    expect_le!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        608
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            609
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            610
        );
    }
    for i in N + 2..10i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            612
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_multiple_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    v.insert_usize(v.begin_mut().add(POS), 2, Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        607
    );
    expect_le!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        608
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            609
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            610
        );
    }
    for i in N + 2..17i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            612
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertMultipleTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertMultipleTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertMultipleTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_multiple_trivial::<10, 0, 2, 0, 2, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 4, 2, 4, 2, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 7, 2, 7, 2, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 0, 3, 0, 3, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 4, 3, 4, 3, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 7, 3, 7, 3, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 0, 4, 0, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 4, 4, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial::<10, 7, 4, 7, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_multiple_trivial_10::<0, 0>();
        test_insert_multiple_trivial_10::<4, 4>();
        test_insert_multiple_trivial_10::<7, 7>();
        test_insert_multiple_trivial_17::<0, 0>();
        test_insert_multiple_trivial_17::<13, 13>();
        test_insert_multiple_trivial_17::<17, 17>();
        small_vector_unittest::test_insert_multiple_trivial();
        test_insert_multiple_trivial::<0, 0, 2, 0, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_multiple_trivial::<0, 4, 2, 4, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_multiple_trivial::<0, 7, 2, 7, 2, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_MULTIPLE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_multiple_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_MULTIPLE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertMultipleTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 617)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 617), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 617), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertMultipleTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertMultipleTrivialTest>::new_small_vector_test_insert_multiple_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertMultipleTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_MULTIPLE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertMultipleTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertMultipleTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_MULTIPLE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertMultipleTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertMultipleTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_list_trivial<const CAPACITY: usize, const POS: usize, const N: i32, T: Copy, const M: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    v.insert_as(v.begin_mut().add(POS), make_int_list_2());
    expect_eq!(
        Ptr::to(&mut (7 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        649
    );
    expect_le!(
        Ptr::to(&mut (7 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        650
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            651
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            652
        );
    }
    for i in N + 2..7i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            654
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_list_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    v.insert_as(v.begin_mut().add(POS), make_int_list_2());
    expect_eq!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        649
    );
    expect_le!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        650
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            651
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            652
        );
    }
    for i in N + 2..10i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            654
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_list_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    v.insert_as(v.begin_mut().add(POS), make_int_list_2());
    expect_eq!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        649
    );
    expect_le!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        650
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            651
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            652
        );
    }
    for i in N + 2..17i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            654
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_list_trivial_7<const POS: usize, const ADDED: usize, const N: i32, const M: i32, T: Copy>()
where
    T: MakeIntListImpl,
{
    let ipos: i32 = N;
    let iadded: i32 = M;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    v.insert_as(v.begin_mut().add(POS), make_int_list::<T>());
    expect_eq!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        649
    );
    expect_le!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        650
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            651
        );
    }
    for i in ipos..N + M {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            652
        );
    }
    for i in N + M..7i32 + M {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            654
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertListTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertListTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertListTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_list_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_list_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_list_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_list_trivial_7::<0, 3, 0, 3, integer_sequence_3<i32>>();
        test_insert_list_trivial_7::<4, 3, 4, 3, integer_sequence_3<i32>>();
        test_insert_list_trivial_7::<7, 3, 7, 3, integer_sequence_3<i32>>();
        test_insert_list_trivial_7::<0, 4, 0, 4, integer_sequence_4<i32>>();
        test_insert_list_trivial_7::<4, 4, 4, 4, integer_sequence_4<i32>>();
        test_insert_list_trivial_7::<7, 4, 7, 4, integer_sequence_4<i32>>();
        test_insert_list_trivial_10::<0, 0>();
        test_insert_list_trivial_10::<4, 4>();
        test_insert_list_trivial_10::<7, 7>();
        test_insert_list_trivial_17::<0, 0>();
        test_insert_list_trivial_17::<13, 13>();
        test_insert_list_trivial_17::<17, 17>();
        small_vector_unittest::test_insert_list_trivial();
        test_insert_list_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_insert_list_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_insert_list_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_LIST_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_list_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_LIST_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertListTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 659)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 659), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 659), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertListTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertListTrivialTest>::new_small_vector_test_insert_list_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertListTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_LIST_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertListTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertListTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertListTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertListTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertListTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertListTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertListTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_LIST_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertListTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertListTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_iter_trivial<const CAPACITY: usize, const POS: usize, const N: i32, T: Copy, const M: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list_2()));
    v.insert_with_end(v.begin_mut().add(POS), vec.begin_mut(), vec.end_mut());
    expect_eq!(
        Ptr::to(&mut (7 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        692
    );
    expect_le!(
        Ptr::to(&mut (7 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        693
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            694
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            695
        );
    }
    for i in N + 2..7i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            697
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_iter_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list_2()));
    v.insert_with_end(v.begin_mut().add(POS), vec.begin_mut(), vec.end_mut());
    expect_eq!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        692
    );
    expect_le!(
        Ptr::to(&mut (10 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        693
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            694
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            695
        );
    }
    for i in N + 2..10i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            697
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_iter_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list_2()));
    v.insert_with_end(v.begin_mut().add(POS), vec.begin_mut(), vec.end_mut());
    expect_eq!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        692
    );
    expect_le!(
        Ptr::to(&mut (17 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        693
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            694
        );
    }
    for i in ipos..N + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            695
        );
    }
    for i in N + 2..17i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            697
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_iter_trivial_7<const POS: usize, const ADDED: usize, const N: i32, const M: i32, T: Copy>()
where
    T: MakeIntListImpl,
{
    let ipos: i32 = N;
    let iadded: i32 = M;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list::<T>()));
    v.insert_with_end(v.begin_mut().add(POS), vec.begin_mut(), vec.end_mut());
    expect_eq!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        692
    );
    expect_le!(
        Ptr::to(&mut (7 + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        693
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            694
        );
    }
    for i in ipos..N + M {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            695
        );
    }
    for i in N + M..7i32 + M {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            697
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertIterTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertIterTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertIterTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_iter_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_iter_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_iter_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_insert_iter_trivial_7::<0, 3, 0, 3, integer_sequence_3<i32>>();
        test_insert_iter_trivial_7::<4, 3, 4, 3, integer_sequence_3<i32>>();
        test_insert_iter_trivial_7::<7, 3, 7, 3, integer_sequence_3<i32>>();
        test_insert_iter_trivial_7::<0, 4, 0, 4, integer_sequence_4<i32>>();
        test_insert_iter_trivial_7::<4, 4, 4, 4, integer_sequence_4<i32>>();
        test_insert_iter_trivial_7::<7, 4, 7, 4, integer_sequence_4<i32>>();
        test_insert_iter_trivial_10::<0, 0>();
        test_insert_iter_trivial_10::<4, 4>();
        test_insert_iter_trivial_10::<7, 7>();
        test_insert_iter_trivial_17::<0, 0>();
        test_insert_iter_trivial_17::<13, 13>();
        test_insert_iter_trivial_17::<17, 17>();
        small_vector_unittest::test_insert_iter_trivial();
        test_insert_iter_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_insert_iter_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_insert_iter_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_ITER_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_iter_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_ITER_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertIterTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 702)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 702), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 702), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertIterTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertIterTrivialTest>::new_small_vector_test_insert_iter_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertIterTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_ITER_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertIterTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertIterTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_ITER_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertIterTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertIterTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_trivial<const CAPACITY: usize, const POS: usize, const N: i32, T: Copy, const M: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.erase_erase_start(v.begin_mut().add(POS), v.end_mut());
    expect_eq!(
        Ptr::to(&mut POS),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        733
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        734
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            735
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.erase_erase_start(v.begin_mut().add(POS), v.end_mut());
    expect_eq!(
        Ptr::to(&mut POS),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        733
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        734
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            735
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.erase_erase_start(v.begin_mut().add(POS), v.end_mut());
    expect_eq!(
        Ptr::to(&mut POS),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        733
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        734
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            735
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEraseTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseTrivialTest {
    pub unsafe fn test_body(&self) {
        test_erase_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_trivial_10::<0, 0>();
        test_erase_trivial_10::<4, 4>();
        test_erase_trivial_10::<7, 7>();
        test_erase_trivial_17::<0, 0>();
        test_erase_trivial_17::<13, 13>();
        test_erase_trivial_17::<17, 17>();
        small_vector_unittest::test_erase_trivial();
        test_erase_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_erase_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_erase_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_erase_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ERASE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EraseTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    739,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                739,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                739,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEraseTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestEraseTrivialTest>::new_small_vector_test_erase_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ERASE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEraseTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEraseTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEraseTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEraseTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEraseTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEraseTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_TRIVIAL_TEST_VTABLE: rt::Const<
    (rt::VTable<SmallVectorTestEraseTrivialTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEraseTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_one_trivial<const CAPACITY: usize, const POS: usize, const N: i32, T: Copy, const M: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase(v.begin_mut().add(POS));
    expect_eq!(
        Ptr::to(&mut (7 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        764
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        765
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    766,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + 2)),
            p,
            i32,
            i32,
            c"ipos + 2",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            767
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            768
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut i.wrapping_add(2)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 2",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                770
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_one_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase(v.begin_mut().add(POS));
    expect_eq!(
        Ptr::to(&mut (10 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        764
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        765
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    766,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + 2)),
            p,
            i32,
            i32,
            c"ipos + 2",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            767
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            768
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut i.wrapping_add(2)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 2",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                770
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_one_trivial_17<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase(v.begin_mut().add(POS));
    expect_eq!(
        Ptr::to(&mut (17 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        764
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        765
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    766,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + 2)),
            p,
            i32,
            i32,
            c"ipos + 2",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            767
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            768
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut i.wrapping_add(2)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 2",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                770
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseOneTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEraseOneTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseOneTrivialTest {
    pub unsafe fn test_body(&self) {
        test_erase_one_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_one_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_one_trivial::<10, 6, 6, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_one_trivial_10::<0, 0>();
        test_erase_one_trivial_10::<4, 4>();
        test_erase_one_trivial_10::<7, 7>();
        test_erase_one_trivial_17::<0, 0>();
        test_erase_one_trivial_17::<13, 13>();
        test_erase_one_trivial_17::<16, 16>();
        test_erase_one_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_erase_one_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_erase_one_trivial::<0, 6, 6, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_ONE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_erase_one_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ERASE_ONE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EraseOneTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    775,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                775,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                775,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEraseOneTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestEraseOneTrivialTest>::new_small_vector_test_erase_one_trivial_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseOneTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ERASE_ONE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseOneTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEraseOneTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_ONE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestEraseOneTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEraseOneTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_range_trivial<
    const CAPACITY: usize,
    const POS: usize,
    const DIST: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
    const L: i32,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = N;
    let idist: i32 = M;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<K>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(POS), v.begin_mut().add(POS).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (7 - DIST)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + L)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_range_trivial_7<const CAPACITY: usize, T: Copy, const N: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let ipos: i32 = 7;
    let idist: i32 = 0;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<N>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(7), v.begin_mut().add(7).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (7 - 0)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(7)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut ipos.wrapping_add(idist).wrapping_add(1)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_range_trivial_10<const POS: usize, const N: i32>() {
    let ipos: i32 = N;
    let idist: i32 = 6;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(POS), v.begin_mut().add(POS).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (10 - 6)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + 7)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_range_trivial_17<
    const POS: usize,
    const DIST: usize,
    const N: i32,
    const M: i32,
    const K: i32,
>() {
    let ipos: i32 = N;
    let idist: i32 = M;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(POS), v.begin_mut().add(POS).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (17 - DIST)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(POS)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut (N + K)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseRangeTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEraseRangeTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseRangeTrivialTest {
    pub unsafe fn test_body(&self) {
        test_erase_range_trivial::<10, 0, 2, 0, 2, rt::Room<i32>, { INLINE_SIZE_10 }, 3>();
        test_erase_range_trivial::<10, 4, 3, 4, 3, rt::Room<i32>, { INLINE_SIZE_10 }, 4>();
        test_erase_range_trivial_7::<10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_erase_range_trivial_10::<0, 0>();
        test_erase_range_trivial_10::<4, 4>();
        small_vector_unittest::test_erase_range_trivial_10();
        test_erase_range_trivial_17::<0, 17, 0, 17, 18>();
        test_erase_range_trivial_17::<13, 2, 13, 2, 3>();
        small_vector_unittest::test_erase_range_trivial_17();
        test_erase_range_trivial_0();
        test_erase_range_trivial::<0, 0, 3, 0, 3, i8, { INLINE_SIZE_0 }, 4>();
        test_erase_range_trivial::<0, 4, 3, 4, 3, i8, { INLINE_SIZE_0 }, 4>();
        test_erase_range_trivial_7::<0, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_RANGE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_erase_range_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ERASE_RANGE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EraseRangeTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 811)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 811), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 811), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEraseRangeTrivialTest>(TestFactoryImpl::<SmallVectorTestEraseRangeTrivialTest>::new_small_vector_test_erase_range_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseRangeTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ERASE_RANGE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseRangeTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEraseRangeTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_RANGE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestEraseRangeTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEraseRangeTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_trivial_0<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 0;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        836
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            838
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            840
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                842
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_trivial<const CAPACITY: usize, const NEW_SIZE: usize, const N: i32, T: Copy, const M: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let isize_: i32 = 7;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        836
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            838
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            840
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                842
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_trivial_10<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 17;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        836
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            838
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            840
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                842
            );
        }
        i += 1;
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestResizeTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeTrivialTest {
    pub unsafe fn test_body(&self) {
        test_resize_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial::<10, 9, 9, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial::<10, 10, 10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial::<10, 12, 12, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_trivial_10::<0, 0>();
        test_resize_trivial_10::<7, 7>();
        test_resize_trivial_10::<17, 17>();
        test_resize_trivial_10::<20, 20>();
        test_resize_trivial_10::<100, 100>();
        test_resize_trivial_0::<0, 0>();
        test_resize_trivial_0::<5, 5>();
        test_resize_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_resize_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_resize_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_resize_trivial::<0, 10, 10, i8, { INLINE_SIZE_0 }>();
        test_resize_trivial::<0, 100, 100, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_resize_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESIZE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ResizeTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    846,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                846,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                846,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestResizeTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestResizeTrivialTest>::new_small_vector_test_resize_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESIZE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestResizeTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestResizeTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestResizeTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestResizeTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestResizeTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestResizeTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestResizeTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestResizeTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_init_trivial_0<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 0;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize_with_initial_value(NEW_SIZE, Ptr::to(&mut 42));
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        876
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            878
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            880
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                882
            );
        }
        i += 1;
    }
    for i in isize_..new_isize {
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(i as usize),
            i32,
            i32,
            c"42",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            883
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_init_trivial<
    const CAPACITY: usize,
    const NEW_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let isize_: i32 = 7;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<M>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize_with_initial_value(NEW_SIZE, Ptr::to(&mut 42));
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        876
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            878
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            880
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                882
            );
        }
        i += 1;
    }
    for i in isize_..new_isize {
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(i as usize),
            i32,
            i32,
            c"42",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            883
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_init_trivial_10<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 17;
    let new_isize: i32 = N;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.resize_with_initial_value(NEW_SIZE, Ptr::to(&mut 42));
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        876
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            878
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            880
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                882
            );
        }
        i += 1;
    }
    for i in isize_..new_isize {
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(i as usize),
            i32,
            i32,
            c"42",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            883
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeInitTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestResizeInitTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeInitTrivialTest {
    pub unsafe fn test_body(&self) {
        test_resize_init_trivial::<10, 0, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial::<10, 4, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial::<10, 7, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial::<10, 9, 9, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial::<10, 10, 10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial::<10, 12, 12, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_resize_init_trivial_10::<0, 0>();
        test_resize_init_trivial_10::<7, 7>();
        test_resize_init_trivial_10::<17, 17>();
        test_resize_init_trivial_10::<20, 20>();
        test_resize_init_trivial_10::<100, 100>();
        test_resize_init_trivial_0::<0, 0>();
        test_resize_init_trivial_0::<5, 5>();
        test_resize_init_trivial::<0, 0, 0, i8, { INLINE_SIZE_0 }>();
        test_resize_init_trivial::<0, 4, 4, i8, { INLINE_SIZE_0 }>();
        test_resize_init_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_resize_init_trivial::<0, 10, 10, i8, { INLINE_SIZE_0 }>();
        test_resize_init_trivial::<0, 100, 100, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_INIT_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_resize_init_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESIZE_INIT_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResizeInitTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 887)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 887), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 887), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestResizeInitTrivialTest>(TestFactoryImpl::<SmallVectorTestResizeInitTrivialTest>::new_small_vector_test_resize_init_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeInitTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESIZE_INIT_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeInitTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestResizeInitTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_INIT_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestResizeInitTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestResizeInitTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_reserve_trivial_0<const NEW_SIZE: usize>() {
    let isize_: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.reserve(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        916
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            918
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            920
        );
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            922
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_reserve_trivial<const CAPACITY: usize, const NEW_SIZE: usize, T: Copy, const N: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    let isize_: i32 = 7;
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<N>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.reserve(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        916
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            918
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            920
        );
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            922
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_reserve_trivial_10<const NEW_SIZE: usize>() {
    let isize_: i32 = 17;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.reserve(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        916
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            918
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            920
        );
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            922
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestReserveTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestReserveTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestReserveTrivialTest {
    pub unsafe fn test_body(&self) {
        test_reserve_trivial::<10, 0, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial::<10, 4, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial::<10, 7, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial::<10, 9, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial::<10, 10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial::<10, 12, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_reserve_trivial_10::<0>();
        test_reserve_trivial_10::<7>();
        test_reserve_trivial_10::<17>();
        test_reserve_trivial_10::<20>();
        test_reserve_trivial_10::<100>();
        test_reserve_trivial_0::<0>();
        test_reserve_trivial_0::<5>();
        test_reserve_trivial::<0, 0, i8, { INLINE_SIZE_0 }>();
        test_reserve_trivial::<0, 4, i8, { INLINE_SIZE_0 }>();
        test_reserve_trivial::<0, 7, i8, { INLINE_SIZE_0 }>();
        test_reserve_trivial::<0, 10, i8, { INLINE_SIZE_0 }>();
        test_reserve_trivial::<0, 100, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESERVE_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_reserve_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESERVE_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReserveTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    926,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                926,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                926,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestReserveTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestReserveTrivialTest>::new_small_vector_test_reserve_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestReserveTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESERVE_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestReserveTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestReserveTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestReserveTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestReserveTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestReserveTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestReserveTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestReserveTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESERVE_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestReserveTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestReserveTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_clear_trivial<const CAPACITY: usize, T: Copy, const N: usize>()
where
    SmallVector<i32, CAPACITY, T>: rt::Destroy,
{
    rt::object!(SmallVector<i32, CAPACITY, T>, v = SmallVector::<i32, CAPACITY, T>::construct_with_init::<N>(make_int_list_8_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.clear();
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        954
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        955
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 956);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    957,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                958,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestClearTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestClearTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestClearTrivialTest {
    pub unsafe fn test_body(&self) {
        test_clear_trivial::<10, rt::Room<i32>, { INLINE_SIZE_10 }>();
        test_clear_trivial_10();
        test_clear_trivial_0();
        test_clear_trivial::<0, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CLEAR_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_clear_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CLEAR_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    962,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                962,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                962,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestClearTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestClearTrivialTest>::new_small_vector_test_clear_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestClearTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CLEAR_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestClearTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestClearTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestClearTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestClearTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestClearTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestClearTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestClearTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CLEAR_TRIVIAL_TEST_VTABLE: rt::Const<
    (rt::VTable<SmallVectorTestClearTrivialTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestClearTrivialTestVtable {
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

// Tests with vector elements that are non-trivially constructible/destructible.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CounterType {
    DefaultConstructor,
    ExplicitConstructor,
    CopyConstructor,
    MoveConstructor,
    Destructor,
    CopyAssignment,
    MoveAssignment,
    /// The number of immediate counters (array size).
    Size,
    Constructor,
    Assignment,
}

impl CounterType {
    /// The rest is derived counters.
    pub const ALL: Self = Self::Size;
}

#[cfg(feature = "unittests")]
rt::forward!(NonTrivial as New: new() -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(NonTrivial as NewWithOther<i32>: new(val: i32) -> Self = Self::with_val);
#[cfg(feature = "unittests")]
rt::forward!(NonTrivial as NewWithZone<Ptr<NonTrivial>, false, (), (), (), false>: new(src: Ptr<NonTrivial>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<NonTrivial> as EqUsize<i32>: eq(x: Self, y: Self) -> bool = eq);

#[cfg(feature = "unittests")]
pub unsafe fn make_non_trivial_array_impl(s: integer_sequence<i32>) -> array_0_3<NonTrivial, 8> {
    array_0_3::<NonTrivial, 8> { __elems: [__empty { _empty: 0 }; 8], _of: PhantomData }
}

#[cfg(feature = "unittests")]
pub unsafe fn make_non_trivial_array_impl_17<const START: i32>(
    ret: Ptr<array<NonTrivial, 17>>,
    s: integer_sequence_17,
) {
    *ret.__elems.p().cast::<NonTrivial>().m() = NonTrivial::with_val(START);
    *ret.__elems.p().cast::<NonTrivial>().add(1).m() = NonTrivial::with_val(START + 1);
    *ret.__elems.p().cast::<NonTrivial>().add(2).m() = NonTrivial::with_val(START + 2);
    *ret.__elems.p().cast::<NonTrivial>().add(3).m() = NonTrivial::with_val(START + 3);
    *ret.__elems.p().cast::<NonTrivial>().add(4).m() = NonTrivial::with_val(START + 4);
    *ret.__elems.p().cast::<NonTrivial>().add(5).m() = NonTrivial::with_val(START + 5);
    *ret.__elems.p().cast::<NonTrivial>().add(6).m() = NonTrivial::with_val(START + 6);
    *ret.__elems.p().cast::<NonTrivial>().add(7).m() = NonTrivial::with_val(START + 7);
    *ret.__elems.p().cast::<NonTrivial>().add(8).m() = NonTrivial::with_val(START + 8);
    *ret.__elems.p().cast::<NonTrivial>().add(9).m() = NonTrivial::with_val(START + 9);
    *ret.__elems.p().cast::<NonTrivial>().add(10).m() = NonTrivial::with_val(START + 10);
    *ret.__elems.p().cast::<NonTrivial>().add(11).m() = NonTrivial::with_val(START + 11);
    *ret.__elems.p().cast::<NonTrivial>().add(12).m() = NonTrivial::with_val(START + 12);
    *ret.__elems.p().cast::<NonTrivial>().add(13).m() = NonTrivial::with_val(START + 13);
    *ret.__elems.p().cast::<NonTrivial>().add(14).m() = NonTrivial::with_val(START + 14);
    *ret.__elems.p().cast::<NonTrivial>().add(15).m() = NonTrivial::with_val(START + 15);
    *ret.__elems.p().cast::<NonTrivial>().add(16).m() = NonTrivial::with_val(START + 16);
}

#[cfg(feature = "unittests")]
pub unsafe fn make_non_trivial_array_impl_2<const START: i32>(
    ret: Ptr<array<NonTrivial, 2>>,
    s: integer_sequence_2<i32>,
) {
    *ret.m() = array::<NonTrivial, 2> { __elems: [NonTrivial::with_val(START), NonTrivial::with_val(START + 1)] };
}

#[cfg(feature = "unittests")]
pub unsafe fn make_non_trivial_array_impl_5<const START: i32>(
    ret: Ptr<array<NonTrivial, 5>>,
    s: integer_sequence_5<i32>,
) {
    *ret.m() = array::<NonTrivial, 5> {
        __elems: [
            NonTrivial::with_val(START),
            NonTrivial::with_val(START + 1),
            NonTrivial::with_val(START + 2),
            NonTrivial::with_val(START + 3),
            NonTrivial::with_val(START + 4),
        ],
    };
}

#[cfg(feature = "unittests")]
pub unsafe fn make_non_trivial_array_impl_7<const START: i32>(
    ret: Ptr<array<NonTrivial, 7>>,
    s: integer_sequence_7<i32>,
) {
    *ret.m() = array::<NonTrivial, 7> {
        __elems: [
            NonTrivial::with_val(START),
            NonTrivial::with_val(START + 1),
            NonTrivial::with_val(START + 2),
            NonTrivial::with_val(START + 3),
            NonTrivial::with_val(START + 4),
            NonTrivial::with_val(START + 5),
            NonTrivial::with_val(START + 6),
        ],
    };
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_non_trivial_array() -> array_0_3<NonTrivial, 8> {
    make_non_trivial_array_impl(rt::zeroed!(integer_sequence<i32>))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_non_trivial_array_17<const START: i32>(ret: Ptr<array<NonTrivial, 17>>) {
    make_non_trivial_array_impl_17::<START>(ret, rt::zeroed!(integer_sequence_17));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_non_trivial_array_2<const START: i32>(ret: Ptr<array<NonTrivial, 2>>) {
    make_non_trivial_array_impl_2::<START>(ret, rt::zeroed!(integer_sequence_2<i32>));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_non_trivial_array_5<const START: i32>(ret: Ptr<array<NonTrivial, 5>>) {
    make_non_trivial_array_impl_5::<START>(ret, rt::zeroed!(integer_sequence_5<i32>));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_non_trivial_array_7<const START: i32>(ret: Ptr<array<NonTrivial, 7>>) {
    make_non_trivial_array_impl_7::<START>(ret, rt::zeroed!(integer_sequence_7<i32>));
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 10>> as MakeNonTrivialArray<1>: make_non_trivial_array(ret: Self) = make_non_trivial_array_10);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 15>> as MakeNonTrivialArray<0>: make_non_trivial_array(ret: Self) = make_non_trivial_array_15);

#[cfg(feature = "unittests")]
impl<const START: i32> MakeNonTrivialArray<START> for Ptr<array<NonTrivial, 17>> {
    #[inline(always)]
    unsafe fn make_non_trivial_array(ret: Self) { make_non_trivial_array_17::<START>(ret) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 19>> as MakeNonTrivialArray<0>: make_non_trivial_array(ret: Self) = make_non_trivial_array_19);

#[cfg(feature = "unittests")]
impl<const START: i32> MakeNonTrivialArray_2<START> for Ptr<array<NonTrivial, 2>> {
    #[inline(always)]
    unsafe fn make_non_trivial_array(ret: Self) { make_non_trivial_array_2::<START>(ret) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 3>> as MakeNonTrivialArray_2<1000>: make_non_trivial_array(ret: Self) = make_non_trivial_array_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 4>> as MakeNonTrivialArray_2<1000>: make_non_trivial_array(ret: Self) = make_non_trivial_array_4);

#[cfg(feature = "unittests")]
impl<const START: i32> MakeNonTrivialArray<START> for Ptr<array<NonTrivial, 5>> {
    #[inline(always)]
    unsafe fn make_non_trivial_array(ret: Self) { make_non_trivial_array_5::<START>(ret) }
}

#[cfg(feature = "unittests")]
impl<const START: i32> MakeNonTrivialArray<START> for Ptr<array<NonTrivial, 7>> {
    #[inline(always)]
    unsafe fn make_non_trivial_array(ret: Self) { make_non_trivial_array_7::<START>(ret) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<array<NonTrivial, 9>> as MakeNonTrivialArray<0>: make_non_trivial_array(ret: Self) = make_non_trivial_array_9);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestSimpleConstructNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestSimpleConstructNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestSimpleConstructNonTrivialTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(NonTrivial, nt42 = NonTrivial::with_val(42));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1092
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1093
        );
        NonTrivial::reset_counters();
        // A vector with zero capacity.
        {
            rt::object!(v = SmallVector::<NonTrivial, 0, i8>::construct());
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1099
            );
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"0UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1100
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1101);
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1103
        );
        NonTrivial::reset_counters();
        // An implicitly empty small vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct());
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1109
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1110
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1111);
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1113
        );
        NonTrivial::reset_counters();
        // An explicitly empty small vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(0, rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"0UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1119
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1120
            );
            expect_true_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1121);
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1123
        );
        NonTrivial::reset_counters();
        // A non-empty, default-initialized small vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(5, rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 5),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"5UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1129
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1130
            );
            expect_false_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1131);
        }
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"5",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1133
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"5",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1134
        );
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"10",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1135
        );
        NonTrivial::reset_counters();
        // A non-empty, default-initialized big vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_size::<{ INLINE_SIZE_10 }>(15, rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"15UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1141
            );
            expect_le!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.capacity()),
                c"15UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1142
            );
            expect_false_2!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1143);
        }
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"15",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1145
        );
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"15",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1146
        );
        expect_eq!(
            Ptr::to(&mut 30),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"30",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1147
        );
        NonTrivial::reset_counters();
        // A non-empty, explicitly initialized small vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_size_and_initial_value_i32(5, nt42.p(), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 5),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"5UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1153
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1154
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1155);
            expect_eq_2!(
                Ptr::to(&mut 42),
                v.index_mut(3).value(),
                i32,
                i32,
                c"42",
                c"v[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1156
            );
        }
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"5",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1158
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"5",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1159
        );
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"10",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1160
        );
        NonTrivial::reset_counters();
        // A non-empty, explicitly initialized big vector.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_size_and_initial_value_i32(15, nt42.p(), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"15UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1166
            );
            expect_le!(
                Ptr::to(&mut 15),
                Ptr::to(&mut v.capacity()),
                c"15UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1167
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1168);
            expect_eq_2!(
                Ptr::to(&mut 42),
                v.index_mut(13).value(),
                i32,
                i32,
                c"42",
                c"v[13].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1169
            );
        }
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"15",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1171
        );
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"15",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1172
        );
        expect_eq!(
            Ptr::to(&mut 30),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"30",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1173
        );
        NonTrivial::reset_counters();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_simple_construct_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleConstructNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1089)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1089), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1089), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestSimpleConstructNonTrivialTest>(TestFactoryImpl::<SmallVectorTestSimpleConstructNonTrivialTest>::new_small_vector_test_simple_construct_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestSimpleConstructNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestSimpleConstructNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestSimpleConstructNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_SIMPLE_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestSimpleConstructNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestSimpleConstructNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromListNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestConstructFromListNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromListNonTrivialTest {
    pub unsafe fn test_body(&self) {
        rt::temp!(t, [NonTrivial; 7]);
        *t.p().m() = [
            NonTrivial::with_val(0),
            NonTrivial::with_val(1),
            NonTrivial::with_val(2),
            NonTrivial::with_val(3),
            NonTrivial::with_val(4),
            NonTrivial::with_val(5),
            NonTrivial::with_val(6),
        ];
        let small = initializer_list::<NonTrivial>::of(t.live().raw());
        rt::temp!(t_2, [NonTrivial; 14]);
        *t_2.p().m() = [
            NonTrivial::with_val(0),
            NonTrivial::with_val(1),
            NonTrivial::with_val(2),
            NonTrivial::with_val(3),
            NonTrivial::with_val(4),
            NonTrivial::with_val(5),
            NonTrivial::with_val(6),
            NonTrivial::with_val(7),
            NonTrivial::with_val(8),
            NonTrivial::with_val(9),
            NonTrivial::with_val(10),
            NonTrivial::with_val(11),
            NonTrivial::with_val(12),
            NonTrivial::with_val(13),
        ];
        let big = initializer_list::<NonTrivial>::of(t_2.live().raw());
        expect_eq!(
            Ptr::to(&mut 21),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"21",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1187
        );
        expect_eq!(
            Ptr::to(&mut 21),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"21",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1188
        );
        NonTrivial::reset_counters();
        // Constructor from initializer list, small.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_i32(small, rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"7UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1194
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1195
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1196);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v.index_mut(5).value(),
                i32,
                i32,
                c"5",
                c"v[5].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1197
            );
        }
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1199
        );
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1200
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1201
        );
        NonTrivial::reset_counters();
        // Constructor from initializer list, big.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_i32(big, rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"14UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1207
            );
            expect_le!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v.capacity()),
                c"14UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1208
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1209);
            expect_eq!(
                Ptr::to(&mut 3),
                v.index_mut(3).value(),
                i32,
                i32,
                c"3",
                c"v[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1210
            );
            expect_eq_2!(
                Ptr::to(&mut 11),
                v.index_mut(11).value(),
                i32,
                i32,
                c"11",
                c"v[11].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1211
            );
        }
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1213
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1214
        );
        expect_eq!(
            Ptr::to(&mut 28),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"28",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1215
        );
        NonTrivial::reset_counters();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_construct_from_list_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructFromListNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1177)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1177), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestConstructFromListNonTrivialTest>(TestFactoryImpl::<SmallVectorTestConstructFromListNonTrivialTest>::new_small_vector_test_construct_from_list_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromListNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromListNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestConstructFromListNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_LIST_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestConstructFromListNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestConstructFromListNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromVectorNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestConstructFromVectorNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromVectorNonTrivialTest {
    pub unsafe fn test_body(&self) {
        rt::object!(array<NonTrivial, 14>, arr = make_non_trivial_array_14());
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1222
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1223
        );
        NonTrivial::reset_counters();
        // Constructor from base::Vector, small.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 7)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"7UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1229
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v.capacity()),
                usize,
                usize,
                c"10UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1230
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1231);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v.index_mut(5).value(),
                i32,
                i32,
                c"5",
                c"v[5].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1232
            );
        }
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1234
        );
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1235
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1236
        );
        NonTrivial::reset_counters();
        // Constructor from base::Vector, big.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 14)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v.size()),
                usize,
                usize,
                c"14UL",
                c"v.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1242
            );
            expect_le!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v.capacity()),
                c"14UL",
                c"v.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1243
            );
            expect_false!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1244);
            expect_eq!(
                Ptr::to(&mut 3),
                v.index_mut(3).value(),
                i32,
                i32,
                c"3",
                c"v[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1245
            );
            expect_eq_2!(
                Ptr::to(&mut 11),
                v.index_mut(11).value(),
                i32,
                i32,
                c"11",
                c"v[11].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1246
            );
        }
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1248
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1249
        );
        expect_eq!(
            Ptr::to(&mut 28),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"28",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1250
        );
        NonTrivial::reset_counters();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_construct_from_vector_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructFromVectorNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1219)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1219), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestConstructFromVectorNonTrivialTest>(TestFactoryImpl::<SmallVectorTestConstructFromVectorNonTrivialTest>::new_small_vector_test_construct_from_vector_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestConstructFromVectorNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestConstructFromVectorNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestConstructFromVectorNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CONSTRUCT_FROM_VECTOR_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestConstructFromVectorNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestConstructFromVectorNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopyConstructNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestCopyConstructNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestCopyConstructNonTrivialTest {
    pub unsafe fn test_body(&self) {
        rt::object!(array<NonTrivial, 14>, arr = make_non_trivial_array_14());
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1257
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1258
        );
        NonTrivial::reset_counters();
        // Copy constructor, small.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v1 = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 7)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
                i32,
                i32,
                c"7",
                c"ElementType::GetCounter(kCopyConstructor)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1264
            );
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
                i32,
                i32,
                c"7",
                c"ElementType::GetCounter(kAll)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1265
            );
            NonTrivial::reset_counters();
            rt::object!(SmallVector<NonTrivial, 10>, v2 = <SmallVector<NonTrivial, 10>>::construct_copy_i32(v1));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"7UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1269
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v1.capacity()),
                usize,
                usize,
                c"10UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1270
            );
            expect_false!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 1271);
            expect_eq!(
                Ptr::to(&mut 5),
                v1.index_mut(5).value(),
                i32,
                i32,
                c"5",
                c"v1[5].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1272
            );
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"7UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1273
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v2.capacity()),
                usize,
                usize,
                c"10UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1274
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 1275);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v2.index_mut(5).value(),
                i32,
                i32,
                c"5",
                c"v2[5].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1276
            );
        }
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1278
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1279
        );
        expect_eq!(
            Ptr::to(&mut 21),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"21",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1280
        );
        NonTrivial::reset_counters();
        // Copy constructor, big.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v1 = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 14)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
                i32,
                i32,
                c"14",
                c"ElementType::GetCounter(kCopyConstructor)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1286
            );
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
                i32,
                i32,
                c"14",
                c"ElementType::GetCounter(kAll)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1287
            );
            NonTrivial::reset_counters();
            rt::object!(SmallVector<NonTrivial, 10>, v2 = <SmallVector<NonTrivial, 10>>::construct_copy_i32(v1));
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"14UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1291
            );
            expect_le!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v1.capacity()),
                c"14UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1292
            );
            expect_false!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 1293);
            expect_eq!(
                Ptr::to(&mut 3),
                v1.index_mut(3).value(),
                i32,
                i32,
                c"3",
                c"v1[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1294
            );
            expect_eq!(
                Ptr::to(&mut 11),
                v1.index_mut(11).value(),
                i32,
                i32,
                c"11",
                c"v1[11].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1295
            );
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"14UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1296
            );
            expect_le!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v2.capacity()),
                c"14UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1297
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 1298);
            expect_eq!(
                Ptr::to(&mut 3),
                v2.index_mut(3).value(),
                i32,
                i32,
                c"3",
                c"v2[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1299
            );
            expect_eq_2!(
                Ptr::to(&mut 11),
                v2.index_mut(11).value(),
                i32,
                i32,
                c"11",
                c"v2[11].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1300
            );
        }
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1302
        );
        expect_eq!(
            Ptr::to(&mut 28),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"28",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1303
        );
        expect_eq!(
            Ptr::to(&mut 42),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"42",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1304
        );
        NonTrivial::reset_counters();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_copy_construct_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_COPY_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyConstructNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1254)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1254), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestCopyConstructNonTrivialTest>(TestFactoryImpl::<SmallVectorTestCopyConstructNonTrivialTest>::new_small_vector_test_copy_construct_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestCopyConstructNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_COPY_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestCopyConstructNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestCopyConstructNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_COPY_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestCopyConstructNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestCopyConstructNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveConstructNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestMoveConstructNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveConstructNonTrivialTest {
    pub unsafe fn test_body(&self) {
        rt::object!(array<NonTrivial, 14>, arr = make_non_trivial_array_14());
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1311
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1312
        );
        NonTrivial::reset_counters();
        // Move constructor, small.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v1 = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 7)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
                i32,
                i32,
                c"7",
                c"ElementType::GetCounter(kCopyConstructor)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1318
            );
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
                i32,
                i32,
                c"7",
                c"ElementType::GetCounter(kAll)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1319
            );
            NonTrivial::reset_counters();
            rt::object!(SmallVector<NonTrivial, 10>, v2 = <SmallVector<NonTrivial, 10>>::construct_move_i32(v1));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"0UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1323
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v1.capacity()),
                usize,
                usize,
                c"10UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1324
            );
            expect_true!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 1325);
            expect_eq!(
                Ptr::to(&mut 7),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"7UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1326
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v2.capacity()),
                usize,
                usize,
                c"10UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1327
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 1328);
            expect_eq_2!(
                Ptr::to(&mut 5),
                v2.index_mut(5).value(),
                i32,
                i32,
                c"5",
                c"v2[5].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1329
            );
        }
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"7",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1331
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1332
        );
        expect_eq!(
            Ptr::to(&mut 21),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"21",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1333
        );
        NonTrivial::reset_counters();
        // Move constructor, big.
        {
            rt::object!(SmallVector<NonTrivial, 10>, v1 = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_with_size(arr.data_mut(), 14)), rt::zeroed!(allocator<NonTrivial>)));
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
                i32,
                i32,
                c"14",
                c"ElementType::GetCounter(kCopyConstructor)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1339
            );
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
                i32,
                i32,
                c"14",
                c"ElementType::GetCounter(kAll)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1340
            );
            NonTrivial::reset_counters();
            rt::object!(SmallVector<NonTrivial, 10>, v2 = <SmallVector<NonTrivial, 10>>::construct_move_i32(v1));
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut v1.size()),
                usize,
                usize,
                c"0UL",
                c"v1.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1344
            );
            expect_eq!(
                Ptr::to(&mut 10),
                Ptr::to(&mut v1.capacity()),
                usize,
                usize,
                c"10UL",
                c"v1.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1345
            );
            expect_true!(v1.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v1.empty()", 1346);
            expect_eq!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v2.size()),
                usize,
                usize,
                c"14UL",
                c"v2.size()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1347
            );
            expect_le!(
                Ptr::to(&mut 14),
                Ptr::to(&mut v2.capacity()),
                c"14UL",
                c"v2.capacity()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1348
            );
            expect_false!(v2.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v2.empty()", 1349);
            expect_eq!(
                Ptr::to(&mut 3),
                v2.index_mut(3).value(),
                i32,
                i32,
                c"3",
                c"v2[3].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1350
            );
            expect_eq_2!(
                Ptr::to(&mut 11),
                v2.index_mut(11).value(),
                i32,
                i32,
                c"11",
                c"v2[11].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1351
            );
        }
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1353
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1354
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"14",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1355
        );
        NonTrivial::reset_counters();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_move_construct_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_MOVE_CONSTRUCT_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveConstructNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1308)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1308), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1308), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestMoveConstructNonTrivialTest>(TestFactoryImpl::<SmallVectorTestMoveConstructNonTrivialTest>::new_small_vector_test_move_construct_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveConstructNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_MOVE_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveConstructNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestMoveConstructNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_CONSTRUCT_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestMoveConstructNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestMoveConstructNonTrivialTestVtable {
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

pub trait MakeNonTrivialArray<const START: i32>: Sized {
    unsafe fn make_non_trivial_array(ret: Self);
}

#[cfg(feature = "unittests")]
pub unsafe fn test_assign_non_trivial<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const TRG_SIZE: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    array<NonTrivial, SRC_SIZE>: rt::Destroy,
    array<NonTrivial, TRG_SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SRC_SIZE>>: MakeNonTrivialArray<0>,
    Ptr<array<NonTrivial, TRG_SIZE>>: MakeNonTrivialArray<1000>,
{
    let src_isize: i32 = N;
    let trg_isize: i32 = M;
    rt::object!(array<NonTrivial, SRC_SIZE>, arr_src = <Ptr<array<NonTrivial, SRC_SIZE>> as MakeNonTrivialArray<0>>::make_non_trivial_array());
    rt::object!(array<NonTrivial, TRG_SIZE>, arr_trg = <Ptr<array<NonTrivial, TRG_SIZE>> as MakeNonTrivialArray<1000>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, src = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, trg = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_i32(src);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1374
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1375
    );
    expect_true!(
        false == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        1376
    );
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1377
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1378
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1379
    );
    expect_true!(
        (src_isize == 0) == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_isize == 0) == trg.empty()",
        1380
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"src[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1382
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1383
            );
        }
        i = i.wrapping_add(1);
    }
    expect_eq!(
        src_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"src_isize",
        c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1387
    );
    expect_eq!(
        trg_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"trg_isize",
        c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1393
    );
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1397);
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_assign_non_trivial_10<const SRC_SIZE: usize, const TRG_SIZE: usize, const N: i32, const M: i32>()
where
    array<NonTrivial, SRC_SIZE>: rt::Destroy,
    array<NonTrivial, TRG_SIZE>: rt::Destroy,
    Ptr<array<NonTrivial, SRC_SIZE>>: MakeNonTrivialArray<0>,
    Ptr<array<NonTrivial, TRG_SIZE>>: MakeNonTrivialArray<1000>,
{
    let src_isize: i32 = N;
    let trg_isize: i32 = M;
    rt::object!(array<NonTrivial, SRC_SIZE>, arr_src = <Ptr<array<NonTrivial, SRC_SIZE>> as MakeNonTrivialArray<0>>::make_non_trivial_array());
    rt::object!(array<NonTrivial, TRG_SIZE>, arr_trg = <Ptr<array<NonTrivial, TRG_SIZE>> as MakeNonTrivialArray<1000>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, 10>, src = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 10>, trg = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_i32(src);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1374
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1375
    );
    expect_true!(
        false == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        1376
    );
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1377
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1378
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1379
    );
    expect_true!(
        (src_isize == 0) == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_isize == 0) == trg.empty()",
        1380
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"src[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1382
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1383
            );
        }
        i = i.wrapping_add(1);
    }
    expect_eq!(
        src_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"src_isize",
        c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1387
    );
    {
        expect_eq_2!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1390
        );
    }
    expect_eq!(
        trg_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"trg_isize",
        c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1393
    );
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1397);
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAssignNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestAssignNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestAssignNonTrivialTest {
    pub unsafe fn test_body(&self) {
        // Small vectors.
        test_assign_non_trivial_10::<7, 7, 7, 7>();
        test_assign_non_trivial_10::<5, 7, 5, 7>();
        test_assign_non_trivial_10::<9, 7, 9, 7>();
        test_assign_non_trivial_0_();
        // Big vectors.
        test_assign_non_trivial::<10, 17, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_assign_non_trivial::<10, 15, 17, 15, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_assign_non_trivial::<10, 19, 17, 19, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_assign_non_trivial::<0, 7, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_assign_non_trivial::<0, 7, 5, 7, 5, i8, { INLINE_SIZE_0 }>();
        test_assign_non_trivial::<0, 5, 7, 5, 7, i8, { INLINE_SIZE_0 }>();
        // Small assigned to big.
        test_assign_non_trivial::<10, 17, 7, 17, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_assign_non_trivial_17();
        // Big assigned to small.
        test_assign_non_trivial_10::<7, 17, 7, 17>();
        test_assign_non_trivial_17_();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ASSIGN_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_assign_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ASSIGN_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssignNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1402)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1402), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1402), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestAssignNonTrivialTest>(TestFactoryImpl::<SmallVectorTestAssignNonTrivialTest>::new_small_vector_test_assign_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestAssignNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ASSIGN_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAssignNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestAssignNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ASSIGN_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestAssignNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestAssignNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_move_assign_non_trivial<
    const CAPACITY: usize,
    const SRC_SIZE: usize,
    const TRG_SIZE: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    array<NonTrivial, SRC_SIZE>: rt::Destroy,
    array<NonTrivial, TRG_SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SRC_SIZE>>: MakeNonTrivialArray<0>,
    Ptr<array<NonTrivial, TRG_SIZE>>: MakeNonTrivialArray<1000>,
{
    let src_isize: i32 = N;
    let trg_isize: i32 = M;
    rt::object!(array<NonTrivial, SRC_SIZE>, arr_src = <Ptr<array<NonTrivial, SRC_SIZE>> as MakeNonTrivialArray<0>>::make_non_trivial_array());
    rt::object!(array<NonTrivial, TRG_SIZE>, arr_trg = <Ptr<array<NonTrivial, TRG_SIZE>> as MakeNonTrivialArray<1000>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, src = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, trg = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_move_i32::<K>(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1438
    );
    expect_eq!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1439
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 1440);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1441
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1442
    );
    expect_le!(
        Ptr::to(&mut CAPACITY),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1443
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        1444
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1446
            );
        }
        i = i.wrapping_add(1);
    }
    {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))
            ),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1459
        );
        expect_eq_2!(
            trg_isize.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"trg_isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1460
        );
    }
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1465);
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_move_assign_non_trivial_10<
    const SRC_SIZE: usize,
    const TRG_SIZE: usize,
    const N: i32,
    const M: i32,
>()
where
    array<NonTrivial, SRC_SIZE>: rt::Destroy,
    array<NonTrivial, TRG_SIZE>: rt::Destroy,
    Ptr<array<NonTrivial, SRC_SIZE>>: MakeNonTrivialArray<0>,
    Ptr<array<NonTrivial, TRG_SIZE>>: MakeNonTrivialArray<1000>,
{
    let src_isize: i32 = N;
    let trg_isize: i32 = M;
    rt::object!(array<NonTrivial, SRC_SIZE>, arr_src = <Ptr<array<NonTrivial, SRC_SIZE>> as MakeNonTrivialArray<0>>::make_non_trivial_array());
    rt::object!(array<NonTrivial, TRG_SIZE>, arr_trg = <Ptr<array<NonTrivial, TRG_SIZE>> as MakeNonTrivialArray<1000>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, 10>, src = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 10>, trg = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_move_i32::<{ INLINE_SIZE_10 }>(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1438
    );
    expect_eq!(
        Ptr::to(&mut 10),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1439
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 1440);
    expect_eq!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1441
    );
    expect_le!(
        Ptr::to(&mut SRC_SIZE),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1442
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1443
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        1444
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1446
            );
        }
        i = i.wrapping_add(1);
    }
    {
        expect_eq!(
            src_isize.p(),
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))
            ),
            i32,
            i32,
            c"src_isize",
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1452
        );
        expect_eq!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1454
        );
        expect_eq_2!(
            max(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"std::max(src_isize, trg_isize)",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1456
        );
    }
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1465);
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveAssignNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestMoveAssignNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveAssignNonTrivialTest {
    pub unsafe fn test_body(&self) {
        // Small vectors.
        test_move_assign_non_trivial_10::<7, 7, 7, 7>();
        test_move_assign_non_trivial_10::<5, 7, 5, 7>();
        test_move_assign_non_trivial_10::<9, 7, 9, 7>();
        test_move_assign_non_trivial_0_();
        // Big vectors.
        test_move_assign_non_trivial::<10, 17, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_move_assign_non_trivial::<10, 15, 17, 15, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_move_assign_non_trivial::<10, 19, 17, 19, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_move_assign_non_trivial::<0, 7, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_move_assign_non_trivial::<0, 7, 5, 7, 5, i8, { INLINE_SIZE_0 }>();
        test_move_assign_non_trivial::<0, 5, 7, 5, 7, i8, { INLINE_SIZE_0 }>();
        // Small assigned to big.
        test_move_assign_non_trivial::<10, 17, 7, 17, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_move_assign_non_trivial_17();
        // Big assigned to small.
        test_move_assign_non_trivial_10::<7, 17, 7, 17>();
        test_move_assign_non_trivial_17_();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_ASSIGN_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_move_assign_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_MOVE_ASSIGN_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveAssignNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1470)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1470), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestMoveAssignNonTrivialTest>(TestFactoryImpl::<SmallVectorTestMoveAssignNonTrivialTest>::new_small_vector_test_move_assign_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestMoveAssignNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_MOVE_ASSIGN_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestMoveAssignNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestMoveAssignNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_MOVE_ASSIGN_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestMoveAssignNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestMoveAssignNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_iterators_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    const K: i32,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Forward.
    {
        let mut it = v.begin_mut();
        for i in 0..isize_ {
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.front()".p(), it, v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1504,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == N - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.back()".p(), it, v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1505,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v[i]".p(), it, v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1506,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.at(i)".p(), it, v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1507,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                it.value(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"it->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1508
            );
            it = it.add(1);
        }
        expect_eq_4!(it.p(), Ptr::to(&mut v.end_mut()), c"it", 1511);
        let mut i: i32 = N - 1;
        while i >= 0 {
            {
                it = it.sub(1);
                if i == 0 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.front()".p(), it, v.front()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1514,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                if i == N - 1 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.back()".p(), it, v.back_mut()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1515,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v[i]".p(), it, v.index_mut(i as usize)));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1516,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.at(i)".p(), it, v.at_mut(i as usize)));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1517,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_2!(
                    it.value(),
                    Ptr::to(&mut i.wrapping_add(1)),
                    i32,
                    i32,
                    c"it->value()",
                    c"i + 1",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    1518
                );
            }
            i -= 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<NonTrivial>, Ptr<NonTrivial>, ()>(c"it".p(), c"v.begin()".p(), it.p(), Ptr::to(&mut v.begin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1520,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1522
    );
    // Reverse.
    {
        let rit = v.rbegin_mut();
        let mut i: i32 = N - 1;
        while i >= 0 {
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.front()".p(), rit.deref(), v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1528,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == N - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.back()".p(), rit.deref(), v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1529,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v[i]".p(), rit.deref(), v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1530,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.at(i)".p(), rit.deref(), v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1531,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                rit.arrow().value(),
                Ptr::to(&mut i.wrapping_add(1)),
                i32,
                i32,
                c"rit->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1532
            );
            rit.inc();
            i -= 1;
        }
        expect_eq_6!(rit.p(), Ptr::to(&mut v.rend_mut()), NonTrivial, 1535);
        for i in 0..isize_ {
            rit.dec();
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.front()".p(), rit.deref(), v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1538,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == N - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.back()".p(), rit.deref(), v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1539,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v[i]".p(), rit.deref(), v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1540,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.at(i)".p(), rit.deref(), v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1541,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                rit.arrow().value(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"rit->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1542
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"rit".p(), c"v.rbegin()".p(), rit.p(), Ptr::to(&mut v.rbegin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1544,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1546
    );
    // For loops.
    {
        let mut s: i32 = 0;
        for at_1 in rt::each(v.begin_mut(), v.end_mut()) {
            rt::scoped!(NonTrivial, x = NonTrivial::new_copy(at_1));
            s = s.wrapping_add(*x.value());
        }
        expect_eq_2!(
            Ptr::to(&mut (N * K / 2)),
            s.p(),
            i32,
            i32,
            c"isize * (isize + 1) / 2",
            c"s",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1552
        );
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kCopyConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1554
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1555
    );
    expect_eq!(
        Ptr::to(&mut (2 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1556
    );
    NonTrivial::reset_counters();
    {
        let mut s: i32 = 0;
        for x in rt::each(v.begin_mut(), v.end_mut()) {
            s = s.wrapping_add(*x.value());
        }
        expect_eq_2!(
            Ptr::to(&mut (N * K / 2)),
            s.p(),
            i32,
            i32,
            c"isize * (isize + 1) / 2",
            c"s",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1561
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1563
    );
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        x.assign_move(Ptr::to(&mut rt::scoped(NonTrivial::with_val((*x.value()).wrapping_add(1000))).0));
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1001",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1566
        );
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1568
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1569
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1570
    );
    expect_eq_2!(
        Ptr::to(&mut (3 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"3 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1571
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestIteratorsNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestIteratorsNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestIteratorsNonTrivialTest {
    pub unsafe fn test_body(&self) {
        small_vector_unittest::test_iterators_non_trivial();
        test_iterators_non_trivial::<10, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 8>();
        test_iterators_non_trivial::<10, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 18>();
        test_iterators_non_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }, 8>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ITERATORS_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_iterators_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ITERATORS_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorsNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1575)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1575), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1575), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestIteratorsNonTrivialTest>(TestFactoryImpl::<SmallVectorTestIteratorsNonTrivialTest>::new_small_vector_test_iterators_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestIteratorsNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ITERATORS_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestIteratorsNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestIteratorsNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ITERATORS_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestIteratorsNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestIteratorsNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_accessors_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Front.
    {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1594,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            v.front().value(),
            i32,
            i32,
            c"1",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1595
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.front().value()).wrapping_add(1000)));
            v.front().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1597,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1001),
            v.front().value(),
            i32,
            i32,
            c"1001",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1598
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.front().value()).wrapping_sub(1000)));
            v.front().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1600,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 1),
            v.front().value(),
            i32,
            i32,
            c"1",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1601
        );
    }
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1603
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1604
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1605
    );
    expect_eq!(
        Ptr::to(&mut 6),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1606
    );
    NonTrivial::reset_counters();
    // Back.
    {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(SIZE - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1611,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            isize_.p(),
            v.back_mut().value(),
            i32,
            i32,
            c"isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1612
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.back_mut().value()).wrapping_add(1000)));
            v.back_mut().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(SIZE - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1614,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (1000 + N)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1615
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.back_mut().value()).wrapping_sub(1000)));
            v.back_mut().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(SIZE - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1617,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            isize_.p(),
            v.back_mut().value(),
            i32,
            i32,
            c"isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1618
        );
    }
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1620
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1621
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1622
    );
    expect_eq!(
        Ptr::to(&mut 6),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1623
    );
    NonTrivial::reset_counters();
    // At, operator[].
    for i in 0..isize_ {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1629,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1630
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.at_mut(i as usize).value()).wrapping_add(1000)));
            v.at_mut(i as usize).assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1632,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1001",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1633
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.at_mut(i as usize).value()).wrapping_sub(1000)));
            v.at_mut(i as usize).assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1635,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1636
        );
    }
    expect_eq!(
        Ptr::to(&mut (2 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1639
    );
    expect_eq!(
        Ptr::to(&mut (2 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1640
    );
    expect_eq!(
        Ptr::to(&mut (2 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1641
    );
    expect_eq!(
        Ptr::to(&mut (6 * N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1642
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAccessorsNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestAccessorsNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestAccessorsNonTrivialTest {
    pub unsafe fn test_body(&self) {
        small_vector_unittest::test_accessors_non_trivial();
        test_accessors_non_trivial::<10, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_accessors_non_trivial::<10, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_accessors_non_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ACCESSORS_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_accessors_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ACCESSORS_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessorsNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1647)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1647), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1647), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestAccessorsNonTrivialTest>(TestFactoryImpl::<SmallVectorTestAccessorsNonTrivialTest>::new_small_vector_test_accessors_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestAccessorsNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ACCESSORS_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestAccessorsNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestAccessorsNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ACCESSORS_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestAccessorsNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestAccessorsNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_push_pop_non_trivial_0<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 0;
    let iadded: i32 = N;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.push_back_i32(Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000i32.wrapping_add(i))).0));
        expect_eq!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1668
        );
        expect_le!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1669
        );
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i",
            c"v[size + i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1670
        );
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1672
    );
    {
        expect_le_4!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            c"iadded",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1678
        );
        expect_le_3!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            c"iadded",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1679
        );
    }
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + N - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1685
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (0 + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1687
        );
        expect_le!(
            Ptr::to(&mut (0 + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1688
        );
        expect_eq_2!(
            Ptr::to(&mut (1000 + N - 2)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 2",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1689
        );
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1695
        );
        expect_le_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1696
        );
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1699
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1700
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(0);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1706
        );
        expect_le!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1707
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1708);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1709);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1710,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1712
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1713
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_push_pop_non_trivial<const SIZE: usize, const ADDED: usize, const N: i32, const M: i32>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let iadded: i32 = M;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.push_back_i32(Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000i32.wrapping_add(i))).0));
        expect_eq!(
            Ptr::to(&mut SIZE.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1668
        );
        expect_le!(
            Ptr::to(&mut SIZE.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1669
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i].value()".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(SIZE.wrapping_add(i as usize)).value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1670,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1672
    );
    {
        expect_le_4!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            c"iadded",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1678
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_i32(c"iadded".p(), c"ElementType::GetCounter(kDestructor)".p(), iadded.p(), Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1679,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + M - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1685
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (SIZE + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1687
        );
        expect_le!(
            Ptr::to(&mut (SIZE + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1688
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + iadded - 2".p(), c"v.back().value()".p(), Ptr::to(&mut (1000 + M - 2)), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1689,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1695
        );
        expect_le!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1696
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back().value()".p(), isize_.p(), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1697,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1699
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1700
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(SIZE);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1706
        );
        expect_le!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1707
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1708);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1709);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1710,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1712
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1713
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_push_pop_non_trivial_7<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 7;
    let iadded: i32 = N;
    rt::object!(array<NonTrivial, 7>, arr = make_non_trivial_array_7::<1>());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.push_back_i32(Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000i32.wrapping_add(i))).0));
        expect_eq!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1668
        );
        expect_le!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1669
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i].value()".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(7usize.wrapping_add(i as usize)).value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1670,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1672
    );
    {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1674
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1675
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"3 * iadded".p(), c"ElementType::GetCounter(kAll)".p(), Ptr::to(&mut (3 * N)), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1676,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + N - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1685
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (7 + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1687
        );
        expect_le!(
            Ptr::to(&mut (7 + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1688
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + iadded - 2".p(), c"v.back().value()".p(), Ptr::to(&mut (1000 + N - 2)), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1689,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1695
        );
        expect_le!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1696
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back().value()".p(), isize_.p(), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1697,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1699
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1700
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(7);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1706
        );
        expect_le!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1707
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1708);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1709);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1710,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1712
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1713
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestPushPopNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestPushPopNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestPushPopNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_push_pop_non_trivial_7::<2, 2>();
        test_push_pop_non_trivial_7::<3, 3>();
        test_push_pop_non_trivial::<7, 5, 7, 5>();
        test_push_pop_non_trivial::<10, 2, 10, 2>();
        test_push_pop_non_trivial::<17, 2, 17, 2>();
        test_push_pop_non_trivial_0::<7, 7>();
        test_push_pop_non_trivial_0::<17, 17>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_PUSH_POP_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_push_pop_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_PUSH_POP_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushPopNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1718)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1718), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1718), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestPushPopNonTrivialTest>(TestFactoryImpl::<SmallVectorTestPushPopNonTrivialTest>::new_small_vector_test_push_pop_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestPushPopNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_PUSH_POP_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestPushPopNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestPushPopNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_PUSH_POP_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestPushPopNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestPushPopNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_emplace_pop_non_trivial_0<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 0;
    let iadded: i32 = N;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back_4::<i32, i32>(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1742
        );
        expect_le!(
            Ptr::to(&mut (i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1743
        );
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i",
            c"v[size + i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1744
        );
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1746
    );
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + N - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1754
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (0 + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1756
        );
        expect_le!(
            Ptr::to(&mut (0 + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1757
        );
        expect_eq_2!(
            Ptr::to(&mut (1000 + N - 2)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 2",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1758
        );
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1764
        );
        expect_le_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1765
        );
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1768
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1769
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(0);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1775
        );
        expect_le!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1776
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1777);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1778);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1779,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1781
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1782
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_emplace_pop_non_trivial<const SIZE: usize, const ADDED: usize, const N: i32, const M: i32>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let iadded: i32 = M;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back_4::<i32, i32>(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut SIZE.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1742
        );
        expect_le!(
            Ptr::to(&mut SIZE.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1743
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i].value()".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(SIZE.wrapping_add(i as usize)).value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1744,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1746
    );
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + M - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1754
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (SIZE + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1756
        );
        expect_le!(
            Ptr::to(&mut (SIZE + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1757
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + iadded - 2".p(), c"v.back().value()".p(), Ptr::to(&mut (1000 + M - 2)), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1758,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1764
        );
        expect_le!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1765
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back().value()".p(), isize_.p(), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1766,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1768
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1769
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(SIZE);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1775
        );
        expect_le!(
            Ptr::to(&mut SIZE),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1776
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1777);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1778);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1779,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1781
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1782
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_emplace_pop_non_trivial_7<const ADDED: usize, const N: i32>() {
    let isize_: i32 = 7;
    let iadded: i32 = N;
    rt::object!(array<NonTrivial, 7>, arr = make_non_trivial_array_7::<1>());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back_4::<i32, i32>(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1742
        );
        expect_le!(
            Ptr::to(&mut 7usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1743
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i].value()".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(7usize.wrapping_add(i as usize)).value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1744,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1746
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"iadded".p(), c"ElementType::GetCounter(kAll)".p(), iadded.p(), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1748,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    NonTrivial::reset_counters();
    // Pop one element.
    {
        expect_eq!(
            Ptr::to(&mut (1000 + N - 1)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + iadded - 1",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1754
        );
        v.pop_back_2(1);
        expect_eq!(
            Ptr::to(&mut (7 + ADDED - 1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + added - 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1756
        );
        expect_le!(
            Ptr::to(&mut (7 + ADDED - 1)),
            Ptr::to(&mut v.capacity()),
            c"size + added - 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1757
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + iadded - 2".p(), c"v.back().value()".p(), Ptr::to(&mut (1000 + N - 2)), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1758,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop the remaining elements that were added.
    {
        v.pop_back_2(ADDED - 1);
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1764
        );
        expect_le!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1765
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back().value()".p(), isize_.p(), v.back_mut().value()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1766,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1768
    );
    expect_eq!(
        iadded.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"iadded",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1769
    );
    NonTrivial::reset_counters();
    // Pop all elements.
    {
        v.pop_back_2(7);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1775
        );
        expect_le!(
            Ptr::to(&mut 7),
            Ptr::to(&mut v.capacity()),
            c"size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1776
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 1777);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 1778);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1779,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1781
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1782
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEmplacePopNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEmplacePopNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEmplacePopNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_emplace_pop_non_trivial_7::<2, 2>();
        test_emplace_pop_non_trivial_7::<3, 3>();
        test_emplace_pop_non_trivial::<7, 5, 7, 5>();
        test_emplace_pop_non_trivial::<10, 2, 10, 2>();
        test_emplace_pop_non_trivial::<17, 2, 17, 2>();
        test_emplace_pop_non_trivial_0::<7, 7>();
        test_emplace_pop_non_trivial_0::<17, 17>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_EMPLACE_POP_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_emplace_pop_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_EMPLACE_POP_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmplacePopNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1787)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1787), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1787), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEmplacePopNonTrivialTest>(TestFactoryImpl::<SmallVectorTestEmplacePopNonTrivialTest>::new_small_vector_test_emplace_pop_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEmplacePopNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_EMPLACE_POP_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEmplacePopNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEmplacePopNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_EMPLACE_POP_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestEmplacePopNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEmplacePopNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_simple_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const POS: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let ipos: i32 = M;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.insert_i32(v.begin_mut().add(POS), Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000)).0));
    expect_eq!(
        Ptr::to(&mut SIZE.wrapping_add(1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1811
    );
    expect_le!(
        Ptr::to(&mut SIZE.wrapping_add(1)),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1812
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1813
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(POS).value(),
        i32,
        i32,
        c"1000",
        c"v[pos].value()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1814
    );
    let mut i: i32 = M + 1;
    while i < N + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1815
            );
        }
        i = i.wrapping_add(1);
    }
    if SIZE + 1 <= real_capacity {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1818
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1819
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1820
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1821
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1822
        );
        expect_eq_2!(
            Ptr::to(&mut (N - M + 4)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 4",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1823
        );
    } else {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1825
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1826
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1827
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1828
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1829
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1830
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * N - M + 4)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 4",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1831
        );
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertSimpleNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertSimpleNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertSimpleNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_simple_non_trivial::<10, 7, 0, 7, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 7, 4, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 7, 7, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 10, 0, 10, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 10, 4, 10, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 10, 7, 10, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 17, 0, 17, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 17, 13, 17, 13, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_simple_non_trivial::<10, 17, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_insert_simple_non_trivial();
        test_insert_simple_non_trivial::<0, 7, 0, 7, 0, i8, { INLINE_SIZE_0 }>();
        test_insert_simple_non_trivial::<0, 7, 4, 7, 4, i8, { INLINE_SIZE_0 }>();
        test_insert_simple_non_trivial::<0, 7, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_SIMPLE_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_simple_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_SIMPLE_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertSimpleNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1837)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1837), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1837), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertSimpleNonTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertSimpleNonTrivialTest>::new_small_vector_test_insert_simple_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertSimpleNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_SIMPLE_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertSimpleNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertSimpleNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_SIMPLE_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertSimpleNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertSimpleNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_multiple_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const POS: usize,
    const ADDED: usize,
    const N: i32,
    const M: i32,
    const K: i32,
    T: Copy,
    const L: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let ipos: i32 = M;
    let iadded: i32 = K;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<L>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.insert_usize_i32(v.begin_mut().add(POS), ADDED, Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000)).0));
    expect_eq!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1868
    );
    expect_le!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1869
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1870
        );
    }
    for i in ipos..M + K {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1871
        );
    }
    for i in M + K..N + K {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1873
        );
    }
    if SIZE + ADDED <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1877
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1878
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1879
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1880
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1881
        );
        expect_eq_2!(
            Ptr::to(&mut (N - M + 2 * K + 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded + 2",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1882
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1884
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1885
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1886
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1887
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1888
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1889
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * N - M + 2 * K + 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded + 2",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1890
        );
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertMultipleNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertMultipleNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertMultipleNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_multiple_non_trivial::<10, 7, 0, 2, 7, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 4, 2, 7, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 7, 2, 7, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 0, 3, 7, 0, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 4, 3, 7, 4, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 7, 3, 7, 7, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 0, 4, 7, 0, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 4, 4, 7, 4, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 7, 7, 4, 7, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 10, 0, 2, 10, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 10, 4, 2, 10, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 10, 7, 2, 10, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 17, 0, 2, 17, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 17, 13, 2, 17, 13, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_multiple_non_trivial::<10, 17, 17, 2, 17, 17, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_insert_multiple_non_trivial();
        test_insert_multiple_non_trivial::<0, 7, 0, 2, 7, 0, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_multiple_non_trivial::<0, 7, 4, 2, 7, 4, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_multiple_non_trivial::<0, 7, 7, 2, 7, 7, 2, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_MULTIPLE_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_multiple_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_MULTIPLE_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertMultipleNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1896)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1896), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1896), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertMultipleNonTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertMultipleNonTrivialTest>::new_small_vector_test_insert_multiple_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertMultipleNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_MULTIPLE_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertMultipleNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertMultipleNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_MULTIPLE_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertMultipleNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertMultipleNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_list_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const POS: usize,
    const ADDED: usize,
    const N: i32,
    const M: i32,
    const K: i32,
    T: Copy,
    const L: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let ipos: i32 = M;
    let iadded: i32 = K;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<L>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    rt::temp!(t, [NonTrivial; 2]);
    *t.p().m() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001)];
    let v2 = initializer_list::<NonTrivial>::of(t.live().raw());
    rt::temp!(t_2, [NonTrivial; 3]);
    *t_2.p().m() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001), NonTrivial::with_val(1002)];
    let v3 = initializer_list::<NonTrivial>::of(t_2.live().raw());
    rt::temp!(t_3, [NonTrivial; 4]);
    *t_3.p().m() = [
        NonTrivial::with_val(1000),
        NonTrivial::with_val(1001),
        NonTrivial::with_val(1002),
        NonTrivial::with_val(1003),
    ];
    let v4 = initializer_list::<NonTrivial>::of(t_3.live().raw());
    NonTrivial::reset_counters();
    match ADDED {
        2 => {
            v.insert_as_i32(v.begin_mut().add(POS), v2);
        }
        3 => {
            v.insert_as_i32(v.begin_mut().add(POS), v3);
        }
        4 => {
            v.insert_as_i32(v.begin_mut().add(POS), v4);
        }
        _ => {
            unreachable!();
        }
    }
    expect_eq!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1950
    );
    expect_le!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1951
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1952
        );
    }
    for i in ipos..M + K {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1954
        );
    }
    for i in M + K..N + K {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1957
        );
    }
    if SIZE + ADDED <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1961
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1962
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1963
        );
        expect_eq_2!(
            Ptr::to(&mut (N - M + 2 * K)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1964
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1966
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1967
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1968
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1969
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1970
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * N - M + 2 * K)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1971
        );
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertListNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertListNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertListNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_list_non_trivial::<10, 7, 0, 2, 7, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 4, 2, 7, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 7, 2, 7, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 0, 3, 7, 0, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 4, 3, 7, 4, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 7, 3, 7, 7, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 0, 4, 7, 0, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 4, 4, 7, 4, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 7, 7, 4, 7, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 10, 0, 2, 10, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 10, 4, 2, 10, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 10, 7, 2, 10, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 17, 0, 2, 17, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 17, 13, 2, 17, 13, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_list_non_trivial::<10, 17, 17, 2, 17, 17, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_insert_list_non_trivial();
        test_insert_list_non_trivial::<0, 7, 0, 2, 7, 0, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_list_non_trivial::<0, 7, 4, 2, 7, 4, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_list_non_trivial::<0, 7, 7, 2, 7, 7, 2, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_LIST_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_list_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_LIST_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertListNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1977)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1977), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 1977), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertListNonTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertListNonTrivialTest>::new_small_vector_test_insert_list_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertListNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_LIST_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertListNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertListNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_LIST_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertListNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertListNonTrivialTestVtable {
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

pub trait MakeNonTrivialArray_2<const START: i32>: Sized {
    unsafe fn make_non_trivial_array(ret: Self);
}

#[cfg(feature = "unittests")]
pub unsafe fn test_insert_iter_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const POS: usize,
    const ADDED: usize,
    const N: i32,
    const M: i32,
    const K: i32,
    T: Copy,
    const L: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    array<NonTrivial, ADDED>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
    Ptr<array<NonTrivial, ADDED>>: MakeNonTrivialArray_2<1000>,
{
    let isize_: i32 = N;
    let ipos: i32 = M;
    let iadded: i32 = K;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<L>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    rt::object!(array<NonTrivial, ADDED>, mut append = <Ptr<array<NonTrivial, ADDED>> as MakeNonTrivialArray_2<1000>>::make_non_trivial_array());
    NonTrivial::reset_counters();
    v.insert_with_end_i32(v.begin_mut().add(POS), append.begin_mut(), append.end_mut());
    expect_eq!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2015
    );
    expect_le!(
        Ptr::to(&mut (SIZE + ADDED)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2016
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2017
        );
    }
    for i in ipos..M + K {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2019
        );
    }
    for i in M + K..N + K {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2022
        );
    }
    if SIZE + ADDED <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2026
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2027
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2028
        );
        expect_eq_2!(
            Ptr::to(&mut (N - M + 2 * K)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2029
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2031
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2032
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2033
        );
        expect_eq!(
            Ptr::to(&mut (N - M)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2034
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2035
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * N - M + 2 * K)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2036
        );
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertIterNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestInsertIterNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertIterNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_insert_iter_non_trivial::<10, 7, 0, 2, 7, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 4, 2, 7, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 7, 2, 7, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 0, 3, 7, 0, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 4, 3, 7, 4, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 7, 3, 7, 7, 3, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 0, 4, 7, 0, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 4, 4, 7, 4, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 7, 7, 4, 7, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 10, 0, 2, 10, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 10, 4, 2, 10, 4, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 10, 7, 2, 10, 7, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 17, 0, 2, 17, 0, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 17, 13, 2, 17, 13, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_insert_iter_non_trivial::<10, 17, 17, 2, 17, 17, 2, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_insert_iter_non_trivial();
        test_insert_iter_non_trivial::<0, 7, 0, 2, 7, 0, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_iter_non_trivial::<0, 7, 4, 2, 7, 4, 2, i8, { INLINE_SIZE_0 }>();
        test_insert_iter_non_trivial::<0, 7, 7, 2, 7, 7, 2, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_ITER_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_insert_iter_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_INSERT_ITER_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InsertIterNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2042)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2042), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2042), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestInsertIterNonTrivialTest>(TestFactoryImpl::<SmallVectorTestInsertIterNonTrivialTest>::new_small_vector_test_insert_iter_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestInsertIterNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_INSERT_ITER_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestInsertIterNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestInsertIterNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_INSERT_ITER_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestInsertIterNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestInsertIterNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_erase_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const POS: usize,
    const N: i32,
    T: Copy,
    const M: usize,
    const K: i32,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let ipos: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.erase_erase_start(v.begin_mut().add(POS), v.end_mut());
    expect_eq!(
        Ptr::to(&mut POS),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2078
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2079
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2080
        );
    }
    expect_eq!(
        Ptr::to(&mut (K - N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize - ipos",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2082
    );
    expect_eq!(
        Ptr::to(&mut (K - N)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize - ipos",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2083
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestEraseNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_erase_non_trivial::<10, 7, 0, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 7>();
        test_erase_non_trivial::<10, 7, 4, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 7>();
        test_erase_non_trivial::<10, 7, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 7>();
        test_erase_non_trivial::<10, 10, 0, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 10>();
        test_erase_non_trivial::<10, 10, 4, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 10>();
        test_erase_non_trivial::<10, 10, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 10>();
        test_erase_non_trivial::<10, 17, 0, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 17>();
        test_erase_non_trivial::<10, 17, 13, 13, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 17>();
        test_erase_non_trivial::<10, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }, 17>();
        small_vector_unittest::test_erase_non_trivial();
        test_erase_non_trivial::<0, 7, 0, 0, i8, { INLINE_SIZE_0 }, 7>();
        test_erase_non_trivial::<0, 7, 4, 4, i8, { INLINE_SIZE_0 }, 7>();
        test_erase_non_trivial::<0, 7, 7, 7, i8, { INLINE_SIZE_0 }, 7>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_erase_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_ERASE_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EraseNonTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2088,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2088,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2088,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestEraseNonTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestEraseNonTrivialTest>::new_small_vector_test_erase_non_trivial_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestEraseNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_ERASE_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestEraseNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestEraseNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_ERASE_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestEraseNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestEraseNonTrivialTestVtable {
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

#[inline]
pub unsafe fn size_diff(x: i32, y: i32) -> i32 { if x > y { x.wrapping_sub(y) } else { 0 } }

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_non_trivial_0<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 0;
    let new_isize: i32 = N;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.resize_3(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2119
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2121
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2123
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i + 1",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2126
            );
        }
        i += 1;
    }
    if NEW_SIZE <= real_capacity {
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2131
        );
        expect_eq!(
            Ptr::to(&mut size_diff(isize_, new_isize)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"size_diff(isize, new_isize)",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2133
        );
        expect_eq_2!(
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::DefaultConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::Destructor))
            ),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"ElementType::GetCounter(kDefaultConstructor) + ElementType::GetCounter(kDestructor)",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2136
        );
    } else {
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2139
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2140
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2141
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor).wrapping_add(NonTrivial::get_counter(CounterType::MoveConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kDefaultConstructor) + ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2145);
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const NEW_SIZE: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let new_isize: i32 = M;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.resize_3(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2119
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2121
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2123
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i + 1",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2126
            );
        }
        i += 1;
    }
    if NEW_SIZE <= real_capacity {
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2131
        );
        expect_eq!(
            Ptr::to(&mut size_diff(isize_, new_isize)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"size_diff(isize, new_isize)",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2133
        );
        expect_eq_2!(
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::DefaultConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::Destructor))
            ),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"ElementType::GetCounter(kDefaultConstructor) + ElementType::GetCounter(kDestructor)",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2136
        );
    } else {
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2139
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2140
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2141
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor).wrapping_add(NonTrivial::get_counter(CounterType::MoveConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kDefaultConstructor) + ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2145);
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestResizeNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_resize_non_trivial::<10, 7, 0, 7, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 7, 4, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 7, 7, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 7, 9, 7, 9, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 7, 10, 7, 10, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 7, 12, 7, 12, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 17, 0, 17, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 17, 7, 17, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 17, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 17, 20, 17, 20, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial::<10, 17, 100, 17, 100, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_non_trivial_0::<0, 0>();
        test_resize_non_trivial_0::<5, 5>();
        test_resize_non_trivial::<0, 7, 0, 7, 0, i8, { INLINE_SIZE_0 }>();
        test_resize_non_trivial::<0, 7, 4, 7, 4, i8, { INLINE_SIZE_0 }>();
        test_resize_non_trivial::<0, 7, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_resize_non_trivial::<0, 7, 10, 7, 10, i8, { INLINE_SIZE_0 }>();
        test_resize_non_trivial::<0, 7, 100, 7, 100, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_resize_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESIZE_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResizeNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2151)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2151), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestResizeNonTrivialTest>(TestFactoryImpl::<SmallVectorTestResizeNonTrivialTest>::new_small_vector_test_resize_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESIZE_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestResizeNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestResizeNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestResizeNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_init_non_trivial_0<const NEW_SIZE: usize, const N: i32>() {
    let isize_: i32 = 0;
    let new_isize: i32 = N;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.resize_with_initial_value_i32(NEW_SIZE, Ptr::to(&mut rt::scoped(NonTrivial::with_val(42)).0));
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2185
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2187
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2189
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i + 1",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2192
            );
        }
        i += 1;
    }
    for i in isize_..new_isize {
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"42",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2194
        );
    }
    if NEW_SIZE <= real_capacity {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2197
        );
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2199
        );
        expect_eq!(
            Ptr::to(&mut size_diff(isize_, new_isize).wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"size_diff(isize, new_isize) + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2201
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor).wrapping_add(NonTrivial::get_counter(CounterType::CopyConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kExplicitConstructor) + ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2205);
    } else {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2207
        );
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2209
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2210
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2211
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor).wrapping_add(NonTrivial::get_counter(CounterType::CopyConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kExplicitConstructor) + ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2216);
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
pub unsafe fn test_resize_init_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const NEW_SIZE: usize,
    const N: i32,
    const M: i32,
    T: Copy,
    const K: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    let new_isize: i32 = M;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<K>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.resize_with_initial_value_i32(NEW_SIZE, Ptr::to(&mut rt::scoped(NonTrivial::with_val(42)).0));
    expect_eq!(
        Ptr::to(&mut NEW_SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"new_size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2185
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2187
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2189
        );
    }
    let mut i: i32 = 0;
    while i < isize_.min(new_isize) {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i + 1",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2192
            );
        }
        i += 1;
    }
    for i in isize_..new_isize {
        expect_eq_2!(
            Ptr::to(&mut 42),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"42",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2194
        );
    }
    if NEW_SIZE <= real_capacity {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2197
        );
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2199
        );
        expect_eq!(
            Ptr::to(&mut size_diff(isize_, new_isize).wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"size_diff(isize, new_isize) + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2201
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor).wrapping_add(NonTrivial::get_counter(CounterType::CopyConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kExplicitConstructor) + ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2205);
    } else {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2207
        );
        expect_eq!(
            Ptr::to(&mut size_diff(new_isize, isize_)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
            i32,
            i32,
            c"size_diff(new_isize, isize)",
            c"ElementType::GetCounter(kCopyConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2209
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2210
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2211
        );
        expect_eq_2!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor).wrapping_add(NonTrivial::get_counter(CounterType::CopyConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveConstructor)).wrapping_add(NonTrivial::get_counter(CounterType::Destructor))), Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), i32, i32, c"ElementType::GetCounter(kExplicitConstructor) + ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)", c"ElementType::GetCounter(kAll)", c"../../test/unittests/base/small-vector-unittest.cc", 2216);
    }
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeInitNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestResizeInitNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeInitNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_resize_init_non_trivial::<10, 7, 0, 7, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 7, 4, 7, 4, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 7, 7, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 7, 9, 7, 9, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 7, 10, 7, 10, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 7, 12, 7, 12, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 17, 0, 17, 0, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 17, 7, 17, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 17, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 17, 20, 17, 20, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial::<10, 17, 100, 17, 100, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_resize_init_non_trivial_0::<0, 0>();
        test_resize_init_non_trivial_0::<5, 5>();
        test_resize_init_non_trivial::<0, 7, 0, 7, 0, i8, { INLINE_SIZE_0 }>();
        test_resize_init_non_trivial::<0, 7, 4, 7, 4, i8, { INLINE_SIZE_0 }>();
        test_resize_init_non_trivial::<0, 7, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_resize_init_non_trivial::<0, 7, 10, 7, 10, i8, { INLINE_SIZE_0 }>();
        test_resize_init_non_trivial::<0, 7, 100, 7, 100, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_INIT_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_resize_init_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESIZE_INIT_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResizeInitNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2222)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2222), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestResizeInitNonTrivialTest>(TestFactoryImpl::<SmallVectorTestResizeInitNonTrivialTest>::new_small_vector_test_resize_init_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestResizeInitNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESIZE_INIT_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestResizeInitNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestResizeInitNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESIZE_INIT_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestResizeInitNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestResizeInitNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_reserve_non_trivial_0<const NEW_SIZE: usize>() {
    let isize_: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.reserve_usize(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2255
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2257
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2259
        );
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2261
        );
    }
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2264
        );
    } else {
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2266
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2267
        );
        expect_eq_2!(
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::Destructor))
            ),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2270
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn test_reserve_non_trivial<
    const CAPACITY: usize,
    const SIZE: usize,
    const NEW_SIZE: usize,
    const N: i32,
    T: Copy,
    const M: usize,
>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.reserve_usize(NEW_SIZE);
    expect_eq!(
        Ptr::to(&mut SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2255
    );
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2257
        );
    } else {
        expect_le_2!(
            Ptr::to(&mut NEW_SIZE),
            Ptr::to(&mut v.capacity()),
            c"new_size",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2259
        );
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2261
        );
    }
    if NEW_SIZE <= real_capacity {
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2264
        );
    } else {
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2266
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2267
        );
        expect_eq_2!(
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::Destructor))
            ),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor)",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2270
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestReserveNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestReserveNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestReserveNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_reserve_non_trivial::<10, 7, 0, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 7, 4, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 7, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 7, 9, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 7, 10, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 7, 12, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 17, 0, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 17, 7, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 17, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 17, 20, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial::<10, 17, 100, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_reserve_non_trivial_0::<0>();
        test_reserve_non_trivial_0::<5>();
        test_reserve_non_trivial::<0, 7, 0, 7, i8, { INLINE_SIZE_0 }>();
        test_reserve_non_trivial::<0, 7, 4, 7, i8, { INLINE_SIZE_0 }>();
        test_reserve_non_trivial::<0, 7, 7, 7, i8, { INLINE_SIZE_0 }>();
        test_reserve_non_trivial::<0, 7, 10, 7, i8, { INLINE_SIZE_0 }>();
        test_reserve_non_trivial::<0, 7, 100, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESERVE_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_reserve_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_RESERVE_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReserveNonTrivial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2275)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2275), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestReserveNonTrivialTest>(TestFactoryImpl::<SmallVectorTestReserveNonTrivialTest>::new_small_vector_test_reserve_non_trivial_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestReserveNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_RESERVE_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestReserveNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestReserveNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_RESERVE_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestReserveNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestReserveNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn test_clear_non_trivial<const CAPACITY: usize, const SIZE: usize, const N: i32, T: Copy, const M: usize>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    {
        v.clear_2();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2308
        );
        expect_eq!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2309
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 2310);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 2311);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    2312,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2314
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2315
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestClearNonTrivialTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestClearNonTrivialTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestClearNonTrivialTest {
    pub unsafe fn test_body(&self) {
        test_clear_non_trivial::<10, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_clear_non_trivial::<10, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_clear_non_trivial();
        test_clear_non_trivial::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CLEAR_NON_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_clear_non_trivial_test_test_info() {
    *SMALL_VECTOR_TEST_CLEAR_NON_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearNonTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2320,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2320,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2320,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestClearNonTrivialTest>(
                    TestFactoryImpl::<SmallVectorTestClearNonTrivialTest>::new_small_vector_test_clear_non_trivial_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestClearNonTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_CLEAR_NON_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestClearNonTrivialTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestClearNonTrivialTest),
    pub delete: unsafe fn(*mut SmallVectorTestClearNonTrivialTest),
    pub set_up: unsafe fn(*mut SmallVectorTestClearNonTrivialTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestClearNonTrivialTest),
    pub test_body: unsafe fn(*mut SmallVectorTestClearNonTrivialTest),
    pub setup: unsafe fn(*mut SmallVectorTestClearNonTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_CLEAR_NON_TRIVIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestClearNonTrivialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestClearNonTrivialTestVtable {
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

#[cfg(feature = "unittests")]
pub unsafe fn copy_assign<const CAPACITY: usize, T: Copy>(
    trg: Ptr<SmallVector<NonTrivial, CAPACITY, T>>,
    src: Ptr<SmallVector<NonTrivial, CAPACITY, T>>,
) {
    trg.assign_i32(src);
}

#[cfg(feature = "unittests")]
pub unsafe fn move_assign<const CAPACITY: usize, T: Copy, const N: usize>(
    trg: Ptr<SmallVector<NonTrivial, CAPACITY, T>>,
    src: Ptr<SmallVector<NonTrivial, CAPACITY, T>>,
) {
    trg.assign_move_i32::<N>(src);
}

#[cfg(feature = "unittests")]
pub unsafe fn test_no_assign<const CAPACITY: usize, const SIZE: usize, const N: i32, T: Copy, const M: usize>()
where
    array<NonTrivial, SIZE>: rt::Destroy,
    SmallVector<NonTrivial, CAPACITY, T>: rt::Destroy,
    Ptr<array<NonTrivial, SIZE>>: MakeNonTrivialArray<1>,
{
    let isize_: i32 = N;
    rt::object!(array<NonTrivial, SIZE>, arr = <Ptr<array<NonTrivial, SIZE>> as MakeNonTrivialArray<1>>::make_non_trivial_array());
    rt::object!(SmallVector<NonTrivial, CAPACITY, T>, v = SmallVector::<NonTrivial, CAPACITY, T>::construct_with_init_span::<M>(span::from_value(vector_of_array(arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    copy_assign(v, v);
    expect_eq!(
        Ptr::to(&mut SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2351
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2352
    );
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2353
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2355
    );
    NonTrivial::reset_counters();
    move_assign::<_, _, M>(v, v);
    expect_eq!(
        Ptr::to(&mut SIZE),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2360
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2361
    );
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2362
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2364
    );
    NonTrivial::reset_counters();
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestNoAssignTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestNoAssignTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestNoAssignTest {
    pub unsafe fn test_body(&self) {
        test_no_assign::<10, 7, 7, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        test_no_assign::<10, 17, 17, rt::Room<NonTrivial>, { INLINE_SIZE_10 }>();
        small_vector_unittest::test_no_assign();
        test_no_assign::<0, 7, 7, i8, { INLINE_SIZE_0 }>();
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_NO_ASSIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_no_assign_test_test_info() {
    *SMALL_VECTOR_TEST_NO_ASSIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoAssign".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2369,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2369,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2369,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestNoAssignTest>(
                    TestFactoryImpl::<SmallVectorTestNoAssignTest>::new_small_vector_test_no_assign_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestNoAssignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_NO_ASSIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestNoAssignTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestNoAssignTest),
    pub delete: unsafe fn(*mut SmallVectorTestNoAssignTest),
    pub set_up: unsafe fn(*mut SmallVectorTestNoAssignTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestNoAssignTest),
    pub test_body: unsafe fn(*mut SmallVectorTestNoAssignTest),
    pub setup: unsafe fn(*mut SmallVectorTestNoAssignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_NO_ASSIGN_TEST_VTABLE: rt::Const<(rt::VTable<SmallVectorTestNoAssignTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallVectorTestNoAssignTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestStackTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestStackTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stack = stack::<i32, SmallVector<i32, 2>>::construct());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut stack.size()),
            u32,
            usize,
            c"0U",
            c"stack.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2378
        );
        stack.push(1);
        stack.push(2);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut stack.size()),
            u32,
            usize,
            c"2U",
            c"stack.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2381
        );
        // This will now trigger SmallVector to allocate external storage.
        stack.push(3);
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut stack.size()),
            u32,
            usize,
            c"3U",
            c"stack.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2384
        );
        expect_eq!(
            Ptr::to(&mut 3),
            stack.top_mut(),
            i32,
            i32,
            c"3",
            c"stack.top()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2385
        );
        stack.pop();
        expect_eq!(
            Ptr::to(&mut 2),
            stack.top_mut(),
            i32,
            i32,
            c"2",
            c"stack.top()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2387
        );
        stack.pop();
        expect_eq!(
            Ptr::to(&mut 1),
            stack.top_mut(),
            i32,
            i32,
            c"1",
            c"stack.top()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2389
        );
        stack.pop();
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut stack.size()),
            u32,
            usize,
            c"0U",
            c"stack.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2391
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_stack_test_test_info() {
    *SMALL_VECTOR_TEST_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Stack".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2376,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2376,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                2376,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestStackTest>(TestFactoryImpl::<
                    SmallVectorTestStackTest,
                >::new_small_vector_test_stack_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestStackTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestStackTest),
    pub delete: unsafe fn(*mut SmallVectorTestStackTest),
    pub set_up: unsafe fn(*mut SmallVectorTestStackTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestStackTest),
    pub test_body: unsafe fn(*mut SmallVectorTestStackTest),
    pub setup: unsafe fn(*mut SmallVectorTestStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_STACK_TEST_VTABLE: rt::Const<(rt::VTable<SmallVectorTestStackTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallVectorTestStackTestVtable {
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
pub struct ImplicitLifetimeNonTrivialConstructor {
    pub val: i32,
}

impl ImplicitLifetimeNonTrivialConstructor {
    #[inline]
    pub unsafe fn new() -> Self { Self { val: -42 } }
}

rt::forward!(ImplicitLifetimeNonTrivialConstructor as New: new() -> Self = Self::new);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestImplicitLifetimeNonTrivialConstructorTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
rt::derives!(SmallVectorTestImplicitLifetimeNonTrivialConstructorTest, base: Test);

#[cfg(feature = "unittests")]
impl SmallVectorTestImplicitLifetimeNonTrivialConstructorTest {
    pub unsafe fn test_body(&self) {
        {
            // Construct with size, expect default-initialization.
            rt::object!(SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8>, on_heap = SmallVector::<ImplicitLifetimeNonTrivialConstructor, 0, i8>::construct_with_size::<{ INLINE_SIZE_0 }>(2, rt::zeroed!(allocator<ImplicitLifetimeNonTrivialConstructor>)));
            expect_eq!(
                Ptr::to(&mut -42),
                on_heap.at_mut(0).val.p(),
                i32,
                i32,
                c"-42",
                c"on_heap.at(0).val",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2415
            );
            expect_eq!(
                Ptr::to(&mut -42),
                on_heap.at_mut(1).val.p(),
                i32,
                i32,
                c"-42",
                c"on_heap.at(1).val",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2416
            );
            // Growing default-initializes the new elements as well.
            on_heap.resize_2(4);
            expect_eq!(
                Ptr::to(&mut -42),
                on_heap.at_mut(2).val.p(),
                i32,
                i32,
                c"-42",
                c"on_heap.at(2).val",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2419
            );
            expect_eq_2!(
                Ptr::to(&mut -42),
                on_heap.at_mut(3).val.p(),
                i32,
                i32,
                c"-42",
                c"on_heap.at(3).val",
                c"../../test/unittests/base/small-vector-unittest.cc",
                2420
            );
        }
        // Construct with size, expect default-initialization.
        rt::object!(SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>, on_stack = <SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>>::construct_with_size::<{ INLINE_SIZE_4 }>(2, rt::zeroed!(allocator<ImplicitLifetimeNonTrivialConstructor>)));
        expect_eq!(
            Ptr::to(&mut -42),
            on_stack.at_mut(0).val.p(),
            i32,
            i32,
            c"-42",
            c"on_stack.at(0).val",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2424
        );
        expect_eq!(
            Ptr::to(&mut -42),
            on_stack.at_mut(1).val.p(),
            i32,
            i32,
            c"-42",
            c"on_stack.at(1).val",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2425
        );
        // Growing default-initializes the new elements as well.
        on_stack.resize_2(4);
        expect_eq!(
            Ptr::to(&mut -42),
            on_stack.at_mut(2).val.p(),
            i32,
            i32,
            c"-42",
            c"on_stack.at(2).val",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2428
        );
        expect_eq_2!(
            Ptr::to(&mut -42),
            on_stack.at_mut(3).val.p(),
            i32,
            i32,
            c"-42",
            c"on_stack.at(3).val",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2429
        );
    }
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_IMPLICIT_LIFETIME_NON_TRIVIAL_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_small_vector_test_implicit_lifetime_non_trivial_constructor_test_test_info() {
    *SMALL_VECTOR_TEST_IMPLICIT_LIFETIME_NON_TRIVIAL_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ImplicitLifetimeNonTrivialConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/small-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2411)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2411), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/small-vector-unittest.cc".p(), 2411), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallVectorTestImplicitLifetimeNonTrivialConstructorTest>(TestFactoryImpl::<SmallVectorTestImplicitLifetimeNonTrivialConstructorTest>::new_small_vector_test_implicit_lifetime_non_trivial_constructor_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl SmallVectorTestImplicitLifetimeNonTrivialConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_VECTOR_TEST_IMPLICIT_LIFETIME_NON_TRIVIAL_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorTestImplicitLifetimeNonTrivialConstructorTestVtable {
    pub destroy: unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest),
    pub delete: unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest),
    pub set_up: unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest),
    pub tear_down: unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest),
    pub test_body: unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest),
    pub setup:
        unsafe fn(*mut SmallVectorTestImplicitLifetimeNonTrivialConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static SMALL_VECTOR_TEST_IMPLICIT_LIFETIME_NON_TRIVIAL_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallVectorTestImplicitLifetimeNonTrivialConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallVectorTestImplicitLifetimeNonTrivialConstructorTestVtable {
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
