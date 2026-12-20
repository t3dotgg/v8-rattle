// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use crate::lib::functional::equal_to;
use crate::lib::memory::{
    UniquePtrHashingTestBitEqualToDoubleTest, UniquePtrHashingTestBitEqualToFloatTest,
    UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest,
    UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest, UniquePtrHashingTestHashBoolTest,
    UniquePtrHashingTestHashDoubleZeroTest, UniquePtrHashingTestHashFloatZeroTest,
    UniquePtrHashingTestHashUsesArgumentDependentLookupTest, allocator, make_unique,
};
use crate::lib::set::{
    SetF32, SetF64, SetI16, SetI32Allocator, SetI64, SetI8, SetIsize, SetU16, SetU32Allocator, SetU64, SetU8,
    SetUsizeAllocator,
};
use crate::lib::span::{span, span_2};
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, __tree_node_2, ne_tree_const_iterator};
use crate::lib::vector::vector;
use crate::src::base::hashing::{
    BitEqualToF32, BitEqualToF64, BitEqualToI16, BitEqualToI32, BitEqualToI64, BitEqualToI8, BitEqualToIsize,
    BitEqualToU16, BitEqualToU32, BitEqualToU64, BitEqualToU8, BitEqualToUsize, BitHashF32, BitHashF64, BitHashI16,
    BitHashI32, BitHashI64, BitHashI8, BitHashIsize, BitHashU16, BitHashU32, BitHashU64, BitHashU8, BitHashUsize,
    HashValueWithP, HashValueWithVF64, Hasher, hash, hash_combine_i32_i32, hash_value_f32, hash_value_f64,
    hash_value_i16, hash_value_i32, hash_value_i64, hash_value_i8, hash_value_isize, hash_value_u16, hash_value_u32,
    hash_value_u64, hash_value_u8, hash_value_usize,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::base::hashing::{hash_range_foo, hash_value_span_foo};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
    expect_le,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    assert_pred2_helper_f32, assert_pred2_helper_f64, assert_pred2_helper_i16, assert_pred2_helper_i32,
    assert_pred2_helper_i64, assert_pred2_helper_i8, assert_pred2_helper_isize, assert_pred2_helper_u16,
    assert_pred2_helper_u32, assert_pred2_helper_u64, assert_pred2_helper_u8, assert_pred2_helper_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl, TypeParameterizedTest, generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16F32, TypesI64F32, TypesI8F32, TypesIsizeI64F32, TypesU16F32, TypesU32I64F32, TypesU64F32, TypesU8F32,
    TypesUsizeI64F32,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashBoolTest {
    pub base: Test,
}

impl HashingTestHashBoolTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<bool>);
        let h1 = rt::room!(hash<bool>);
        let h2 = rt::room!(hash<bool>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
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
            EqHelper::compare::<usize, usize>(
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashBool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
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
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HashingTestHashBoolTest>,
                    UniquePtrHashingTestHashBoolTest,
                >(
                    TestFactoryImpl::<HashingTestHashBoolTest>::new_hashing_test_hash_bool_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashBoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_BOOL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_HASH_BOOL_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashBoolTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashFloatZeroTest {
    pub base: Test,
}

impl HashingTestHashFloatZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f32>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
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

pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_float_zero_test_test_info() {
    *HASHING_TEST_HASH_FLOAT_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashFloatZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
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
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HashingTestHashFloatZeroTest>,
                    UniquePtrHashingTestHashFloatZeroTest,
                >(
                    TestFactoryImpl::<HashingTestHashFloatZeroTest>::new_hashing_test_hash_float_zero_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashFloatZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashFloatZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashDoubleZeroTest {
    pub base: Test,
}

impl HashingTestHashDoubleZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f64>);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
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
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_double_zero_test_test_info() {
    *HASHING_TEST_HASH_DOUBLE_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"HashDoubleZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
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
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HashingTestHashDoubleZeroTest>,
                    UniquePtrHashingTestHashDoubleZeroTest,
                >(
                    TestFactoryImpl::<HashingTestHashDoubleZeroTest>::new_hashing_test_hash_double_zero_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashDoubleZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestHashDoubleZeroTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTest<T> {
    pub base: Test,
    pub rng: RandomNumberGenerator,
    pub _of: std::marker::PhantomData<T>,
}

impl HashingTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_F64_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_F32_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_I32_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_I64_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_ISIZE_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_I16_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_I8_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_U8_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_U32_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_U64_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_USIZE_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_U16_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl<T: Copy> HashingTest<T> {
    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut RandomNumberGenerator { &raw mut (*this).rng }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestVtable<T> {
    pub destroy: unsafe fn(*mut HashingTest<T>),
    pub delete: unsafe fn(*mut HashingTest<T>),
    pub set_up: unsafe fn(*mut HashingTest<T>),
    pub tear_down: unsafe fn(*mut HashingTest<T>),
    pub test_body: unsafe fn(*mut HashingTest<T>),
    pub setup: unsafe fn(*mut HashingTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static HASHING_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<f64> {
        destroy: HashingTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<f32> {
        destroy: HashingTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<i32> {
        destroy: HashingTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<i64> {
        destroy: HashingTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestVtable::<isize> {
            destroy: HashingTest::<isize>::destroy,
            delete: |p0| unsafe {
                HashingTest::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<i16> {
        destroy: HashingTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<i8> {
        destroy: HashingTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<u8> {
        destroy: HashingTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<u32> {
        destroy: HashingTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<u64> {
        destroy: HashingTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestVtable::<usize> {
            destroy: HashingTest::<usize>::destroy,
            delete: |p0| unsafe {
                HashingTest::<usize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestVtable::<u16> {
        destroy: HashingTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestEqualToImpliesSameHashCodeTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f64>);
        let e = rt::room!(equal_to<f64>);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<f64>(),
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
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f32>);
        let e = rt::room!(equal_to<f32>);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<f32>(),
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
                            Message::shl::<f32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<f32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i32>);
        let e = rt::room!(equal_to<i32>);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i32>(),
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
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call_i32(v1), &h.call_i32(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i64>);
        let e = rt::room!(equal_to<i64>);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i64>(),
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
                            Message::shl::<i64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<isize>);
        let e = rt::room!(equal_to<isize>);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<isize>(),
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
                            Message::shl::<isize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<isize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i16>);
        let e = rt::room!(equal_to<i16>);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i16>(),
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
                            Message::shl::<i16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i8>);
        let e = rt::room!(equal_to<i8>);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            rt::len(values),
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
                            Message::shl_i8(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl_i8(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u8>);
        let e = rt::room!(equal_to<u8>);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            rt::len(values),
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
                            Message::shl_3::<u8, CharTraitsI8>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl_3::<u8, CharTraitsI8>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call_u8(v1), &h.call_u8(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u32>);
        let e = rt::room!(equal_to<u32>);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u32>(),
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
                            Message::shl::<u32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u64>);
        let e = rt::room!(equal_to<u64>);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u64>(),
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
                            Message::shl::<u64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<usize>);
        let e = rt::room!(equal_to<usize>);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<usize>(),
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
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<usize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u16>);
        let e = rt::room!(equal_to<u16>);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u16>(),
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
                            Message::shl::<u16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq_2!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<isize> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i16> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i8> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u8> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<usize> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u16> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestHashEqualsHashValueTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            let h = rt::room!(hash<f64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_f64(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashEqualsHashValueTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            let h = rt::room!(hash<f32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_f32(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashEqualsHashValueTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            let h = rt::room!(hash<i32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_i32(v),
                    &hash_value_i32(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashEqualsHashValueTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            let h = rt::room!(hash<i64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i64(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashEqualsHashValueTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            let h = rt::room!(hash<isize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_isize(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashEqualsHashValueTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            let h = rt::room!(hash<i16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i16(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashEqualsHashValueTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            let h = rt::room!(hash<i8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_i8(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashEqualsHashValueTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            let h = rt::room!(hash<u8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call_u8(v),
                    &hash_value_u8(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashEqualsHashValueTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            let h = rt::room!(hash<u32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u32(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashEqualsHashValueTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            let h = rt::room!(hash<u64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u64(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashEqualsHashValueTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            let h = rt::room!(hash<usize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_usize(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashEqualsHashValueTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            let h = rt::room!(hash<u16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h(v)".as_ptr(),
                    c"hash_value(v)".as_ptr(),
                    &h.call(v),
                    &hash_value_u16(v),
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
                            88,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_EQUALS_HASH_VALUE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<f64> {
        destroy: HashingTestHashEqualsHashValueTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<f32> {
        destroy: HashingTestHashEqualsHashValueTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i32> {
        destroy: HashingTestHashEqualsHashValueTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i64> {
        destroy: HashingTestHashEqualsHashValueTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<isize> {
        destroy: HashingTestHashEqualsHashValueTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i16> {
        destroy: HashingTestHashEqualsHashValueTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<i8> {
        destroy: HashingTestHashEqualsHashValueTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u8> {
        destroy: HashingTestHashEqualsHashValueTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u32> {
        destroy: HashingTestHashEqualsHashValueTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u64> {
        destroy: HashingTestHashEqualsHashValueTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<usize> {
        destroy: HashingTestHashEqualsHashValueTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTestVtable::<u16> {
        destroy: HashingTestHashEqualsHashValueTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashEqualsHashValueTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashEqualsHashValueTest::<u16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestHashIsStatelessTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<f64>);
        let h2 = rt::room!(hash<f64>);
        for _ in 0..128i32 {
            let mut v = 0.0f64;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashIsStatelessTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<f32>);
        let h2 = rt::room!(hash<f32>);
        for _ in 0..128i32 {
            let mut v = 0.0f32;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashIsStatelessTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<i32>);
        let h2 = rt::room!(hash<i32>);
        for _ in 0..128i32 {
            let mut v: i32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_i32(v),
                    &h2.call_i32(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashIsStatelessTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<i64>);
        let h2 = rt::room!(hash<i64>);
        for _ in 0..128i32 {
            let mut v: i64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashIsStatelessTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<isize>);
        let h2 = rt::room!(hash<isize>);
        for _ in 0..128i32 {
            let mut v: isize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashIsStatelessTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<i16>);
        let h2 = rt::room!(hash<i16>);
        for _ in 0..128i32 {
            let mut v: i16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashIsStatelessTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<i8>);
        let h2 = rt::room!(hash<i8>);
        for _ in 0..128i32 {
            let mut v: i8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashIsStatelessTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<u8>);
        let h2 = rt::room!(hash<u8>);
        for _ in 0..128i32 {
            let mut v: u8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call_u8(v),
                    &h2.call_u8(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashIsStatelessTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<u32>);
        let h2 = rt::room!(hash<u32>);
        for _ in 0..128i32 {
            let mut v: u32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashIsStatelessTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<u64>);
        let h2 = rt::room!(hash<u64>);
        for _ in 0..128i32 {
            let mut v: u64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashIsStatelessTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<usize>);
        let h2 = rt::room!(hash<usize>);
        for _ in 0..128i32 {
            let mut v: usize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashIsStatelessTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h1 = rt::room!(hash<u16>);
        let h2 = rt::room!(hash<u16>);
        for _ in 0..128i32 {
            let mut v: u16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"h1(v)".as_ptr(),
                    c"h2(v)".as_ptr(),
                    &h1.call(v),
                    &h2.call(v),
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
                            97,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_IS_STATELESS_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<f64> {
        destroy: HashingTestHashIsStatelessTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<f32> {
        destroy: HashingTestHashIsStatelessTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i32> {
        destroy: HashingTestHashIsStatelessTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i64> {
        destroy: HashingTestHashIsStatelessTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<isize> {
        destroy: HashingTestHashIsStatelessTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i16> {
        destroy: HashingTestHashIsStatelessTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<i8> {
        destroy: HashingTestHashIsStatelessTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u8> {
        destroy: HashingTestHashIsStatelessTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u32> {
        destroy: HashingTestHashIsStatelessTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u64> {
        destroy: HashingTestHashIsStatelessTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<usize> {
        destroy: HashingTestHashIsStatelessTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTestVtable::<u16> {
        destroy: HashingTestHashIsStatelessTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsStatelessTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsStatelessTest::<u16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestHashIsOkishTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetF64::construct());
        for _ in 0..128usize {
            let mut v = 0.0f64;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            SetF64::insert_copy_f64(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF64::begin_mut(vs);
        let end = SetF64::end_mut(vs);
        while ne_tree_const_iterator::<f64, __tree_node<f64, f64>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<f64, *mut __tree_node<f64, f64>>::deref::<f64>(&raw const begin);
                let h = rt::room!(hash<f64>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<f64, *mut __tree_node<f64, f64>>::inc(&raw mut begin);
        }
        expect_le!(&(SetF64::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashIsOkishTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetF32::construct());
        for _ in 0..128usize {
            let mut v = 0.0f32;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            SetF32::insert_copy_f32(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF32::begin_mut_2(vs);
        let end = SetF32::end_mut_2(vs);
        while ne_tree_const_iterator::<f32, __tree_node_2<f32>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<f32, *mut __tree_node_2<f32>>::deref::<f32>(&raw const begin);
                let h = rt::room!(hash<f32>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<f32, *mut __tree_node_2<f32>>::inc(&raw mut begin);
        }
        expect_le!(&(SetF32::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashIsOkishTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetI32Allocator::construct());
        for _ in 0..128usize {
            let mut v: i32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            SetI32Allocator::insert_copy_i32(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI32Allocator::begin_mut_2(vs);
        let end = SetI32Allocator::end_mut_2(vs);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const begin);
                let h = rt::room!(hash<i32>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call_i32(*v));
            }
            __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut begin);
        }
        expect_le!(&(SetI32Allocator::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashIsOkishTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetI64::construct());
        for _ in 0..128usize {
            let mut v: i64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            SetI64::insert_copy_i64(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI64::begin_mut(vs);
        let end = SetI64::end_mut(vs);
        while ne_tree_const_iterator::<i64, __tree_node<i64, i64>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<i64, *mut __tree_node<i64, i64>>::deref::<i64>(&raw const begin);
                let h = rt::room!(hash<i64>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<i64, *mut __tree_node<i64, i64>>::inc(&raw mut begin);
        }
        expect_le!(&(SetI64::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashIsOkishTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetIsize::construct());
        for _ in 0..128usize {
            let mut v: isize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            SetIsize::insert_copy_isize(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetIsize::begin_mut(vs);
        let end = SetIsize::end_mut(vs);
        while ne_tree_const_iterator::<isize, __tree_node<isize, isize>>(begin, end) {
            {
                let mut v =
                    __tree_const_iterator::<isize, *mut __tree_node<isize, isize>>::deref::<isize>(&raw const begin);
                let h = rt::room!(hash<isize>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<isize, *mut __tree_node<isize, isize>>::inc(&raw mut begin);
        }
        expect_le!(&(SetIsize::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashIsOkishTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetI16::construct());
        for _ in 0..128usize {
            let mut v: i16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            SetI16::insert_copy_i16(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI16::begin_mut_2(vs);
        let end = SetI16::end_mut_2(vs);
        while ne_tree_const_iterator::<i16, __tree_node_2<i16>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<i16, *mut __tree_node_2<i16>>::deref::<i16>(&raw const begin);
                let h = rt::room!(hash<i16>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<i16, *mut __tree_node_2<i16>>::inc(&raw mut begin);
        }
        expect_le!(&(SetI16::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashIsOkishTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetI8::construct());
        for _ in 0..128usize {
            let mut v: i8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            SetI8::insert_copy_i8(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI8::begin_mut_2(vs);
        let end = SetI8::end_mut_2(vs);
        while ne_tree_const_iterator::<i8, __tree_node_2<i8>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<i8, *mut __tree_node_2<i8>>::deref::<i8>(&raw const begin);
                let h = rt::room!(hash<i8>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<i8, *mut __tree_node_2<i8>>::inc(&raw mut begin);
        }
        expect_le!(&(SetI8::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashIsOkishTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetU8::construct());
        for _ in 0..128usize {
            let mut v: u8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            SetU8::insert_copy_u8(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU8::begin_mut_2(vs);
        let end = SetU8::end_mut_2(vs);
        while ne_tree_const_iterator::<u8, __tree_node_2<u8>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<u8, *mut __tree_node_2<u8>>::deref::<u8>(&raw const begin);
                let h = rt::room!(hash<u8>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call_u8(*v));
            }
            __tree_const_iterator::<u8, *mut __tree_node_2<u8>>::inc(&raw mut begin);
        }
        expect_le!(&(SetU8::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashIsOkishTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetU32Allocator::construct());
        for _ in 0..128usize {
            let mut v: u32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            SetU32Allocator::insert_copy_u32(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU32Allocator::begin_mut_2(vs);
        let end = SetU32Allocator::end_mut_2(vs);
        while ne_tree_const_iterator::<u32, __tree_node_2<u32>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<u32, *mut __tree_node_2<u32>>::deref::<u32>(&raw const begin);
                let h = rt::room!(hash<u32>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<u32, *mut __tree_node_2<u32>>::inc(&raw mut begin);
        }
        expect_le!(&(SetU32Allocator::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashIsOkishTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetU64::construct());
        for _ in 0..128usize {
            let mut v: u64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            SetU64::insert_copy_u64(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU64::begin_mut(vs);
        let end = SetU64::end_mut(vs);
        while ne_tree_const_iterator::<u64, __tree_node<u64, u64>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<u64, *mut __tree_node<u64, u64>>::deref::<u64>(&raw const begin);
                let h = rt::room!(hash<u64>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<u64, *mut __tree_node<u64, u64>>::inc(&raw mut begin);
        }
        expect_le!(&(SetU64::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashIsOkishTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetUsizeAllocator::construct());
        for _ in 0..128usize {
            let mut v: usize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            SetUsizeAllocator::insert_copy_usize(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetUsizeAllocator::begin_mut(vs);
        let end = SetUsizeAllocator::end_mut(vs);
        while ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(begin, end) {
            {
                let mut v =
                    __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const begin);
                let h = rt::room!(hash<usize>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::inc(&raw mut begin);
        }
        expect_le!(&(SetUsizeAllocator::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashIsOkishTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(vs = SetU16::construct());
        for _ in 0..128usize {
            let mut v: u16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            SetU16::insert_copy_u16(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU16::begin_mut_2(vs);
        let end = SetU16::end_mut_2(vs);
        while ne_tree_const_iterator::<u16, __tree_node_2<u16>>(begin, end) {
            {
                let mut v = __tree_const_iterator::<u16, *mut __tree_node_2<u16>>::deref::<u16>(&raw const begin);
                let h = rt::room!(hash<u16>);
                SetUsizeAllocator::insert_usize(hs, &mut h.call(*v));
            }
            __tree_const_iterator::<u16, *mut __tree_node_2<u16>>::inc(&raw mut begin);
        }
        expect_le!(&(SetU16::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<f64> {
            destroy: HashingTestHashIsOkishTest::<f64>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<f64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<f32> {
            destroy: HashingTestHashIsOkishTest::<f32>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<f32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i32> {
            destroy: HashingTestHashIsOkishTest::<i32>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i64> {
            destroy: HashingTestHashIsOkishTest::<i64>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsOkishTestVtable::<isize> {
        destroy: HashingTestHashIsOkishTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsOkishTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsOkishTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i16> {
            destroy: HashingTestHashIsOkishTest::<i16>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<i8> {
            destroy: HashingTestHashIsOkishTest::<i8>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u8> {
            destroy: HashingTestHashIsOkishTest::<u8>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u32> {
            destroy: HashingTestHashIsOkishTest::<u32>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u64> {
            destroy: HashingTestHashIsOkishTest::<u64>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsOkishTestVtable::<usize> {
        destroy: HashingTestHashIsOkishTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashIsOkishTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashIsOkishTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTestVtable::<u16> {
            destroy: HashingTestHashIsOkishTest::<u16>::destroy,
            delete: |p0| unsafe {
                HashingTestHashIsOkishTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestHashIsOkishTest::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub trait HashValue: Sized {
    unsafe fn hash_value(v: Self) -> usize;
}

pub trait HashRange: Sized {
    unsafe fn hash_range(first: Self, last: Self) -> usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestHashValueArrayUsesHashRangeTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl<gtest_TypeParam_: Copy> HashingTestHashValueArrayUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        *mut [gtest_TypeParam_; 128]: HashValue,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<gtest_TypeParam_>::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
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
            HashingTest::<gtest_TypeParam_>::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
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

impl HashingTestHashValueArrayUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<f64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<f64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<f32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<f32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<isize> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<isize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i16> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<i8> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i8>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u8> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u8>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<usize> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<usize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTestVtable::<u16> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestHashSpanUsesHashRangeTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl<gtest_TypeParam_: Copy> HashingTestHashSpanUsesHashRangeTest<gtest_TypeParam_> {
    pub unsafe fn test_body(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        span<gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>,
        span<gtest_TypeParam_, *const gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>,
        span_2<gtest_TypeParam_, 128>: HashValueWithVF64<gtest_TypeParam_, 128>,
        span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, 128>,
        span_2<gtest_TypeParam_, 0>: HashValueWithVF64<gtest_TypeParam_, 0>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<gtest_TypeParam_>::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<gtest_TypeParam_>(),
        );
        let expected = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            (values as *mut gtest_TypeParam_).add(rt::len(values)),
        );
        let dynamic_span = <span<gtest_TypeParam_>>::from_arr::<128>(values);
        let const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::from_arr::<128>(values);
        let static_span = <span_2<gtest_TypeParam_, 128>>::new(values);
        let const_static_span = span_2::<gtest_TypeParam_, 128, *const gtest_TypeParam_>::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                }
                .call_span::<gtest_TypeParam_, 128>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>>::hash_value(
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithVF64<
                    gtest_TypeParam_,
                    { usize::MAX },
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128> as HashValueWithVF64<gtest_TypeParam_, 128>>::hash_value(static_span),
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
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"expected".as_ptr(), c"hash_value(const_static_span)".as_ptr(), &raw const expected, &<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, 128>>::hash_value(const_static_span));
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<gtest_TypeParam_>, span<gtest_TypeParam_>>(dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                >(const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span_2<gtest_TypeParam_, 128>, span_2<gtest_TypeParam_, 128>>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<
                    span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>,
                    span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>,
                >(const_static_span),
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
        let empty_static_span = <span_2<gtest_TypeParam_, 0>>::with_first(values as *mut gtest_TypeParam_, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, 0>(empty_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>>::hash_value(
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithVF64<
                    gtest_TypeParam_,
                    { usize::MAX },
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &<span_2<gtest_TypeParam_, 0> as HashValueWithVF64<gtest_TypeParam_, 0>>::hash_value(empty_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<span<gtest_TypeParam_>, span<gtest_TypeParam_>>(empty_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                >(empty_const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<span_2<gtest_TypeParam_, 0>, span_2<gtest_TypeParam_, 0>>(empty_static_span),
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

    pub unsafe fn test_body_2(this: *mut Self)
    where
        *mut gtest_TypeParam_: HashRange,
        span<gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>,
        span<gtest_TypeParam_, *const gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>,
        span_2<gtest_TypeParam_, 128>: HashValueWithVF64<gtest_TypeParam_, 128>,
        span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>: HashValueWithVF64<gtest_TypeParam_, 128>,
        span_2<gtest_TypeParam_, 0>: HashValueWithVF64<gtest_TypeParam_, 0>,
    {
        rt::local!(values, [gtest_TypeParam_; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<gtest_TypeParam_>::rng(this as *mut HashingTest<gtest_TypeParam_>),
            values as *mut rt::c_void,
            rt::len(values),
        );
        let expected = <*mut gtest_TypeParam_ as HashRange>::hash_range(
            values as *mut gtest_TypeParam_,
            (values as *mut gtest_TypeParam_).add(rt::len(values)),
        );
        let dynamic_span = <span<gtest_TypeParam_>>::from_arr::<128>(values);
        let const_dynamic_span = span::<gtest_TypeParam_, *const gtest_TypeParam_>::from_arr::<128>(values);
        let static_span = <span_2<gtest_TypeParam_, 128>>::new(values);
        let const_static_span = span_2::<gtest_TypeParam_, 128, *const gtest_TypeParam_>::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<TypeParam, 128>>{}(static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"(hash<std::span<const TypeParam, 128>>{}(const_static_span))".as_ptr(),
                &raw const expected,
                &hash::<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                }
                .call_span::<gtest_TypeParam_, 128>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>>::hash_value(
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_dynamic_span)".as_ptr(),
                &raw const expected,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithVF64<
                    gtest_TypeParam_,
                    { usize::MAX },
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(static_span)".as_ptr(),
                &raw const expected,
                &<span_2<gtest_TypeParam_, 128> as HashValueWithVF64<gtest_TypeParam_, 128>>::hash_value(static_span),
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
            EqHelper::compare::<usize, usize>(&raw mut gtest_ar, c"expected".as_ptr(), c"hash_value(const_static_span)".as_ptr(), &raw const expected, &<span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, 128>>::hash_value(const_static_span));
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<gtest_TypeParam_>, span<gtest_TypeParam_>>(dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                >(const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span_2<gtest_TypeParam_, 128>, span_2<gtest_TypeParam_, 128>>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(const_static_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<
                    span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>,
                    span_2<gtest_TypeParam_, 128, *const gtest_TypeParam_>,
                >(const_static_span),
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
        let empty_static_span = <span_2<gtest_TypeParam_, 0>>::with_first(values as *mut gtest_TypeParam_, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<const TypeParam>>{}(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<gtest_TypeParam_, *const gtest_TypeParam_>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, { usize::MAX }>(empty_const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"(hash<std::span<TypeParam, 0>>{}(empty_static_span))".as_ptr(),
                &raw const expected_empty,
                &hash::<span_2<gtest_TypeParam_, 0>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<gtest_TypeParam_, 0>(empty_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_> as HashValueWithVF64<gtest_TypeParam_, { usize::MAX }>>::hash_value(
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &<span<gtest_TypeParam_, *const gtest_TypeParam_> as HashValueWithVF64<
                    gtest_TypeParam_,
                    { usize::MAX },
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash_value(empty_static_span)".as_ptr(),
                &raw const expected_empty,
                &<span_2<gtest_TypeParam_, 0> as HashValueWithVF64<gtest_TypeParam_, 0>>::hash_value(empty_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<span<gtest_TypeParam_>, span<gtest_TypeParam_>>(empty_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_const_dynamic_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                    span<gtest_TypeParam_, *const gtest_TypeParam_>,
                >(empty_const_dynamic_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty_combined".as_ptr(),
                c"Hasher::Combine(empty_static_span)".as_ptr(),
                &raw const expected_empty_combined,
                &Hasher::combine::<span_2<gtest_TypeParam_, 0>, span_2<gtest_TypeParam_, 0>>(empty_static_span),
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

impl HashingTestHashSpanUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<f64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<f64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<f32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<f32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<isize> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<isize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i16> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<i8> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i8>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u8> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u8>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<usize> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<usize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTestVtable::<u16> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestBitEqualToTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF64);
        for _ in 0..128usize {
            let mut v1 = 0.0f64;
            let mut v2 = 0.0f64;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_f64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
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
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<f64>())
                        == 0),
                    &pred.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestBitEqualToTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF32);
        for _ in 0..128usize {
            let mut v1 = 0.0f32;
            let mut v2 = 0.0f32;
            RandomNumberGenerator::next_bytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_f32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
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
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<f32>())
                        == 0),
                    &pred.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestBitEqualToTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToI32);
        for _ in 0..128usize {
            let mut v1: i32 = 0;
            let mut v2: i32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i32>())
                        == 0),
                    &equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestBitEqualToTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToI64);
        for _ in 0..128usize {
            let mut v1: i64 = 0;
            let mut v2: i64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i64>())
                        == 0),
                    &equal_to::<i64> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestBitEqualToTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToIsize);
        for _ in 0..128usize {
            let mut v1: isize = 0;
            let mut v2: isize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<isize>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_isize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_isize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<isize>(),
                    ) == 0),
                    &equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestBitEqualToTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToI16);
        for _ in 0..128usize {
            let mut v1: i16 = 0;
            let mut v2: i16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i16>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i16>())
                        == 0),
                    &equal_to::<i16> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestBitEqualToTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToI8);
        for _ in 0..128usize {
            let mut v1: i8 = 0;
            let mut v2: i8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i8>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_i8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i8>())
                        == 0),
                    &equal_to::<i8> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestBitEqualToTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToU8);
        for _ in 0..128usize {
            let mut v1: u8 = 0;
            let mut v2: u8 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u8>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u8(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u8>())
                        == 0),
                    &equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestBitEqualToTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToU32);
        for _ in 0..128usize {
            let mut v1: u32 = 0;
            let mut v2: u32 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u32(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u32>())
                        == 0),
                    &equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestBitEqualToTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToU64);
        for _ in 0..128usize {
            let mut v1: u64 = 0;
            let mut v2: u64 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u64(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u64>())
                        == 0),
                    &equal_to::<u64> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestBitEqualToTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToUsize);
        for _ in 0..128usize {
            let mut v1: usize = 0;
            let mut v2: usize = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<usize>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_usize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_usize(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<usize>(),
                    ) == 0),
                    &equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestBitEqualToTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToU16);
        for _ in 0..128usize {
            let mut v1: u16 = 0;
            let mut v2: u16 = 0;
            RandomNumberGenerator::next_bytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u16>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v1".as_ptr(),
                    c"v1".as_ptr(),
                    pred,
                    &raw const v1,
                    &raw const v1,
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
                            177,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                assert_pred2_helper_u16(
                    &raw mut gtest_ar,
                    c"pred".as_ptr(),
                    c"v2".as_ptr(),
                    c"v2".as_ptr(),
                    pred,
                    &raw const v2,
                    &raw const v2,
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
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u16>())
                        == 0),
                    &equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call(v1, v2),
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
                            179,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<f64> {
            destroy: HashingTestBitEqualToTest::<f64>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<f64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<f32> {
            destroy: HashingTestBitEqualToTest::<f32>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<f32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i32> {
            destroy: HashingTestBitEqualToTest::<i32>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<i32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i64> {
            destroy: HashingTestBitEqualToTest::<i64>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<i64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<i64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToTestVtable::<isize> {
        destroy: HashingTestBitEqualToTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i16> {
            destroy: HashingTestBitEqualToTest::<i16>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<i16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<i16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<i8> {
            destroy: HashingTestBitEqualToTest::<i8>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<i8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<i8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u8> {
            destroy: HashingTestBitEqualToTest::<u8>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<u8>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u32> {
            destroy: HashingTestBitEqualToTest::<u32>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<u32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<u32>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u64> {
            destroy: HashingTestBitEqualToTest::<u64>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<u64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<u64>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToTestVtable::<usize> {
        destroy: HashingTestBitEqualToTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTestVtable::<u16> {
            destroy: HashingTestBitEqualToTest::<u16>::destroy,
            delete: |p0| unsafe {
                HashingTestBitEqualToTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HashingTestBitEqualToTest::<u16>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTest<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestBitEqualToImpliesSameBitHashTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF64);
        let e = rt::room!(BitEqualToF64);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<f64>(),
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
                            Message::shl::<f64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF32);
        let e = rt::room!(BitEqualToF32);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<f32>(),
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
                            Message::shl::<f32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<f32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if e.call(v1, v2) {
                                            expect_eq!(t, &h.call(v1), &h.call(v2));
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI32);
        let e = rt::room!(BitEqualToI32);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i32>(),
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
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(v1),
                                                &hash::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_i32(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI64);
        let e = rt::room!(BitEqualToI64);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i64>(),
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
                            Message::shl::<i64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<i64> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<i64> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<i64> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashIsize);
        let e = rt::room!(BitEqualToIsize);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<isize>(),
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
                            Message::shl::<isize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<isize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2)
                                        {
                                            expect_eq!(
                                                t,
                                                &hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<isize> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI16);
        let e = rt::room!(BitEqualToI16);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<i16>(),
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
                            Message::shl::<i16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<i16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<i16> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<i16> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<i16> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI8);
        let e = rt::room!(BitEqualToI8);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            rt::len(values),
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
                            Message::shl_i8(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl_i8(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<i8> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<i8> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<i8> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU8);
        let e = rt::room!(BitEqualToU8);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            rt::len(values),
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
                            Message::shl_3::<u8, CharTraitsI8>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl_3::<u8, CharTraitsI8>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_u8(v1),
                                                &hash::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_u8(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU32);
        let e = rt::room!(BitEqualToU32);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u32>(),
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
                            Message::shl::<u32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU64);
        let e = rt::room!(BitEqualToU64);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u64>(),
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
                            Message::shl::<u64>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<u64> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<u64> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<u64> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashUsize);
        let e = rt::room!(BitEqualToUsize);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<usize>(),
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
                            Message::shl::<usize>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<usize>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2)
                                        {
                                            expect_eq!(
                                                t,
                                                &hash::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<usize> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU16);
        let e = rt::room!(BitEqualToU16);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            rt::len(values) * size_of::<u16>(),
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
                            Message::shl::<u16>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<3>(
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
                                            Message::shl::<u16>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<3>(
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
                                        if (equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }).call(v1, v2) {
                                            expect_eq!(
                                                t,
                                                &hash::<u16> { _empty: 0, _of: std::marker::PhantomData }.call(v1),
                                                &hash::<u16> { _empty: 0, _of: std::marker::PhantomData }.call(v2)
                                            );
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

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
                *t.p() = string::with_s(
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
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub x: i32,
    pub y: f64,
}

pub unsafe fn hash_value(v: *const Foo) -> usize { hash_combine_i32_i32::<f64>((*v).x, &raw const (*v).y) }

rt::forward!(*const Foo as HashValueWithP: hash_value(v: Self) -> usize = hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashUsesArgumentDependentLookupTest {
    pub base: Test,
}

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
                            Message::shl::<i32>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<2>(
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
                                            Message::shl::<f64>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<2>(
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
                                                EqHelper::compare::<usize, usize>(
                                                    &raw mut gtest_ar,
                                                    c"hash_combine(x, y)".as_ptr(),
                                                    c"h(foo)".as_ptr(),
                                                    &hash_combine_i32_i32::<f64>(x, &raw const y),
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
                                            let foo_span = span::<Foo, *const Foo>::with_first_ptr(&raw mut foo, 1);
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<usize, usize>(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash<std::span<const Foo>>{}(foo_span)".as_ptr(),
                                                    &hash_range_foo(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash::<span<Foo, *const Foo>> {
                                                        _empty: 0,
                                                        _of: std::marker::PhantomData,
                                                    }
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
                                                EqHelper::compare::<usize, usize>(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash_value(foo_span)".as_ptr(),
                                                    &hash_range_foo(&raw mut foo, (&raw mut foo).add(1)),
                                                    &hash_value_span_foo(foo_span),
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

pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_hash_uses_argument_dependent_lookup_test_test_info() {
    *HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HashUsesArgumentDependentLookup".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 208)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 208), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 208), UniquePtrHashingTestHashUsesArgumentDependentLookupTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HashingTestHashUsesArgumentDependentLookupTest>, UniquePtrHashingTestHashUsesArgumentDependentLookupTest>(TestFactoryImpl::<HashingTestHashUsesArgumentDependentLookupTest>::new_hashing_test_hash_uses_argument_dependent_lookup_test())).0) as *mut TestFactoryBase)
    };
}

pub static INT_VALUES: rt::Const<[i32; 6]> = rt::Const::new([i32::MIN, -1, 0, 1, 42, i32::MAX]);

pub static DOUBLE_VALUES: rt::Const<[f64; 6]> = rt::Const::new([f64::MIN_POSITIVE, -1.0, 0.0, 0.0, 1.0, f64::MAX]);

impl HashingTestHashUsesArgumentDependentLookupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashUsesArgumentDependentLookupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToFloatTest {
    pub base: Test,
}

impl HashingTestBitEqualToFloatTest {
    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF32);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pred.call(0.0, -0.0)),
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
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(pred.call(-0.0, 0.0)),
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
                        string::to_string_view({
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

pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_equal_to_float_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitEqualToFloat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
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
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HashingTestBitEqualToFloatTest>,
                    UniquePtrHashingTestBitEqualToFloatTest,
                >(
                    TestFactoryImpl::<HashingTestBitEqualToFloatTest>::new_hashing_test_bit_equal_to_float_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitEqualToFloatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToFloatTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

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

pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BitHashFloatDifferentForZeroAndMinusZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 237)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 237), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 237), UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>, UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToDoubleTest {
    pub base: Test,
}

impl HashingTestBitEqualToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let pred = rt::room!(BitEqualToF64);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(pred.call(0.0, -0.0)),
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
                        string::to_string_view({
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
                    assertion_result: AssertionResult::from_bool(pred.call(-0.0, 0.0)),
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
                        string::to_string_view({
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

pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_equal_to_double_test_test_info() {
    *HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"BitEqualToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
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
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HashingTestBitEqualToDoubleTest>,
                    UniquePtrHashingTestBitEqualToDoubleTest,
                >(
                    TestFactoryImpl::<HashingTestBitEqualToDoubleTest>::new_hashing_test_bit_equal_to_double_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitEqualToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    pub base: Test,
}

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

pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test_test_info() {
    *HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BitHashDoubleDifferentForZeroAndMinusZero".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 252)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 252), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/hashing-unittest.cc".as_ptr(), 252), UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>, UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>(TestFactoryImpl::<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test())).0) as *mut TestFactoryBase)
    };
}

impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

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

pub static HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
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
