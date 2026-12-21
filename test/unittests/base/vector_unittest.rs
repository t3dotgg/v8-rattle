// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vector-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{
    UniquePtrVectorTestArrayConversionTest, UniquePtrVectorTestConstexprFactoriesTest, UniquePtrVectorTestEqualsTest,
    UniquePtrVectorTestFactoriesTest, UniquePtrVectorTestSpanCompatibleMethodsTest,
    UniquePtrVectorTestSpanConversionTest, allocator, make_unique,
};
use crate::lib::span::{span, span_2};
use crate::lib::string::string;
use crate::src::base::vector::{Vector, array_vector, one_byte_vector, static_one_byte_vector, vector_of_with_size};
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_array, elements_are_i32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, PredicateFormatterFromMatcher, elements_are_with_2_matchers, expect_that_6,
    make_predicate_formatter_from_matcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3, expect_eq, expect_eq_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonPtr, FormatForComparisonPtrI8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestFactoriesTest {
    pub base: Test,
}

rt::derives!(VectorTestFactoriesTest, base: Test);

impl VectorTestFactoriesTest {
    pub unsafe fn test_body(&self) {
        let mut vec = one_byte_vector(c"foo".p());
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut vec.size()),
            u32,
            usize,
            c"3u",
            c"vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            16
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::memcmp(vec.begin().cast::<rt::c_void>(), c"foo".p().cast::<rt::c_void>(), 3usize)),
            i32,
            i32,
            c"0",
            c"memcmp(vec.begin(), \"foo\", 3)",
            c"../../test/unittests/base/vector-unittest.cc",
            17
        );
        let char_vec = array_vector::<i8, 4>(Ptr::new(rt::literal(b"foo\0")));
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut char_vec.size()),
            u32,
            usize,
            c"4u",
            c"char_vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            20
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::memcmp(
                char_vec.begin().cast::<rt::c_void>(),
                Ptr::new(b"foo\0\0".as_ptr() as *mut rt::c_void),
                4usize
            )),
            i32,
            i32,
            c"0",
            c"memcmp(char_vec.begin(), \"foo\\0\", 4)",
            c"../../test/unittests/base/vector-unittest.cc",
            21
        );
        vec = one_byte_vector(Ptr::new(b"foo\0\0\0".as_ptr() as *mut i8));
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut vec.size()),
            u32,
            usize,
            c"3u",
            c"vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            24
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::memcmp(vec.begin().cast::<rt::c_void>(), c"foo".p().cast::<rt::c_void>(), 3usize)),
            i32,
            i32,
            c"0",
            c"memcmp(vec.begin(), \"foo\", 3)",
            c"../../test/unittests/base/vector-unittest.cc",
            25
        );
        vec = one_byte_vector(Ptr::new(rt::EMPTY.as_ptr()));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut vec.size()),
            u32,
            usize,
            c"0u",
            c"vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            28
        );
        vec = one_byte_vector(Ptr::new(b"\0\0".as_ptr() as *mut i8));
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut vec.size()),
            u32,
            usize,
            c"0u",
            c"vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            31
        );
        vec = static_one_byte_vector::<6>(Ptr::new(rt::literal(b"foo\0\0\0")));
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut vec.size()),
            u32,
            usize,
            c"5u",
            c"vec.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            34
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::memcmp(
                vec.begin().cast::<rt::c_void>(),
                Ptr::new(b"foo\0\0\0".as_ptr() as *mut rt::c_void),
                5usize
            )),
            i32,
            i32,
            c"0",
            c"memcmp(vec.begin(), \"foo\\0\\0\", 5)",
            c"../../test/unittests/base/vector-unittest.cc",
            35
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Factories".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 14),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVectorTestFactoriesTest>(TestFactoryImpl::<
                    VectorTestFactoriesTest,
                >::new_vector_test_factories_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VectorTestFactoriesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_FACTORIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestFactoriesTestVtable {
    pub destroy: unsafe fn(*mut VectorTestFactoriesTest),
    pub delete: unsafe fn(*mut VectorTestFactoriesTest),
    pub set_up: unsafe fn(*mut VectorTestFactoriesTest),
    pub tear_down: unsafe fn(*mut VectorTestFactoriesTest),
    pub test_body: unsafe fn(*mut VectorTestFactoriesTest),
    pub setup: unsafe fn(*mut VectorTestFactoriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_FACTORIES_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestFactoriesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VectorTestFactoriesTestVtable {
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

/// Test operator== and operator!= on different Vector types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestEqualsTest {
    pub base: Test,
}

rt::derives!(VectorTestEqualsTest, base: Test);

impl VectorTestEqualsTest {
    pub unsafe fn test_body(&self) {
        let foo1 = vector_of_with_size::<i8>(c"foo".p(), 3);
        let foo2 = array_vector::<i8, 5>(Ptr::new(rt::literal(b"ffoo\0"))).add(1);
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut foo2.size()),
            u32,
            usize,
            c"4u",
            c"foo2.size()",
            c"../../test/unittests/base/vector-unittest.cc",
            42
        );
        foo2.truncate(foo2.size().wrapping_sub(1));
        // This is a requirement for the test.
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_3::<FormatForComparisonPtr<Ptr<i8>>>(c"foo1.begin()".p(), c"foo2.begin()".p(), Ptr::to(&mut foo1.begin()), Ptr::to(&mut foo2.begin())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        45,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            foo1.p(),
            foo2.p(),
            Vector<i8>,
            Vector<i8>,
            c"foo1",
            c"foo2",
            c"../../test/unittests/base/vector-unittest.cc",
            46
        );
        // Compare base::Vector<char> against base::Vector<const char>.
        let mut arr1: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr2: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr3: [i8; 3] = [b'a' as i8, b'b' as i8, b'd' as i8];
        let vec1_char = array_vector(arr1.p());
        let vec1_const_char = vec1_char.to_vector();
        let vec2_char = array_vector(arr2.p());
        let vec3_char = array_vector(arr3.p());
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_3::<FormatForComparisonPtrI8<Ptr<i8>>>(c"vec1_char.begin()".p(), c"vec2_char.begin()".p(), Ptr::to(&mut vec1_char.begin()), Ptr::to(&mut vec2_char.begin())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        56,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Note: We directly call operator== and operator!= here (without EXPECT_EQ or
        // EXPECT_NE) to have full control over the arguments.
        expect_true!(
            vec1_char.eq_as(vec1_const_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec1_char == vec1_const_char",
            59
        );
        expect_true!(
            vec1_char.eq_vector(vec2_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec1_char == vec2_char",
            60
        );
        expect_true!(
            vec2_char.eq_as(vec1_const_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec1_const_char == vec2_char",
            61
        );
        expect_true!(
            !vec3_char.eq_as(vec1_const_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec1_const_char != vec3_char",
            62
        );
        expect_true!(
            !vec3_char.eq_vector(vec2_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec3_char != vec2_char",
            63
        );
        expect_true_2!(
            !vec3_char.eq_as(vec1_const_char),
            c"../../test/unittests/base/vector-unittest.cc",
            c"vec3_char != vec1_const_char",
            64
        );
    }
}

pub static VECTOR_TEST_EQUALS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vector_test_equals_test_test_info() {
    *VECTOR_TEST_EQUALS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Equals".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    39,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 39),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                39,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVectorTestEqualsTest>(
                    TestFactoryImpl::<VectorTestEqualsTest>::new_vector_test_equals_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VectorTestEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_EQUALS_TEST_VTABLE));
        // Test operator== and operator!= on different Vector types.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestEqualsTestVtable {
    pub destroy: unsafe fn(*mut VectorTestEqualsTest),
    pub delete: unsafe fn(*mut VectorTestEqualsTest),
    pub set_up: unsafe fn(*mut VectorTestEqualsTest),
    pub tear_down: unsafe fn(*mut VectorTestEqualsTest),
    pub test_body: unsafe fn(*mut VectorTestEqualsTest),
    pub setup: unsafe fn(*mut VectorTestEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_EQUALS_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestEqualsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VectorTestEqualsTestVtable {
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

/// Test that the constexpr factory methods work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestConstexprFactoriesTest {
    pub base: Test,
}

rt::derives!(VectorTestConstexprFactoriesTest, base: Test);

impl VectorTestConstexprFactoriesTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(ElementsAreArrayMatcher<i32>, t = elements_are_array(TEST_BODY_INIT1.p()));
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<i32>>(t)
                );
                t_2.call_2::<Vector<i32>, (), (), 0>(gtest_ar.p(), c"kVec1".p(), TEST_BODY_VEC1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        72,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_that_6!(
            TEST_BODY_VEC2.p(),
            elements_are_with_2_matchers::<_, TupleI32I32>(4, 11),
            Vector<i32>,
            c"kVec2",
            c"../../test/unittests/base/vector-unittest.cc",
            76
        );
    }
}

pub static VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vector_test_constexpr_factories_test_test_info() {
    *VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstexprFactories".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    68,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 68),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                68,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVectorTestConstexprFactoriesTest>(
                    TestFactoryImpl::<VectorTestConstexprFactoriesTest>::new_vector_test_constexpr_factories_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_INIT1: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

pub static TEST_BODY_VEC1: rt::Const<Vector<i32>> = rt::Const::new(Vector::<i32> {
    span: span::<i32> { __data: TEST_BODY_INIT1.p().cast(), __size: rt::len(TEST_BODY_INIT1.p()) },
});

pub static TEST_BODY_VEC2: rt::Const<Vector<i32>> =
    rt::Const::new(Vector::<i32> { span: span::<i32> { __data: TEST_BODY_INIT1.p().cast(), __size: 2 } });

impl VectorTestConstexprFactoriesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_VTABLE));
        // Test that the constexpr factory methods work.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestConstexprFactoriesTestVtable {
    pub destroy: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub delete: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub set_up: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub tear_down: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub test_body: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub setup: unsafe fn(*mut VectorTestConstexprFactoriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_VTABLE: rt::Const<(
    rt::VTable<VectorTestConstexprFactoriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VectorTestConstexprFactoriesTestVtable {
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
pub struct VectorTestSpanConversionTest {
    pub base: Test,
}

rt::derives!(VectorTestSpanConversionTest, base: Test);

impl VectorTestSpanConversionTest {
    pub unsafe fn test_body(&self) {
        let mut arr: [i32; 3] = [1, 2, 3];
        let static_span = span_2::new(arr.p());
        let dynamic_span = span::from_arr(arr.p());
        let vec_from_static = Vector::<i32>::from_span_i32(static_span);
        let vec_from_dynamic = Vector::from_span(dynamic_span);
        let const_vec_from_mutable_span = Vector::from_span_2(dynamic_span);
        expect_eq!(
            vec_from_static.p(),
            vec_from_dynamic.p(),
            Vector<i32>,
            Vector<i32>,
            c"vec_from_static",
            c"vec_from_dynamic",
            c"../../test/unittests/base/vector-unittest.cc",
            87
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32_vector(c"vec_from_dynamic".p(), c"const_vec_from_mutable_span".p(), vec_from_dynamic.p(), const_vec_from_mutable_span.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        88,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let span_from_vec = span::from_value(vec_from_dynamic);
        let const_span_from_vec = span::from_value(vec_from_dynamic);
        let explicit_span_from_vec = span::from_value(vec_from_dynamic);
        let explicit_const_span_from_vec = span::from_value(vec_from_dynamic);
        let s = span::from_value(vec_from_dynamic);
        let const_vec_of_mutable = Vector::from_span(dynamic_span);
        let span_from_const_vec = span::from_value(const_vec_of_mutable);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"span_from_vec.data()".p(), c"arr".p(), Ptr::to(&mut span_from_vec.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        100,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut span_from_vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"span_from_vec.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            101
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"const_span_from_vec.data()".p(), c"arr".p(), Ptr::to(&mut const_span_from_vec.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut const_span_from_vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"const_span_from_vec.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            103
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"explicit_span_from_vec.data()".p(), c"arr".p(), Ptr::to(&mut explicit_span_from_vec.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut explicit_span_from_vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"explicit_span_from_vec.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            105
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"explicit_const_span_from_vec.data()".p(), c"arr".p(), Ptr::to(&mut explicit_const_span_from_vec.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        106,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut explicit_const_span_from_vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"explicit_const_span_from_vec.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            107
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"s.data()".p(), c"arr".p(), Ptr::to(&mut s.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        108,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut s.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"s.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            109
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, [i32; 3], ()>(c"span_from_const_vec.data()".p(), c"arr".p(), Ptr::to(&mut span_from_const_vec.data()), arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        110,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut span_from_const_vec.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"span_from_const_vec.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            111
        );
    }
}

pub static VECTOR_TEST_SPAN_CONVERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vector_test_span_conversion_test_test_info() {
    *VECTOR_TEST_SPAN_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpanConversion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    79,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 79),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                79,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVectorTestSpanConversionTest>(
                    TestFactoryImpl::<VectorTestSpanConversionTest>::new_vector_test_span_conversion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl VectorTestSpanConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_SPAN_CONVERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanConversionTestVtable {
    pub destroy: unsafe fn(*mut VectorTestSpanConversionTest),
    pub delete: unsafe fn(*mut VectorTestSpanConversionTest),
    pub set_up: unsafe fn(*mut VectorTestSpanConversionTest),
    pub tear_down: unsafe fn(*mut VectorTestSpanConversionTest),
    pub test_body: unsafe fn(*mut VectorTestSpanConversionTest),
    pub setup: unsafe fn(*mut VectorTestSpanConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_SPAN_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestSpanConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VectorTestSpanConversionTestVtable {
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
pub struct VectorTestSpanCompatibleMethodsTest {
    pub base: Test,
}

rt::derives!(VectorTestSpanCompatibleMethodsTest, base: Test);

impl VectorTestSpanCompatibleMethodsTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(10, 20)).call_2::<Vector<i32>, Matcher<Ptr<i32>, i32>, i32, 0>(c"kFirst2".p(), TEST_BODY_FIRST2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        125,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut TEST_BODY_VEC.p().first(5)),
            TEST_BODY_VEC.p(),
            Vector<i32>,
            Vector<i32>,
            c"kVec.first(5)",
            c"kVec",
            c"../../test/unittests/base/vector-unittest.cc",
            126
        );
        expect_true!(
            TEST_BODY_VEC.p().first(0).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"kVec.first(0).empty()",
            127
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(40, 50)).call_2::<Vector<i32>, Matcher<Ptr<i32>, i32>, i32, 0>(c"kLast2".p(), TEST_BODY_LAST2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        133,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut TEST_BODY_VEC.p().last(5)),
            TEST_BODY_VEC.p(),
            Vector<i32>,
            Vector<i32>,
            c"kVec.last(5)",
            c"kVec",
            c"../../test/unittests/base/vector-unittest.cc",
            134
        );
        expect_true!(
            TEST_BODY_VEC.p().last(0).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"kVec.last(0).empty()",
            135
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(30, 40, 50)).call_2::<Vector<i32>, Matcher<Ptr<i32>, i32>, i32, 3>(c"kSubFrom2".p(), SUB_FROM2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        141,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut TEST_BODY_VEC.p().subspan(0, DYNAMIC_EXTENT)),
            TEST_BODY_VEC.p(),
            Vector<i32>,
            Vector<i32>,
            c"kVec.subspan(0)",
            c"kVec",
            c"../../test/unittests/base/vector-unittest.cc",
            142
        );
        expect_true!(
            TEST_BODY_VEC.p().subspan(5, DYNAMIC_EXTENT).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"kVec.subspan(5).empty()",
            143
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(20, 30, 40)).call_2::<Vector<i32>, Matcher<Ptr<i32>, i32>, i32, 3>(c"kSubMiddle".p(), SUB_MIDDLE.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        149,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut TEST_BODY_VEC.p().subspan(0, 5)),
            TEST_BODY_VEC.p(),
            Vector<i32>,
            Vector<i32>,
            c"kVec.subspan(0, 5)",
            c"kVec",
            c"../../test/unittests/base/vector-unittest.cc",
            150
        );
        expect_true!(
            TEST_BODY_VEC.p().subspan(2, 0).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"kVec.subspan(2, 0).empty()",
            151
        );
        expect_true!(
            TEST_BODY_VEC.p().subspan(5, 0).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"kVec.subspan(5, 0).empty()",
            152
        );
        expect_true!(
            Vector::<i32>::new().subspan(0, 0).empty(),
            c"../../test/unittests/base/vector-unittest.cc",
            c"base::Vector<int>{}.subspan(0, 0).empty()",
            153
        );
        let mut mutable_arr: [i32; 3] = [1, 2, 3];
        let mutable_vec = array_vector(mutable_arr.p());
        *mutable_vec.front().m() = 100;
        *mutable_vec.back().m() = 300;
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(100, 2, 300)).call(c"mutable_vec".p(), mutable_vec.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        159,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let const_mutable_vec = mutable_vec;
        *const_mutable_vec.front().m() = 10;
        *const_mutable_vec.back().m() = 30;
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(10, 2, 30)).call(c"mutable_vec".p(), mutable_vec.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/vector-unittest.cc".p(),
                    164,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vector_test_span_compatible_methods_test_test_info() {
    *VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpanCompatibleMethods".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 114), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/vector-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVectorTestSpanCompatibleMethodsTest>(TestFactoryImpl::<VectorTestSpanCompatibleMethodsTest>::new_vector_test_span_compatible_methods_test())).0).release().cast())
    };
}

pub static TEST_BODY_ARR: rt::Const<[i32; 5]> = rt::Const::new([10, 20, 30, 40, 50]);

pub static TEST_BODY_VEC: rt::Const<Vector<i32>> = rt::Const::new(Vector::<i32> {
    span: span::<i32> { __data: TEST_BODY_ARR.p().cast(), __size: rt::len(TEST_BODY_ARR.p()) },
});

pub static TEST_BODY_FIRST2: rt::Const<Vector<i32>> =
    rt::Const::new(Vector::<i32> { span: span::<i32> { __data: TEST_BODY_ARR.p().cast(), __size: 2 } });

pub static TEST_BODY_LAST2: rt::Const<Vector<i32>> = rt::Const::new(unsafe {
    Vector::<i32> { span: span::<i32> { __data: TEST_BODY_ARR.p().cast::<i32>().add(3), __size: 2 } }
});

pub static SUB_FROM2: rt::Const<Vector<i32>> = rt::Const::new(unsafe {
    Vector::<i32> { span: span::<i32> { __data: TEST_BODY_ARR.p().cast::<i32>().add(2), __size: 3 } }
});

pub static SUB_MIDDLE: rt::Const<Vector<i32>> = rt::Const::new(unsafe {
    Vector::<i32> { span: span::<i32> { __data: TEST_BODY_ARR.p().cast::<i32>().add(1), __size: 3 } }
});

impl VectorTestSpanCompatibleMethodsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanCompatibleMethodsTestVtable {
    pub destroy: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub delete: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub set_up: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub tear_down: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub test_body: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub setup: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_VTABLE: rt::Const<(
    rt::VTable<VectorTestSpanCompatibleMethodsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VectorTestSpanCompatibleMethodsTestVtable {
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
pub struct VectorTestArrayConversionTest {
    pub base: Test,
}

rt::derives!(VectorTestArrayConversionTest, base: Test);

impl VectorTestArrayConversionTest {
    pub unsafe fn test_body(&self) {
        let mut arr = array::<i32, 3> { __elems: [1, 2, 3] };
        let vec_from_arr = Vector::from_array(arr.p());
        let const_vec_from_arr = Vector::from_array(arr.p());
        let const_vec_from_const_arr = Vector::<i32>::from_i32(CONST_ARR.p());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"vec_from_arr.data()".p(), c"arr.data()".p(), Ptr::to(&mut vec_from_arr.data()), Ptr::to(&mut arr.data_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        175,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut vec_from_arr.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"vec_from_arr.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            176
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"const_vec_from_arr.data()".p(), c"arr.data()".p(), Ptr::to(&mut const_vec_from_arr.data()), Ptr::to(&mut arr.data_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut const_vec_from_arr.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"const_vec_from_arr.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            178
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"const_vec_from_const_arr.data()".p(), c"const_arr.data()".p(), Ptr::to(&mut const_vec_from_const_arr.data()), Ptr::to(&mut CONST_ARR.p().data())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut const_vec_from_const_arr.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"const_vec_from_const_arr.size()",
            c"3u",
            c"../../test/unittests/base/vector-unittest.cc",
            180
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_i32_vector(c"vec_from_arr".p(), c"const_vec_from_arr".p(), vec_from_arr.p(), const_vec_from_arr.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".p(),
                        181,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            const_vec_from_arr.p(),
            const_vec_from_const_arr.p(),
            Vector<i32>,
            Vector<i32>,
            c"const_vec_from_arr",
            c"const_vec_from_const_arr",
            c"../../test/unittests/base/vector-unittest.cc",
            182
        );
    }
}

pub static VECTOR_TEST_ARRAY_CONVERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_vector_test_array_conversion_test_test_info() {
    *VECTOR_TEST_ARRAY_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"VectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ArrayConversion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    167,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                167,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".p(),
                167,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrVectorTestArrayConversionTest>(
                    TestFactoryImpl::<VectorTestArrayConversionTest>::new_vector_test_array_conversion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static CONST_ARR: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [1, 2, 3] });

impl VectorTestArrayConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VECTOR_TEST_ARRAY_CONVERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestArrayConversionTestVtable {
    pub destroy: unsafe fn(*mut VectorTestArrayConversionTest),
    pub delete: unsafe fn(*mut VectorTestArrayConversionTest),
    pub set_up: unsafe fn(*mut VectorTestArrayConversionTest),
    pub tear_down: unsafe fn(*mut VectorTestArrayConversionTest),
    pub test_body: unsafe fn(*mut VectorTestArrayConversionTest),
    pub setup: unsafe fn(*mut VectorTestArrayConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_ARRAY_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestArrayConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VectorTestArrayConversionTestVtable {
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
