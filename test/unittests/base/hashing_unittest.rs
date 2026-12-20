// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use crate::src::base::platform::time::TimeTicks;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test, TestInfo, expect_eq};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, TypeParameterizedTest, generate_names_i8,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrHashingTestBitEqualToDoubleTest, UniquePtrHashingTestBitEqualToFloatTest,
    UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest,
    UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest, UniquePtrHashingTestHashBoolTest,
    UniquePtrHashingTestHashDoubleZeroTest, UniquePtrHashingTestHashFloatZeroTest,
    UniquePtrHashingTestHashUsesArgumentDependentLookupTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::hashing::{hash_range_foo, hash_value_foo};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    assert_pred2_helper_f32, assert_pred2_helper_f64,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16F32, TypesI64F32, TypesI8F32, TypesIsizeI64F32, TypesU16F32, TypesU32I64F32, TypesU64F32, TypesU8F32,
    TypesUsizeI64F32,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::equal_to;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::ostream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::{span, span_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::hashing::{
    BitEqualToF32, BitEqualToF64, BitHashF32, BitHashF64, HashValueWithCreateArrayParameters, HashValueWithF64,
    HashValueWithId, Hasher, hash, hash_combine_i32,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::Shl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EqHelper, ScopedTrace, TestSetupShouldBeSpelledSetUp,
};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashBoolTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestHashBoolTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<bool>);
        let h1 = rt::room!(hash<bool>);
        let h2 = rt::room!(hash<bool>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"h1(true)".as_ptr(),
                c"h2(true)".as_ptr(),
                &h1.call(true),
                &h2.call(true),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"h1(false)".as_ptr(),
                c"h2(false)".as_ptr(),
                &h1.call(false),
                &h2.call(false),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"h(true)".as_ptr(),
                c"h(false)".as_ptr(),
                &h.call(true),
                &h.call(false),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashBool".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                16,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrHashingTestHashBoolTest::release(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashBoolTest>(TestFactoryImpl::<
                    HashingTestHashBoolTest,
                >::new_hashing_test_hash_bool_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl HashingTestHashBoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_BOOL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashBoolTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashBoolTest),
    pub delete: unsafe fn(*mut HashingTestHashBoolTest),
    pub set_up: unsafe fn(*mut HashingTestHashBoolTest),
    pub tear_down: unsafe fn(*mut HashingTestHashBoolTest),
    pub test_body: unsafe fn(*mut HashingTestHashBoolTest),
    pub setup: unsafe fn(*mut HashingTestHashBoolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_BOOL_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashBoolTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashBoolTestVtable {
            destroy: HashingTestHashBoolTest::destroy,
            delete: |p0| unsafe {
                HashingTestHashBoolTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashBoolTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashFloatZeroTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestHashFloatZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f32>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"h(0.0f)".as_ptr(),
                c"h(-0.0f)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_hash_float_zero_test_test_info() {
    *HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashFloatZero".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                23,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrHashingTestHashFloatZeroTest::release(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashFloatZeroTest>(
                    TestFactoryImpl::<HashingTestHashFloatZeroTest>::new_hashing_test_hash_float_zero_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl HashingTestHashFloatZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashFloatZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub delete: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub set_up: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub test_body: unsafe fn(*mut HashingTestHashFloatZeroTest),
    pub setup: unsafe fn(*mut HashingTestHashFloatZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashFloatZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashFloatZeroTestVtable {
            destroy: HashingTestHashFloatZeroTest::destroy,
            delete: |p0| unsafe {
                HashingTestHashFloatZeroTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashFloatZeroTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashDoubleZeroTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestHashDoubleZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f64>);
        expect_eq!(
            &h.call(0.0),
            &h.call(-0.0),
            c"h(0.0)",
            c"h(-0.0)",
            c"../../test/unittests/base/hashing-unittest.cc"
        );
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_hash_double_zero_test_test_info() {
    *HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashDoubleZero".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                28,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            UniquePtrHashingTestHashDoubleZeroTest::release(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashDoubleZeroTest>(
                    TestFactoryImpl::<HashingTestHashDoubleZeroTest>::new_hashing_test_hash_double_zero_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl HashingTestHashDoubleZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashDoubleZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub delete: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub set_up: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub test_body: unsafe fn(*mut HashingTestHashDoubleZeroTest),
    pub setup: unsafe fn(*mut HashingTestHashDoubleZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashDoubleZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestHashDoubleZeroTestVtable {
            destroy: HashingTestHashDoubleZeroTest::destroy,
            delete: |p0| unsafe {
                HashingTestHashDoubleZeroTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashDoubleZeroTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[inline]
pub unsafe fn get_random_seed_from_flag(random_seed: i32) -> isize {
    if random_seed != 0 { random_seed as isize } else { TimeTicks::now().base.to_internal_value() }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest<T> {
    pub base: Test,
    pub rng: RandomNumberGenerator,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> HashingTest<T> {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestVtable<T> {
    pub destroy: unsafe fn(*mut HashingTest<T>),
    pub delete: unsafe fn(*mut HashingTest<T>),
    pub set_up: unsafe fn(*mut HashingTest<T>),
    pub tear_down: unsafe fn(*mut HashingTest<T>),
    pub test_body: unsafe fn(*mut HashingTest<T>),
    pub setup: unsafe fn(*mut HashingTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(this: *mut Self)
    where
        ostream: Shl<gtest_TypeParam_>,
        equal_to<gtest_TypeParam_>: small_map::Call<gtest_TypeParam_, gtest_TypeParam_>,
        gtest_TypeParam_: HashValueWithId,
    {
        let h = rt::room::<hash<gtest_TypeParam_>>();
        let e = rt::room::<equal_to<gtest_TypeParam_>>();
        rt::local!(values, [gtest_TypeParam_; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            74,
                            Message::shl(
                                Message::shl_i8_array(
                                    Message::shl_i8_array(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            75,
                                            Message::shl(
                                                Message::shl_i8_array(
                                                    Message::shl_i8_array(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        if <equal_to<gtest_TypeParam_> as small_map::Call<
                                            gtest_TypeParam_,
                                            gtest_TypeParam_,
                                        >>::call(e, v1, v2)
                                        {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call(v1),
                                                    &h.call(v2),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            77,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_equal_to_implies_same_hash_code_registered() {
    *GTEST_HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestEqualToImpliesSameHashCodeTest<i8>,
            TypesIsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u8>,
            TypesUsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i16>,
            TypesI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u16>,
            TypesU64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i32>,
            TypesI8F32,
            HashingTestEqualToImpliesSameHashCodeTest<u32>,
            TypesU8F32,
            HashingTestEqualToImpliesSameHashCodeTest<isize>,
            TypesI16F32,
            HashingTestEqualToImpliesSameHashCodeTest<usize>,
            TypesU16F32,
            HashingTestEqualToImpliesSameHashCodeTest<i64>,
            HashingTestEqualToImpliesSameHashCodeTest<u64>,
            HashingTestEqualToImpliesSameHashCodeTest<i8>,
            HashingTestEqualToImpliesSameHashCodeTest<u8>,
            HashingTestEqualToImpliesSameHashCodeTest<i16>,
            HashingTestEqualToImpliesSameHashCodeTest<u16>,
            HashingTestEqualToImpliesSameHashCodeTest<i32>,
            HashingTestEqualToImpliesSameHashCodeTest<u32>,
            HashingTestEqualToImpliesSameHashCodeTest<isize>,
            HashingTestEqualToImpliesSameHashCodeTest<usize>,
            HashingTestEqualToImpliesSameHashCodeTest<f32>,
            HashingTestEqualToImpliesSameHashCodeTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 69);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"EqualToImpliesSameHashCode".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_HASH_EQUALS_HASH_VALUE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_hash_equals_hash_value_registered() {
    *GTEST_HASHING_TEST_HASH_EQUALS_HASH_VALUE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashEqualsHashValueTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashEqualsHashValueTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashEqualsHashValueTest<i16>,
            TypesI64F32,
            HashingTestHashEqualsHashValueTest<u16>,
            TypesU64F32,
            HashingTestHashEqualsHashValueTest<i32>,
            TypesI8F32,
            HashingTestHashEqualsHashValueTest<u32>,
            TypesU8F32,
            HashingTestHashEqualsHashValueTest<isize>,
            TypesI16F32,
            HashingTestHashEqualsHashValueTest<usize>,
            TypesU16F32,
            HashingTestHashEqualsHashValueTest<i64>,
            HashingTestHashEqualsHashValueTest<u64>,
            HashingTestHashEqualsHashValueTest<i8>,
            HashingTestHashEqualsHashValueTest<u8>,
            HashingTestHashEqualsHashValueTest<i16>,
            HashingTestHashEqualsHashValueTest<u16>,
            HashingTestHashEqualsHashValueTest<i32>,
            HashingTestHashEqualsHashValueTest<u32>,
            HashingTestHashEqualsHashValueTest<isize>,
            HashingTestHashEqualsHashValueTest<usize>,
            HashingTestHashEqualsHashValueTest<f32>,
            HashingTestHashEqualsHashValueTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 83);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashEqualsHashValue".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut HashingTestHashEqualsHashValueTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_HASH_IS_STATELESS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_hash_is_stateless_registered() {
    *GTEST_HASHING_TEST_HASH_IS_STATELESS_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashIsStatelessTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashIsStatelessTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashIsStatelessTest<i16>,
            TypesI64F32,
            HashingTestHashIsStatelessTest<u16>,
            TypesU64F32,
            HashingTestHashIsStatelessTest<i32>,
            TypesI8F32,
            HashingTestHashIsStatelessTest<u32>,
            TypesU8F32,
            HashingTestHashIsStatelessTest<isize>,
            TypesI16F32,
            HashingTestHashIsStatelessTest<usize>,
            TypesU16F32,
            HashingTestHashIsStatelessTest<i64>,
            HashingTestHashIsStatelessTest<u64>,
            HashingTestHashIsStatelessTest<i8>,
            HashingTestHashIsStatelessTest<u8>,
            HashingTestHashIsStatelessTest<i16>,
            HashingTestHashIsStatelessTest<u16>,
            HashingTestHashIsStatelessTest<i32>,
            HashingTestHashIsStatelessTest<u32>,
            HashingTestHashIsStatelessTest<isize>,
            HashingTestHashIsStatelessTest<usize>,
            HashingTestHashIsStatelessTest<f32>,
            HashingTestHashIsStatelessTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 92);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsStateless".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_hash_is_okish_registered() {
    *GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashIsOkishTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashIsOkishTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashIsOkishTest<i16>,
            TypesI64F32,
            HashingTestHashIsOkishTest<u16>,
            TypesU64F32,
            HashingTestHashIsOkishTest<i32>,
            TypesI8F32,
            HashingTestHashIsOkishTest<u32>,
            TypesU8F32,
            HashingTestHashIsOkishTest<isize>,
            TypesI16F32,
            HashingTestHashIsOkishTest<usize>,
            TypesU16F32,
            HashingTestHashIsOkishTest<i64>,
            HashingTestHashIsOkishTest<u64>,
            HashingTestHashIsOkishTest<i8>,
            HashingTestHashIsOkishTest<u8>,
            HashingTestHashIsOkishTest<i16>,
            HashingTestHashIsOkishTest<u16>,
            HashingTestHashIsOkishTest<i32>,
            HashingTestHashIsOkishTest<u32>,
            HashingTestHashIsOkishTest<isize>,
            HashingTestHashIsOkishTest<usize>,
            HashingTestHashIsOkishTest<f32>,
            HashingTestHashIsOkishTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 101);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsOkish".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub trait HashValue: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashRange: Sized {
    unsafe fn hash_range(first: Self, last: Self) -> usize;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        *mut [gtest_TypeParam_; 128]: HashValue,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &<*mut gtest_TypeParam_ as HashRange>::hash_range(
                    values as *mut gtest_TypeParam_,
                    (values as *mut gtest_TypeParam_).add(rt::len(values)),
                ),
                &<*mut [gtest_TypeParam_; 128] as HashValue>::hash_value(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    pub unsafe fn test_body_2(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        *mut [gtest_TypeParam_; 128]: HashValue,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &<*mut gtest_TypeParam_ as HashRange>::hash_range(
                    values as *mut gtest_TypeParam_,
                    (values as *mut gtest_TypeParam_).add(rt::len(values)),
                ),
                &<*mut [gtest_TypeParam_; 128] as HashValue>::hash_value(values),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_hash_value_array_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashValueArrayUsesHashRangeTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i16>,
            TypesI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u16>,
            TypesU64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i32>,
            TypesI8F32,
            HashingTestHashValueArrayUsesHashRangeTest<u32>,
            TypesU8F32,
            HashingTestHashValueArrayUsesHashRangeTest<isize>,
            TypesI16F32,
            HashingTestHashValueArrayUsesHashRangeTest<usize>,
            TypesU16F32,
            HashingTestHashValueArrayUsesHashRangeTest<i64>,
            HashingTestHashValueArrayUsesHashRangeTest<u64>,
            HashingTestHashValueArrayUsesHashRangeTest<i8>,
            HashingTestHashValueArrayUsesHashRangeTest<u8>,
            HashingTestHashValueArrayUsesHashRangeTest<i16>,
            HashingTestHashValueArrayUsesHashRangeTest<u16>,
            HashingTestHashValueArrayUsesHashRangeTest<i32>,
            HashingTestHashValueArrayUsesHashRangeTest<u32>,
            HashingTestHashValueArrayUsesHashRangeTest<isize>,
            HashingTestHashValueArrayUsesHashRangeTest<usize>,
            HashingTestHashValueArrayUsesHashRangeTest<f32>,
            HashingTestHashValueArrayUsesHashRangeTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 116);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashValueArrayUsesHashRange".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body<T: Copy, U: Copy>(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        span<gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>,
        span<gtest_TypeParam_, *const gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, { usize::MAX }, U>,
        span_2<gtest_TypeParam_, 128>: HashValueWithF64<gtest_TypeParam_, 128, T>,
        span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, 128, U>,
        span_2<gtest_TypeParam_, 0>: HashValueWithF64<gtest_TypeParam_, 0, T>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        let expected = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            (values as *mut gtest_TypeParam_).add(rt::len(values)),
        );
        let dynamic_span = <span<gtest_TypeParam_>>::from_arr(values);
        let const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::from_arr(values);
        let static_span = <span_2<gtest_TypeParam_, 128>>::new(values);
        let const_static_span = span_2::<gtest_TypeParam_, 128, *const gtest_TypeParam_>::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, T>(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, U>(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128, T>(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128, U>(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_> as HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>>::hash_value(
                    dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    { usize::MAX },
                    U,
                >>::hash_value(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128> as HashValueWithF64<gtest_TypeParam_, 128, T>>::hash_value(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    128,
                    U,
                >>::hash_value(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_combined = (*Hasher::add_hash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_>, T>(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_, *const gtest_TypeParam_>, U>(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, T>(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>, U>(
                    const_static_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_empty = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            values as *mut gtest_TypeParam_,
        );
        let empty_dynamic_span = <span<gtest_TypeParam_>>::new();
        let empty_const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::new();
        let empty_static_span = span_2::with_first(values as *mut gtest_TypeParam_, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, T>(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, U>(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 0, T>(empty_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_> as HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>>::hash_value(
                    empty_dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    { usize::MAX },
                    U,
                >>::hash_value(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &<span_2<gtest_TypeParam_, 0> as HashValueWithF64<gtest_TypeParam_, 0, T>>::hash_value(
                    empty_static_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_empty_combined = (*Hasher::add_hash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_>, T>(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_, *const gtest_TypeParam_>, U>(
                    empty_const_dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 0>, T>(empty_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    pub unsafe fn test_body_2<T: Copy, U: Copy>(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        span<gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>,
        span<gtest_TypeParam_, *const gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, { usize::MAX }, U>,
        span_2<gtest_TypeParam_, 128>: HashValueWithF64<gtest_TypeParam_, 128, T>,
        span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>: HashValueWithF64<gtest_TypeParam_, 128, U>,
        span_2<gtest_TypeParam_, 0>: HashValueWithF64<gtest_TypeParam_, 0, T>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values),
        );
        let expected = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            (values as *mut gtest_TypeParam_).add(rt::len(values)),
        );
        let dynamic_span = <span<gtest_TypeParam_>>::from_arr(values);
        let const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::from_arr(values);
        let static_span = <span_2<gtest_TypeParam_, 128>>::new(values);
        let const_static_span = span_2::<gtest_TypeParam_, 128, *const gtest_TypeParam_>::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, T>(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, U>(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128, T>(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 128, U>(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_> as HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>>::hash_value(
                    dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    { usize::MAX },
                    U,
                >>::hash_value(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128> as HashValueWithF64<gtest_TypeParam_, 128, T>>::hash_value(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    128,
                    U,
                >>::hash_value(const_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_combined = (*Hasher::add_hash(&mut Hasher::new(), expected)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_>, T>(dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_, *const gtest_TypeParam_>, U>(const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128>, T>(static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>, U>(
                    const_static_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_empty = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            values as *mut gtest_TypeParam_,
        );
        let empty_dynamic_span = <span<gtest_TypeParam_>>::new();
        let empty_const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::new();
        let empty_static_span = span_2::with_first(values as *mut gtest_TypeParam_, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, T>(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }, U>(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: PhantomData }
                    .call_span::<gtest_TypeParam_, 0, T>(empty_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_> as HashValueWithF64<gtest_TypeParam_, { usize::MAX }, T>>::hash_value(
                    empty_dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithF64<
                    gtest_TypeParam_,
                    { usize::MAX },
                    U,
                >>::hash_value(empty_const_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &<span_2<gtest_TypeParam_, 0> as HashValueWithF64<gtest_TypeParam_, 0, T>>::hash_value(
                    empty_static_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_empty_combined = (*Hasher::add_hash(&mut Hasher::new(), expected_empty)).hash();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_>, T>(empty_dynamic_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span<gtest_TypeParam_, *const gtest_TypeParam_>, U>(
                    empty_const_dynamic_span,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine_with_arg::<span_2<gtest_TypeParam_, 0>, T>(empty_static_span),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_hash_span_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestHashSpanUsesHashRangeTest<i8>,
            TypesIsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<u8>,
            TypesUsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<i16>,
            TypesI64F32,
            HashingTestHashSpanUsesHashRangeTest<u16>,
            TypesU64F32,
            HashingTestHashSpanUsesHashRangeTest<i32>,
            TypesI8F32,
            HashingTestHashSpanUsesHashRangeTest<u32>,
            TypesU8F32,
            HashingTestHashSpanUsesHashRangeTest<isize>,
            TypesI16F32,
            HashingTestHashSpanUsesHashRangeTest<usize>,
            TypesU16F32,
            HashingTestHashSpanUsesHashRangeTest<i64>,
            HashingTestHashSpanUsesHashRangeTest<u64>,
            HashingTestHashSpanUsesHashRangeTest<i8>,
            HashingTestHashSpanUsesHashRangeTest<u8>,
            HashingTestHashSpanUsesHashRangeTest<i16>,
            HashingTestHashSpanUsesHashRangeTest<u16>,
            HashingTestHashSpanUsesHashRangeTest<i32>,
            HashingTestHashSpanUsesHashRangeTest<u32>,
            HashingTestHashSpanUsesHashRangeTest<isize>,
            HashingTestHashSpanUsesHashRangeTest<usize>,
            HashingTestHashSpanUsesHashRangeTest<f32>,
            HashingTestHashSpanUsesHashRangeTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 122);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashSpanUsesHashRange".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_bit_equal_to_registered() {
    *GTEST_HASHING_TEST_BIT_EQUAL_TO_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestBitEqualToTest<i8>,
            TypesIsizeI64F32,
            HashingTestBitEqualToTest<u8>,
            TypesUsizeI64F32,
            HashingTestBitEqualToTest<i16>,
            TypesI64F32,
            HashingTestBitEqualToTest<u16>,
            TypesU64F32,
            HashingTestBitEqualToTest<i32>,
            TypesI8F32,
            HashingTestBitEqualToTest<u32>,
            TypesU8F32,
            HashingTestBitEqualToTest<isize>,
            TypesI16F32,
            HashingTestBitEqualToTest<usize>,
            TypesU16F32,
            HashingTestBitEqualToTest<i64>,
            HashingTestBitEqualToTest<u64>,
            HashingTestBitEqualToTest<i8>,
            HashingTestBitEqualToTest<u8>,
            HashingTestBitEqualToTest<i16>,
            HashingTestBitEqualToTest<u16>,
            HashingTestBitEqualToTest<i32>,
            HashingTestBitEqualToTest<u32>,
            HashingTestBitEqualToTest<isize>,
            HashingTestBitEqualToTest<usize>,
            HashingTestBitEqualToTest<f32>,
            HashingTestBitEqualToTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 171);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualTo".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub trait CallWithLhs<T>: Sized {
    unsafe fn call(this: Self, lhs: T, rhs: T) -> bool;
}

pub trait Call<T>: Sized {
    unsafe fn call(this: Self, v: T) -> usize;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_> {
    pub unsafe fn test_body_2<T: Copy, U: Copy>(this: *mut Self)
    where
        ostream: Shl<gtest_TypeParam_>,
        U: CallWithLhs<gtest_TypeParam_>,
        T: Call<gtest_TypeParam_>,
    {
        let h = rt::room::<T>();
        let e = rt::room::<U>();
        rt::local!(values, [gtest_TypeParam_; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::shl(
                                Message::shl_i8_array(
                                    Message::shl_i8_array(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::shl(
                                                Message::shl_i8_array(
                                                    Message::shl_i8_array(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        if <U as CallWithLhs<gtest_TypeParam_>>::call(e, v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &<T as Call<gtest_TypeParam_>>::call(h, v1),
                                                    &<T as Call<gtest_TypeParam_>>::call(h, v2),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }

    pub unsafe fn test_body<T: Copy, U: Copy>(this: *mut Self)
    where
        ostream: Shl<gtest_TypeParam_>,
        equal_to<gtest_TypeParam_>: small_map::Call<gtest_TypeParam_, gtest_TypeParam_>,
        gtest_TypeParam_: HashValueWithId,
    {
        let h = rt::room::<T>();
        let e = rt::room::<U>();
        rt::local!(values, [gtest_TypeParam_; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        for v1 in rt::values_in(values) {
            let mut v1_done = false;
            while !v1_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            188,
                            Message::shl(
                                Message::shl_i8_array(
                                    Message::shl_i8_array(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"v1\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                v1,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !v1_done {
                        for v2 in rt::values_in(values) {
                            let mut v2_done = false;
                            while !v2_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            189,
                                            Message::shl(
                                                Message::shl_i8_array(
                                                    Message::shl_i8_array(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"v2\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                v2,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !v2_done {
                                        if <equal_to<gtest_TypeParam_> as small_map::Call<
                                            gtest_TypeParam_,
                                            gtest_TypeParam_,
                                        >>::call(
                                            equal_to::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }, v1, v2
                                        ) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }.call(v1),
                                                    &hash::<gtest_TypeParam_> { _empty: 0, _of: PhantomData }.call(v2),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            191,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                        }
                                        v2_done = true;
                                    }
                                }
                            }
                        }
                        v1_done = true;
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_hashing_test_bit_equal_to_implies_same_bit_hash_registered() {
    *GTEST_HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<TypesU32I64F32>::register::<
            HashingTestBitEqualToImpliesSameBitHashTest<i8>,
            TypesIsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u8>,
            TypesUsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i16>,
            TypesI64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u16>,
            TypesU64F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i32>,
            TypesI8F32,
            HashingTestBitEqualToImpliesSameBitHashTest<u32>,
            TypesU8F32,
            HashingTestBitEqualToImpliesSameBitHashTest<isize>,
            TypesI16F32,
            HashingTestBitEqualToImpliesSameBitHashTest<usize>,
            TypesU16F32,
            HashingTestBitEqualToImpliesSameBitHashTest<i64>,
            HashingTestBitEqualToImpliesSameBitHashTest<u64>,
            HashingTestBitEqualToImpliesSameBitHashTest<i8>,
            HashingTestBitEqualToImpliesSameBitHashTest<u8>,
            HashingTestBitEqualToImpliesSameBitHashTest<i16>,
            HashingTestBitEqualToImpliesSameBitHashTest<u16>,
            HashingTestBitEqualToImpliesSameBitHashTest<i32>,
            HashingTestBitEqualToImpliesSameBitHashTest<u32>,
            HashingTestBitEqualToImpliesSameBitHashTest<isize>,
            HashingTestBitEqualToImpliesSameBitHashTest<usize>,
            HashingTestBitEqualToImpliesSameBitHashTest<f32>,
            HashingTestBitEqualToImpliesSameBitHashTest<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 183);
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualToImpliesSameBitHash".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU32I64F32, TypesIsizeI64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub x: i32,
    pub y: f64,
}

#[cfg(feature = "unittests")]
pub unsafe fn hash_value(v: *const Foo) -> usize { hash_combine_i32::<f64>((*v).x, &raw const (*v).y) }

#[cfg(feature = "unittests")]
rt::forward!(*const Foo as HashValueWithCreateArrayParameters: hash_value(v: Self) -> usize = hash_value);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashUsesArgumentDependentLookupTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestHashUsesArgumentDependentLookupTest {
    pub unsafe fn test_body(this: *mut Self) {
        for x in rt::values_in(INT_VALUES.p()) {
            let mut x_done = false;
            while !x_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            214,
                            Message::shl(
                                Message::shl_i8_array(
                                    Message::shl_i8_array(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"x\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                x,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !x_done {
                        for y in rt::values_in(DOUBLE_VALUES.p()) {
                            let mut y_done = false;
                            while !y_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                            215,
                                            Message::shl(
                                                Message::shl_i8_array(
                                                    Message::shl_i8_array(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"y\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                y,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !y_done {
                                        {
                                            let h = rt::room!(hash<Foo>);
                                            let mut foo = Foo { x, y };
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"hash_combine(x, y)".as_ptr(),
                                                    c"h(foo)".as_ptr(),
                                                    &hash_combine_i32::<f64>(x, &raw const y),
                                                    &h.call_2(&raw const foo),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            218,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                            let foo_span = span::with_first_ptr(&raw mut foo, 1);
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash<std::span<const Foo>>{}(foo_span)".as_ptr(),
                                                    &hash_range_foo(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash::<span<Foo, *const Foo>> { _empty: 0, _of: PhantomData }
                                                        .call_foo(foo_span),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            221,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash_value(foo_span)".as_ptr(),
                                                    &hash_range_foo(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash_value_foo(foo_span),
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
                                                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                                                            222,
                                                            AssertionResult::failure_message(&raw const gtest_ar),
                                                        );
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                        }
                                        y_done = true;
                                    }
                                }
                            }
                        }
                        x_done = true;
                    }
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_hash_uses_argument_dependent_lookup_test_test_info() {
    *HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HashUsesArgumentDependentLookup".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 208)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 208), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 208), UniquePtrHashingTestHashUsesArgumentDependentLookupTest::release(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestHashUsesArgumentDependentLookupTest>(TestFactoryImpl::<HashingTestHashUsesArgumentDependentLookupTest>::new_hashing_test_hash_uses_argument_dependent_lookup_test())).0) as *mut TestFactoryBase)
    };
}

pub static INT_VALUES: rt::Const<[i32; 6]> = rt::Const::new([i32::MIN, -1, 0, 1, 42, i32::MAX]);

pub static DOUBLE_VALUES: rt::Const<[f64; 6]> = rt::Const::new([f64::MIN_POSITIVE, -1.0, 0.0, 0.0, 1.0, f64::MAX]);

#[cfg(feature = "unittests")]
impl HashingTestHashUsesArgumentDependentLookupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashUsesArgumentDependentLookupTestVtable {
    pub destroy: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub delete: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub set_up: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub tear_down: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub test_body: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest),
    pub setup: unsafe fn(*mut HashingTestHashUsesArgumentDependentLookupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashUsesArgumentDependentLookupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestHashUsesArgumentDependentLookupTestVtable {
        destroy: HashingTestHashUsesArgumentDependentLookupTest::destroy,
        delete: |p0| unsafe {
            HashingTestHashUsesArgumentDependentLookupTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashUsesArgumentDependentLookupTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToFloatTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestBitEqualToFloatTest {
    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF32);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(pred.call(0.0, -0.0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/hashing-unittest.cc"),
                        229,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(0.0f, -0.0f)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(pred.call(-0.0, 0.0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/hashing-unittest.cc"),
                        230,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(-0.0f, 0.0f)".as_ptr(),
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
        let q_nan: f32 = f32::NAN;
        let s_nan: f32 = f32::from_bits(0x7FA00000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            assert_pred2_helper_f32(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"qNaN".as_ptr(),
                c"qNaN".as_ptr(),
                pred,
                &raw const q_nan,
                &raw const q_nan,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            assert_pred2_helper_f32(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"sNaN".as_ptr(),
                c"sNaN".as_ptr(),
                pred,
                &raw const s_nan,
                &raw const s_nan,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_bit_equal_to_float_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitEqualToFloat".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                227,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrHashingTestBitEqualToFloatTest::release(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitEqualToFloatTest>(
                    TestFactoryImpl::<HashingTestBitEqualToFloatTest>::new_hashing_test_bit_equal_to_float_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl HashingTestBitEqualToFloatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToFloatTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub delete: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToFloatTest),
    pub setup: unsafe fn(*mut HashingTestBitEqualToFloatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToFloatTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HashingTestBitEqualToFloatTestVtable {
            destroy: HashingTestBitEqualToFloatTest::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToFloatTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToFloatTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"h(0.0f)".as_ptr(),
                c"h(-0.0f)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BitHashFloatDifferentForZeroAndMinusZero".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 237)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 237), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 237), UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::release(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub delete: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub set_up: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub test_body: unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest),
    pub setup:
        unsafe fn(*mut HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable {
        destroy: HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::destroy,
        delete: |p0| unsafe {
            HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToDoubleTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestBitEqualToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF64);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(pred.call(0.0, -0.0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/hashing-unittest.cc"),
                        244,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(0.0, -0.0)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(pred.call(-0.0, 0.0)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/hashing-unittest.cc"),
                        245,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"pred(-0.0, 0.0)".as_ptr(),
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
        let q_nan: f64 = f64::NAN;
        let s_nan: f64 = f64::from_bits(0x7FF4000000000000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            assert_pred2_helper_f64(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"qNaN".as_ptr(),
                c"qNaN".as_ptr(),
                pred,
                &raw const q_nan,
                &raw const q_nan,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            assert_pred2_helper_f64(
                &raw mut gtest_ar,
                c"pred".as_ptr(),
                c"sNaN".as_ptr(),
                c"sNaN".as_ptr(),
                pred,
                &raw const s_nan,
                &raw const s_nan,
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_bit_equal_to_double_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitEqualToDouble".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                242,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            UniquePtrHashingTestBitEqualToDoubleTest::release(
                &mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitEqualToDoubleTest>(
                    TestFactoryImpl::<HashingTestBitEqualToDoubleTest>::new_hashing_test_bit_equal_to_double_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl HashingTestBitEqualToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToDoubleTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub delete: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToDoubleTest),
    pub setup: unsafe fn(*mut HashingTestBitEqualToDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToDoubleTestVtable {
        destroy: HashingTestBitEqualToDoubleTest::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

#[cfg(feature = "unittests")]
impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF64);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"h(0.0)".as_ptr(),
                c"h(-0.0)".as_ptr(),
                &h.call(0.0),
                &h.call(-0.0),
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
                        c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BitHashDoubleDifferentForZeroAndMinusZero".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 252)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 252), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 252), UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::release(&mut rt::scoped(make_unique::<_, UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub delete: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub set_up: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub tear_down: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub test_body: unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest),
    pub setup:
        unsafe fn(*mut HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable {
        destroy: HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::destroy,
        delete: |p0| unsafe {
            HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
