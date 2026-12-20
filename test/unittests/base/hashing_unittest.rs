// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use crate::lib::functional::equal_to;
use crate::lib::memory::{
    AllocatorUsizeTreeNode, UniquePtrHashingTestBitEqualToDoubleTest, UniquePtrHashingTestBitEqualToFloatTest,
    UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest,
    UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest, UniquePtrHashingTestHashBoolTest,
    UniquePtrHashingTestHashDoubleZeroTest, UniquePtrHashingTestHashFloatZeroTest,
    UniquePtrHashingTestHashUsesArgumentDependentLookupTest, allocator, make_unique,
};
use crate::lib::set::{
    SetF32, SetF64, SetI16, SetI32Allocator, SetI64, SetI8, SetIsize, SetU16, SetU32Allocator, SetU64, SetU8,
    SetUsizeAllocator,
};
use crate::lib::span::{
    SpanF32Const, SpanF64Const, SpanI16, SpanI32_128, SpanI64, SpanI8, SpanIsize, SpanU16, SpanU32, SpanU64, SpanU8,
    SpanUsize, span, span_2,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorF32, TreeConstIteratorF64, TreeConstIteratorI16, TreeConstIteratorI32, TreeConstIteratorI64,
    TreeConstIteratorI8, TreeConstIteratorIsize, TreeConstIteratorU16, TreeConstIteratorU32, TreeConstIteratorU64,
    TreeConstIteratorU8, TreeConstIteratorUsize, __tree_node, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::hashing::{
    BitEqualToF32, BitEqualToF64, BitEqualToI16, BitEqualToI32, BitEqualToI64, BitEqualToI8, BitEqualToIsize,
    BitEqualToU16, BitEqualToU32, BitEqualToU64, BitEqualToU8, BitEqualToUsize, BitHashF32, BitHashF64, BitHashI16,
    BitHashI32, BitHashI64, BitHashI8, BitHashIsize, BitHashU16, BitHashU32, BitHashU64, BitHashU8, BitHashUsize,
    HashF32Const, HashF32_0, HashF32_128, HashF64Const, HashF64_0, HashF64_128, HashFoo, HashI16Const, HashI16_0,
    HashI16_128, HashI32Const, HashI32_0, HashI32_128, HashI64Const, HashI64_0, HashI64_128, HashI8Const, HashI8_0,
    HashI8_128, HashIsize0, HashIsize128, HashIsizeConst, HashU16Const, HashU16_0, HashU16_128, HashU32Const,
    HashU32_0, HashU32_128, HashU64Const, HashU64_0, HashU64_128, HashU8Const, HashU8_0, HashU8_128, HashUsize0,
    HashUsize128, HashUsizeConst, Hasher, hash, hash_combine_i32_4, hash_range, hash_value_array, hash_value_f32,
    hash_value_f64, hash_value_i16, hash_value_i32, hash_value_i64, hash_value_i8, hash_value_isize, hash_value_span,
    hash_value_span_18446744073709551615, hash_value_span_const_128, hash_value_span_const_18446744073709551615,
    hash_value_u16, hash_value_u32, hash_value_u64, hash_value_u8, hash_value_usize,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::common_operator::HashValue;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::src::base::hashing;
use crate::test_::unittests::copies::src::base::hashing::{
    hash_range_foo, hash_range_i32, hash_range_u8, hash_value_span_foo, hash_value_span_i32,
    hash_value_span_i32_const_128, hash_value_span_i32_const_18446744073709551615, hash_value_span_u8,
    hash_value_span_u8_const_128, hash_value_span_u8_const_18446744073709551615,
};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, TypeParameterizedTest, generate_names_i8,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::{
    TypesI16I64F32, TypesI32I64F32, TypesI64F32, TypesIsizeI64F32, TypesU16I64F32, TypesU32I64F32, TypesU64F32,
    TypesU8I64F32, TypesUsizeI64F32,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestHashBoolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashBool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrHashingTestHashBoolTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<HashingTestHashBoolTest>>(TestFactoryImplVtable::<
                        HashingTestHashBoolTest,
                    >::new_hashing_test_hash_bool_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashBoolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_HASH_BOOL_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestHashFloatZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashFloatZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrHashingTestHashFloatZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestHashFloatZeroTest>>(
                    TestFactoryImplVtable::<HashingTestHashFloatZeroTest>::new_hashing_test_hash_float_zero_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashFloatZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_HASH_FLOAT_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestHashDoubleZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashDoubleZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                28,
            ),
            UniquePtrHashingTestHashDoubleZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestHashDoubleZeroTest>>(
                    TestFactoryImplVtable::<HashingTestHashDoubleZeroTest>::new_hashing_test_hash_double_zero_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestHashDoubleZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_HASH_DOUBLE_ZERO_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.vptr = &raw const HASHING_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

impl HashingTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag((*V8_FLAGS.p()).random_seed.to_i32()),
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
pub struct HashingTest_2<T> {
    pub destroy: unsafe fn(*mut HashingTest<T>),
    pub delete: unsafe fn(*mut HashingTest<T>),
    pub set_up: unsafe fn(*mut HashingTest<T>),
    pub tear_down: unsafe fn(*mut HashingTest<T>),
    pub test_body: unsafe fn(*mut HashingTest<T>),
    pub setup: unsafe fn(*mut HashingTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static HASHING_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTest_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<f64> {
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

pub static HASHING_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTest_2<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<f32> {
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

pub static HASHING_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTest_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<i32> {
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

pub static HASHING_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTest_2<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<i64> {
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

pub static HASHING_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTest_2<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<isize> {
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

pub static HASHING_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTest_2<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<i16> {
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

pub static HASHING_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTest_2<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<i8> {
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

pub static HASHING_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTest_2<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<u8> {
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

pub static HASHING_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTest_2<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<u32> {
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

pub static HASHING_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTest_2<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<u64> {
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

pub static HASHING_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTest_2<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<usize> {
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

pub static HASHING_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTest_2<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTest_2::<u16> {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f64>);
        let e = rt::room!(equal_to<f64>);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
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
                                        if e.call_f64(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<f32>);
        let e = rt::room!(equal_to<f32>);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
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
                                        if e.call_f32(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i32>);
        let e = rt::room!(equal_to<i32>);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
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
                                        if e.call_5(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i64>);
        let e = rt::room!(equal_to<i64>);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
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
                                        if e.call_i64(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<isize>);
        let e = rt::room!(equal_to<isize>);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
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
                                        if e.call_isize(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i16>);
        let e = rt::room!(equal_to<i16>);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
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
                                        if e.call_i16(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<i8>);
        let e = rt::room!(equal_to<i8>);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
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
                                        if e.call_i8(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u8>);
        let e = rt::room!(equal_to<u8>);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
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
                            Message::shl_2::<u8, CharTraitsI8>(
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
                                            Message::shl_2::<u8, CharTraitsI8>(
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
                                        if e.call_5(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u32>);
        let e = rt::room!(equal_to<u32>);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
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
                                        if e.call_5(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u64>);
        let e = rt::room!(equal_to<u64>);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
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
                                        if e.call_u64(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<usize>);
        let e = rt::room!(equal_to<usize>);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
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
                                        if e.call_usize(v1, v2) {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(hash<u16>);
        let e = rt::room!(equal_to<u16>);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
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
                                        if e.call_5(v1, v2) {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestEqualToImpliesSameHashCodeTest<i8>,
            TypesI16I64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u8>,
            TypesU16I64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i16>,
            TypesI32I64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u16>,
            TypesU32I64F32,
            HashingTestEqualToImpliesSameHashCodeTest<i32>,
            TypesIsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<u32>,
            TypesUsizeI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<isize>,
            TypesI64F32,
            HashingTestEqualToImpliesSameHashCodeTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    69,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"EqualToImpliesSameHashCode".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestEqualToImpliesSameHashCodeTest_2<gtest_TypeParam_> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<f64> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<f32> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<i32> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<i64> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<isize> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<i16> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<i8> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<u8> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<u32> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<u64> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<usize> {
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
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTest_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTest_2::<u16> {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestHashEqualsHashValueTest<i8>,
            TypesI16I64F32,
            HashingTestHashEqualsHashValueTest<u8>,
            TypesU16I64F32,
            HashingTestHashEqualsHashValueTest<i16>,
            TypesI32I64F32,
            HashingTestHashEqualsHashValueTest<u16>,
            TypesU32I64F32,
            HashingTestHashEqualsHashValueTest<i32>,
            TypesIsizeI64F32,
            HashingTestHashEqualsHashValueTest<u32>,
            TypesUsizeI64F32,
            HashingTestHashEqualsHashValueTest<isize>,
            TypesI64F32,
            HashingTestHashEqualsHashValueTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    83,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashEqualsHashValue".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashEqualsHashValueTest_2<gtest_TypeParam_> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<f64> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<f32> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<i32> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<i64> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<isize> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<i16> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<i8> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<u8> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<u32> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<u64> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<usize> {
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
    rt::VTable<HashingTestHashEqualsHashValueTest_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashEqualsHashValueTest_2::<u16> {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestHashIsStatelessTest<i8>,
            TypesI16I64F32,
            HashingTestHashIsStatelessTest<u8>,
            TypesU16I64F32,
            HashingTestHashIsStatelessTest<i16>,
            TypesI32I64F32,
            HashingTestHashIsStatelessTest<u16>,
            TypesU32I64F32,
            HashingTestHashIsStatelessTest<i32>,
            TypesIsizeI64F32,
            HashingTestHashIsStatelessTest<u32>,
            TypesUsizeI64F32,
            HashingTestHashIsStatelessTest<isize>,
            TypesI64F32,
            HashingTestHashIsStatelessTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    92,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsStateless".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsStatelessTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsStatelessTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTest_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<f64> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<f32> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<i32> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<i64> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<isize> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<i16> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<i8> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<u8> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<u32> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<u64> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<usize> {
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
    rt::VTable<HashingTestHashIsStatelessTest_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashIsStatelessTest_2::<u16> {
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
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
            SetF64::insert_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF64::begin(vs);
        let end = SetF64::end(vs);
        while ne_tree_const_iterator::<f64, __tree_node<f64, f64>>(begin, end) {
            {
                let mut v = TreeConstIteratorF64::deref::<f64>(&raw const begin);
                let h = rt::room!(hash<f64>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorF64::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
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
            SetF32::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF32::begin_2(vs);
        let end = SetF32::end_2(vs);
        while ne_tree_const_iterator::<f32, __tree_node_2<f32>>(begin, end) {
            {
                let mut v = TreeConstIteratorF32::deref::<f32>(&raw const begin);
                let h = rt::room!(hash<f32>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorF32::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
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
            SetI32Allocator::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI32Allocator::begin_2(vs);
        let end = SetI32Allocator::end_2(vs);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            {
                let mut v = TreeConstIteratorI32::deref::<i32>(&raw const begin);
                let h = rt::room!(hash<i32>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call_i32(*v),
                );
            }
            TreeConstIteratorI32::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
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
            SetI64::insert_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI64::begin(vs);
        let end = SetI64::end(vs);
        while ne_tree_const_iterator::<i64, __tree_node<i64, i64>>(begin, end) {
            {
                let mut v = TreeConstIteratorI64::deref::<i64>(&raw const begin);
                let h = rt::room!(hash<i64>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorI64::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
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
            SetIsize::insert_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetIsize::begin(vs);
        let end = SetIsize::end(vs);
        while ne_tree_const_iterator::<isize, __tree_node<isize, isize>>(begin, end) {
            {
                let mut v = TreeConstIteratorIsize::deref::<isize>(&raw const begin);
                let h = rt::room!(hash<isize>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorIsize::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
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
            SetI16::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI16::begin_2(vs);
        let end = SetI16::end_2(vs);
        while ne_tree_const_iterator::<i16, __tree_node_2<i16>>(begin, end) {
            {
                let mut v = TreeConstIteratorI16::deref::<i16>(&raw const begin);
                let h = rt::room!(hash<i16>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorI16::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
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
            SetI8::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI8::begin_2(vs);
        let end = SetI8::end_2(vs);
        while ne_tree_const_iterator::<i8, __tree_node_2<i8>>(begin, end) {
            {
                let mut v = TreeConstIteratorI8::deref::<i8>(&raw const begin);
                let h = rt::room!(hash<i8>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorI8::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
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
            SetU8::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU8::begin_2(vs);
        let end = SetU8::end_2(vs);
        while ne_tree_const_iterator::<u8, __tree_node_2<u8>>(begin, end) {
            {
                let mut v = TreeConstIteratorU8::deref::<u8>(&raw const begin);
                let h = rt::room!(hash<u8>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call_u8(*v),
                );
            }
            TreeConstIteratorU8::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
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
            SetU32Allocator::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU32Allocator::begin_2(vs);
        let end = SetU32Allocator::end_2(vs);
        while ne_tree_const_iterator::<u32, __tree_node_2<u32>>(begin, end) {
            {
                let mut v = TreeConstIteratorU32::deref::<u32>(&raw const begin);
                let h = rt::room!(hash<u32>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorU32::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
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
            SetU64::insert_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU64::begin(vs);
        let end = SetU64::end(vs);
        while ne_tree_const_iterator::<u64, __tree_node<u64, u64>>(begin, end) {
            {
                let mut v = TreeConstIteratorU64::deref::<u64>(&raw const begin);
                let h = rt::room!(hash<u64>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorU64::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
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
            SetUsizeAllocator::insert_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetUsizeAllocator::begin(vs);
        let end = SetUsizeAllocator::end(vs);
        while ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(begin, end) {
            {
                let mut v = TreeConstIteratorUsize::deref::<usize>(&raw const begin);
                let h = rt::room!(hash<usize>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorUsize::inc(&raw mut begin);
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
        (*this).base.base.vptr = &raw const HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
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
            SetU16::insert_4(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU16::begin_2(vs);
        let end = SetU16::end_2(vs);
        while ne_tree_const_iterator::<u16, __tree_node_2<u16>>(begin, end) {
            {
                let mut v = TreeConstIteratorU16::deref::<u16>(&raw const begin);
                let h = rt::room!(hash<u16>);
                SetUsizeAllocator::insert_move_move_2::<__tree_node<usize, usize>, (), (), AllocatorUsizeTreeNode>(
                    hs,
                    &mut h.call(*v),
                );
            }
            TreeConstIteratorU16::inc(&raw mut begin);
        }
        expect_le!(&(SetU16::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_is_okish_registered() {
    *GTEST_HASHING_TEST_HASH_IS_OKISH_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestHashIsOkishTest<i8>,
            TypesI16I64F32,
            HashingTestHashIsOkishTest<u8>,
            TypesU16I64F32,
            HashingTestHashIsOkishTest<i16>,
            TypesI32I64F32,
            HashingTestHashIsOkishTest<u16>,
            TypesU32I64F32,
            HashingTestHashIsOkishTest<i32>,
            TypesIsizeI64F32,
            HashingTestHashIsOkishTest<u32>,
            TypesUsizeI64F32,
            HashingTestHashIsOkishTest<isize>,
            TypesI64F32,
            HashingTestHashIsOkishTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    101,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashIsOkish".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashIsOkishTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestHashIsOkishTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<f64> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<f32> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<i32> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<i64> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<isize> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<i16> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<i8> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<u8> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<u32> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<u64> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<usize> {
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

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTest_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestHashIsOkishTest_2::<u16> {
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [f64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<f64>(values as *mut f64, (values as *mut f64).add(rt::len(values))),
                &hash_value_array::<f64>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [f32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<f32>(values as *mut f32, (values as *mut f32).add(rt::len(values))),
                &hash_value_array::<f32>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_i32(values as *mut i32, (values as *mut i32).add(rt::len(values))),
                &hashing::hash_value_i32(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<i64>(values as *mut i64, (values as *mut i64).add(rt::len(values))),
                &hash_value_array::<i64>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [isize; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<isize>(values as *mut isize, (values as *mut isize).add(rt::len(values))),
                &hash_value_array::<isize>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i16; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<i16>(values as *mut i16, (values as *mut i16).add(rt::len(values))),
                &hash_value_array::<i16>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i8; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<i8>(values as *mut i8, (values as *mut i8).add(rt::len(values))),
                &hash_value_array::<i8>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u8; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range_u8(values as *mut u8, (values as *mut u8).add(rt::len(values))),
                &hashing::hash_value_u8(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<u32>(values as *mut u32, (values as *mut u32).add(rt::len(values))),
                &hash_value_array::<u32>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<u64>(values as *mut u64, (values as *mut u64).add(rt::len(values))),
                &hash_value_array::<u64>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [usize; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<usize>(values as *mut usize, (values as *mut usize).add(rt::len(values))),
                &hash_value_array::<usize>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashValueArrayUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u16; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"hash_range(values, values + (sizeof(ArraySizeHelper(values))))".as_ptr(),
                c"hash_value(values)".as_ptr(),
                &hash_range::<u16>(values as *mut u16, (values as *mut u16).add(rt::len(values))),
                &hash_value_array::<u16>(values),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_value_array_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestHashValueArrayUsesHashRangeTest<i8>,
            TypesI16I64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u8>,
            TypesU16I64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i16>,
            TypesI32I64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u16>,
            TypesU32I64F32,
            HashingTestHashValueArrayUsesHashRangeTest<i32>,
            TypesIsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<u32>,
            TypesUsizeI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<isize>,
            TypesI64F32,
            HashingTestHashValueArrayUsesHashRangeTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    116,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashValueArrayUsesHashRange".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashValueArrayUsesHashRangeTest_2<gtest_TypeParam_> {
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
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<f64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<f32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<i32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<i64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<isize> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<i16> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<i8> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<u8> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<u32> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<u64> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<usize> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTest_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashValueArrayUsesHashRangeTest_2::<u16> {
        destroy: HashingTestHashValueArrayUsesHashRangeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashValueArrayUsesHashRangeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashValueArrayUsesHashRangeTest::<u16>::test_body,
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
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [f64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 128]>(),
        );
        let expected = hash_range::<f64>(values as *mut f64, (values as *mut f64).add(rt::len(values)));
        let dynamic_span = <span<f64>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<f64, *const f64>::from_arr::<128>(values);
        let static_span = <span_2<f64, 128>>::from_array_ref(values);
        let const_static_span = SpanF64Const::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<f64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f64, { usize::MAX }>(dynamic_span),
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
                &HashF64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f64, { usize::MAX }>(const_dynamic_span),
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
                &HashF64_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<f64, 128>(static_span),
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
                &hash::<SpanF64Const> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f64, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<f64>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<f64>(const_dynamic_span),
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
                &hash_value_span::<f64, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<f64>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<f64>, f64, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<f64, *const f64>, f64, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<f64, 128>, f64, 128>(static_span),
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
                &Hasher::combine::<SpanF64Const, f64, 128>(const_static_span),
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
        let expected_empty = hash_range::<f64>(values as *mut f64, values as *mut f64);
        let empty_dynamic_span = <span<f64>>::new_2();
        let empty_const_dynamic_span = span::<f64, *const f64>::new();
        let empty_static_span = <span_2<f64, 0>>::with_first(values as *mut f64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<f64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f64, { usize::MAX }>(empty_dynamic_span),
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
                &HashF64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f64, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashF64_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<f64, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<f64>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<f64>(empty_const_dynamic_span),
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
                &hash_value_span::<f64, 0>(empty_static_span),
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
                &Hasher::combine::<span<f64>, f64, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<f64, *const f64>, f64, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<f64, 0>, f64, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [f32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 128]>(),
        );
        let expected = hash_range::<f32>(values as *mut f32, (values as *mut f32).add(rt::len(values)));
        let dynamic_span = <span<f32>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<f32, *const f32>::from_arr::<128>(values);
        let static_span = <span_2<f32, 128>>::from_array_ref(values);
        let const_static_span = SpanF32Const::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<f32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f32, { usize::MAX }>(dynamic_span),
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
                &HashF32Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f32, { usize::MAX }>(const_dynamic_span),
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
                &HashF32_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<f32, 128>(static_span),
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
                &hash::<SpanF32Const> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f32, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<f32>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<f32>(const_dynamic_span),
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
                &hash_value_span::<f32, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<f32>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<f32>, f32, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<f32, *const f32>, f32, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<f32, 128>, f32, 128>(static_span),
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
                &Hasher::combine::<SpanF32Const, f32, 128>(const_static_span),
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
        let expected_empty = hash_range::<f32>(values as *mut f32, values as *mut f32);
        let empty_dynamic_span = <span<f32>>::new_2();
        let empty_const_dynamic_span = span::<f32, *const f32>::new();
        let empty_static_span = <span_2<f32, 0>>::with_first(values as *mut f32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<f32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f32, { usize::MAX }>(empty_dynamic_span),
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
                &HashF32Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<f32, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashF32_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<f32, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<f32>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<f32>(empty_const_dynamic_span),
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
                &hash_value_span::<f32, 0>(empty_static_span),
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
                &Hasher::combine::<span<f32>, f32, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<f32, *const f32>, f32, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<f32, 0>, f32, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 128]>(),
        );
        let expected = hash_range_i32(values as *mut i32, (values as *mut i32).add(rt::len(values)));
        let dynamic_span = <span<i32>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<i32, *const i32>::from_arr::<128>(values);
        let static_span = <span_2<i32, 128>>::from_array_ref(values);
        let const_static_span = SpanI32_128::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<i32>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_span_i32(dynamic_span),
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
                &HashI32Const { _empty: 0, _of: std::marker::PhantomData }.call_i32_span_i32_const(const_dynamic_span),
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
                &HashI32_128 { _empty: 0, _of: std::marker::PhantomData }.call_i32_span(static_span),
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
                &hash::<SpanI32_128> { _empty: 0, _of: std::marker::PhantomData }
                    .call_i32_span_i32_const(const_static_span),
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
                &hash_value_span_i32(dynamic_span),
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
                &hash_value_span_i32_const_18446744073709551615(const_dynamic_span),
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
                &crate::src::base::hashing::hash_value_span_i32::<128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_i32_const_128(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_i32_span_4(dynamic_span),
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
                &Hasher::combine_i32_span_2(const_dynamic_span),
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
                &Hasher::combine_i32_span_3::<128>(static_span),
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
                &Hasher::combine_i32_span(const_static_span),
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
        let expected_empty = hash_range_i32(values as *mut i32, values as *mut i32);
        let empty_dynamic_span = <span<i32>>::new_2();
        let empty_const_dynamic_span = span::<i32, *const i32>::new();
        let empty_static_span = <span_2<i32, 0>>::with_first(values as *mut i32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<i32>> { _empty: 0, _of: std::marker::PhantomData }.call_i32_span_i32(empty_dynamic_span),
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
                &HashI32Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_i32_span_i32_const(empty_const_dynamic_span),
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
                &HashI32_0 { _empty: 0, _of: std::marker::PhantomData }.call_i32_span(empty_static_span),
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
                &hash_value_span_i32(empty_dynamic_span),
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
                &hash_value_span_i32_const_18446744073709551615(empty_const_dynamic_span),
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
                &crate::src::base::hashing::hash_value_span_i32::<0>(empty_static_span),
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
                &Hasher::combine_i32_span_4(empty_dynamic_span),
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
                &Hasher::combine_i32_span_2(empty_const_dynamic_span),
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
                &Hasher::combine_i32_span_3::<0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 128]>(),
        );
        let expected = hash_range::<i64>(values as *mut i64, (values as *mut i64).add(rt::len(values)));
        let dynamic_span = <span<i64>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<i64, *const i64>::from_arr::<128>(values);
        let static_span = <span_2<i64, 128>>::from_array_ref(values);
        let const_static_span = SpanI64::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<i64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i64, { usize::MAX }>(dynamic_span),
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
                &HashI64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i64, { usize::MAX }>(const_dynamic_span),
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
                &HashI64_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i64, 128>(static_span),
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
                &hash::<SpanI64> { _empty: 0, _of: std::marker::PhantomData }.call_span::<i64, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<i64>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i64>(const_dynamic_span),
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
                &hash_value_span::<i64, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<i64>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<i64>, i64, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<i64, *const i64>, i64, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<i64, 128>, i64, 128>(static_span),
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
                &Hasher::combine::<SpanI64, i64, 128>(const_static_span),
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
        let expected_empty = hash_range::<i64>(values as *mut i64, values as *mut i64);
        let empty_dynamic_span = <span<i64>>::new_2();
        let empty_const_dynamic_span = span::<i64, *const i64>::new();
        let empty_static_span = <span_2<i64, 0>>::with_first(values as *mut i64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<i64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i64, { usize::MAX }>(empty_dynamic_span),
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
                &HashI64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i64, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashI64_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i64, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<i64>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i64>(empty_const_dynamic_span),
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
                &hash_value_span::<i64, 0>(empty_static_span),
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
                &Hasher::combine::<span<i64>, i64, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<i64, *const i64>, i64, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<i64, 0>, i64, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [isize; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 128]>(),
        );
        let expected = hash_range::<isize>(values as *mut isize, (values as *mut isize).add(rt::len(values)));
        let dynamic_span = <span<isize>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<isize, *const isize>::from_arr::<128>(values);
        let static_span = <span_2<isize, 128>>::from_array_ref(values);
        let const_static_span = SpanIsize::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<isize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<isize, { usize::MAX }>(dynamic_span),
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
                &HashIsizeConst { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<isize, { usize::MAX }>(const_dynamic_span),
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
                &HashIsize128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<isize, 128>(static_span),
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
                &hash::<SpanIsize> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<isize, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<isize>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<isize>(const_dynamic_span),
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
                &hash_value_span::<isize, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<isize>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<isize>, isize, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<isize, *const isize>, isize, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<isize, 128>, isize, 128>(static_span),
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
                &Hasher::combine::<SpanIsize, isize, 128>(const_static_span),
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
        let expected_empty = hash_range::<isize>(values as *mut isize, values as *mut isize);
        let empty_dynamic_span = <span<isize>>::new_2();
        let empty_const_dynamic_span = span::<isize, *const isize>::new();
        let empty_static_span = <span_2<isize, 0>>::with_first(values as *mut isize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<isize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<isize, { usize::MAX }>(empty_dynamic_span),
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
                &HashIsizeConst { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<isize, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashIsize0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<isize, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<isize>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<isize>(empty_const_dynamic_span),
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
                &hash_value_span::<isize, 0>(empty_static_span),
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
                &Hasher::combine::<span<isize>, isize, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<isize, *const isize>, isize, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<isize, 0>, isize, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i16; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 128]>(),
        );
        let expected = hash_range::<i16>(values as *mut i16, (values as *mut i16).add(rt::len(values)));
        let dynamic_span = <span<i16>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<i16, *const i16>::from_arr::<128>(values);
        let static_span = <span_2<i16, 128>>::from_array_ref(values);
        let const_static_span = SpanI16::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<i16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i16, { usize::MAX }>(dynamic_span),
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
                &HashI16Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i16, { usize::MAX }>(const_dynamic_span),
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
                &HashI16_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i16, 128>(static_span),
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
                &hash::<SpanI16> { _empty: 0, _of: std::marker::PhantomData }.call_span::<i16, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<i16>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i16>(const_dynamic_span),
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
                &hash_value_span::<i16, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<i16>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<i16>, i16, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<i16, *const i16>, i16, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<i16, 128>, i16, 128>(static_span),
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
                &Hasher::combine::<SpanI16, i16, 128>(const_static_span),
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
        let expected_empty = hash_range::<i16>(values as *mut i16, values as *mut i16);
        let empty_dynamic_span = <span<i16>>::new_2();
        let empty_const_dynamic_span = span::<i16, *const i16>::new();
        let empty_static_span = <span_2<i16, 0>>::with_first(values as *mut i16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<i16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i16, { usize::MAX }>(empty_dynamic_span),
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
                &HashI16Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i16, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashI16_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i16, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<i16>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i16>(empty_const_dynamic_span),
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
                &hash_value_span::<i16, 0>(empty_static_span),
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
                &Hasher::combine::<span<i16>, i16, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<i16, *const i16>, i16, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<i16, 0>, i16, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [i8; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 128]>(),
        );
        let expected = hash_range::<i8>(values as *mut i8, (values as *mut i8).add(rt::len(values)));
        let dynamic_span = <span<i8>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<i8, *const i8>::from_arr::<128>(values);
        let static_span = <span_2<i8, 128>>::from_array_ref(values);
        let const_static_span = SpanI8::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<i8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i8, { usize::MAX }>(dynamic_span),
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
                &HashI8Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i8, { usize::MAX }>(const_dynamic_span),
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
                &HashI8_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i8, 128>(static_span),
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
                &hash::<SpanI8> { _empty: 0, _of: std::marker::PhantomData }.call_span::<i8, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<i8>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i8>(const_dynamic_span),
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
                &hash_value_span::<i8, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<i8>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<i8>, i8, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<i8, *const i8>, i8, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<i8, 128>, i8, 128>(static_span),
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
                &Hasher::combine::<SpanI8, i8, 128>(const_static_span),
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
        let expected_empty = hash_range::<i8>(values as *mut i8, values as *mut i8);
        let empty_dynamic_span = <span<i8>>::new_2();
        let empty_const_dynamic_span = span::<i8, *const i8>::new();
        let empty_static_span = <span_2<i8, 0>>::with_first(values as *mut i8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<i8>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i8, { usize::MAX }>(empty_dynamic_span),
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
                &HashI8Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<i8, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashI8_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<i8, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<i8>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<i8>(empty_const_dynamic_span),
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
                &hash_value_span::<i8, 0>(empty_static_span),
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
                &Hasher::combine::<span<i8>, i8, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<i8, *const i8>, i8, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<i8, 0>, i8, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u8; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 128]>(),
        );
        let expected = hash_range_u8(values as *mut u8, (values as *mut u8).add(rt::len(values)));
        let dynamic_span = <span<u8>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<u8, *const u8>::from_arr::<128>(values);
        let static_span = <span_2<u8, 128>>::from_array_ref(values);
        let const_static_span = SpanU8::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<u8>> { _empty: 0, _of: std::marker::PhantomData }.call_u8_span_u8(dynamic_span),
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
                &HashU8Const { _empty: 0, _of: std::marker::PhantomData }.call_u8_span_u8_const(const_dynamic_span),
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
                &HashU8_128 { _empty: 0, _of: std::marker::PhantomData }.call_u8_span(static_span),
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
                &hash::<SpanU8> { _empty: 0, _of: std::marker::PhantomData }.call_u8_span_u8_const(const_static_span),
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
                &hash_value_span_u8(dynamic_span),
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
                &hash_value_span_u8_const_18446744073709551615(const_dynamic_span),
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
                &crate::src::base::hashing::hash_value_span_u8::<128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_u8_const_128(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine_u8_5(dynamic_span),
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
                &Hasher::combine_u8_3(const_dynamic_span),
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
                &Hasher::combine_u8_4::<128>(static_span),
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
                &Hasher::combine_u8_2(const_static_span),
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
        let expected_empty = hash_range_u8(values as *mut u8, values as *mut u8);
        let empty_dynamic_span = <span<u8>>::new_2();
        let empty_const_dynamic_span = span::<u8, *const u8>::new();
        let empty_static_span = <span_2<u8, 0>>::with_first(values as *mut u8, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<u8>> { _empty: 0, _of: std::marker::PhantomData }.call_u8_span_u8(empty_dynamic_span),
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
                &HashU8Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_u8_span_u8_const(empty_const_dynamic_span),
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
                &HashU8_0 { _empty: 0, _of: std::marker::PhantomData }.call_u8_span(empty_static_span),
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
                &hash_value_span_u8(empty_dynamic_span),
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
                &hash_value_span_u8_const_18446744073709551615(empty_const_dynamic_span),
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
                &crate::src::base::hashing::hash_value_span_u8::<0>(empty_static_span),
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
                &Hasher::combine_u8_5(empty_dynamic_span),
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
                &Hasher::combine_u8_3(empty_const_dynamic_span),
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
                &Hasher::combine_u8_4::<0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u32; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 128]>(),
        );
        let expected = hash_range::<u32>(values as *mut u32, (values as *mut u32).add(rt::len(values)));
        let dynamic_span = <span<u32>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<u32, *const u32>::from_arr::<128>(values);
        let static_span = <span_2<u32, 128>>::from_array_ref(values);
        let const_static_span = SpanU32::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<u32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u32, { usize::MAX }>(dynamic_span),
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
                &HashU32Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u32, { usize::MAX }>(const_dynamic_span),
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
                &HashU32_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u32, 128>(static_span),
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
                &hash::<SpanU32> { _empty: 0, _of: std::marker::PhantomData }.call_span::<u32, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<u32>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u32>(const_dynamic_span),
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
                &hash_value_span::<u32, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<u32>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<u32>, u32, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<u32, *const u32>, u32, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<u32, 128>, u32, 128>(static_span),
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
                &Hasher::combine::<SpanU32, u32, 128>(const_static_span),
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
        let expected_empty = hash_range::<u32>(values as *mut u32, values as *mut u32);
        let empty_dynamic_span = <span<u32>>::new_2();
        let empty_const_dynamic_span = span::<u32, *const u32>::new();
        let empty_static_span = <span_2<u32, 0>>::with_first(values as *mut u32, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<u32>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u32, { usize::MAX }>(empty_dynamic_span),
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
                &HashU32Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u32, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashU32_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u32, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<u32>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u32>(empty_const_dynamic_span),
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
                &hash_value_span::<u32, 0>(empty_static_span),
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
                &Hasher::combine::<span<u32>, u32, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<u32, *const u32>, u32, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<u32, 0>, u32, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u64; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 128]>(),
        );
        let expected = hash_range::<u64>(values as *mut u64, (values as *mut u64).add(rt::len(values)));
        let dynamic_span = <span<u64>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<u64, *const u64>::from_arr::<128>(values);
        let static_span = <span_2<u64, 128>>::from_array_ref(values);
        let const_static_span = SpanU64::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<u64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u64, { usize::MAX }>(dynamic_span),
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
                &HashU64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u64, { usize::MAX }>(const_dynamic_span),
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
                &HashU64_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u64, 128>(static_span),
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
                &hash::<SpanU64> { _empty: 0, _of: std::marker::PhantomData }.call_span::<u64, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<u64>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u64>(const_dynamic_span),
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
                &hash_value_span::<u64, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<u64>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<u64>, u64, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<u64, *const u64>, u64, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<u64, 128>, u64, 128>(static_span),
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
                &Hasher::combine::<SpanU64, u64, 128>(const_static_span),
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
        let expected_empty = hash_range::<u64>(values as *mut u64, values as *mut u64);
        let empty_dynamic_span = <span<u64>>::new_2();
        let empty_const_dynamic_span = span::<u64, *const u64>::new();
        let empty_static_span = <span_2<u64, 0>>::with_first(values as *mut u64, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<u64>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u64, { usize::MAX }>(empty_dynamic_span),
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
                &HashU64Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u64, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashU64_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u64, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<u64>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u64>(empty_const_dynamic_span),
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
                &hash_value_span::<u64, 0>(empty_static_span),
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
                &Hasher::combine::<span<u64>, u64, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<u64, *const u64>, u64, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<u64, 0>, u64, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [usize; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 128]>(),
        );
        let expected = hash_range::<usize>(values as *mut usize, (values as *mut usize).add(rt::len(values)));
        let dynamic_span = <span<usize>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<usize, *const usize>::from_arr::<128>(values);
        let static_span = <span_2<usize, 128>>::from_array_ref(values);
        let const_static_span = SpanUsize::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<usize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<usize, { usize::MAX }>(dynamic_span),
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
                &HashUsizeConst { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<usize, { usize::MAX }>(const_dynamic_span),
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
                &HashUsize128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<usize, 128>(static_span),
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
                &hash::<SpanUsize> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<usize, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<usize>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<usize>(const_dynamic_span),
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
                &hash_value_span::<usize, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<usize>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<usize>, usize, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<usize, *const usize>, usize, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<usize, 128>, usize, 128>(static_span),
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
                &Hasher::combine::<SpanUsize, usize, 128>(const_static_span),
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
        let expected_empty = hash_range::<usize>(values as *mut usize, values as *mut usize);
        let empty_dynamic_span = <span<usize>>::new_2();
        let empty_const_dynamic_span = span::<usize, *const usize>::new();
        let empty_static_span = <span_2<usize, 0>>::with_first(values as *mut usize, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<usize>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<usize, { usize::MAX }>(empty_dynamic_span),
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
                &HashUsizeConst { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<usize, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashUsize0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<usize, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<usize>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<usize>(empty_const_dynamic_span),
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
                &hash_value_span::<usize, 0>(empty_static_span),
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
                &Hasher::combine::<span<usize>, usize, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<usize, *const usize>, usize, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<usize, 0>, usize, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(values, [u16; 128]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 128]>(),
        );
        let expected = hash_range::<u16>(values as *mut u16, (values as *mut u16).add(rt::len(values)));
        let dynamic_span = <span<u16>>::from_arr_array_ref::<128>(values);
        let const_dynamic_span = span::<u16, *const u16>::from_arr::<128>(values);
        let static_span = <span_2<u16, 128>>::from_array_ref(values);
        let const_static_span = SpanU16::new(values);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash<std::span<TypeParam>>{}(dynamic_span)".as_ptr(),
                &raw const expected,
                &hash::<span<u16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u16, { usize::MAX }>(dynamic_span),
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
                &HashU16Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u16, { usize::MAX }>(const_dynamic_span),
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
                &HashU16_128 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u16, 128>(static_span),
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
                &hash::<SpanU16> { _empty: 0, _of: std::marker::PhantomData }.call_span::<u16, 128>(const_static_span),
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
                &hash_value_span_18446744073709551615::<u16>(dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u16>(const_dynamic_span),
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
                &hash_value_span::<u16, 128>(static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"hash_value(const_static_span)".as_ptr(),
                &raw const expected,
                &hash_value_span_const_128::<u16>(const_static_span),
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
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_combined".as_ptr(),
                c"Hasher::Combine(dynamic_span)".as_ptr(),
                &raw const expected_combined,
                &Hasher::combine::<span<u16>, u16, { usize::MAX }>(dynamic_span),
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
                &Hasher::combine::<span<u16, *const u16>, u16, { usize::MAX }>(const_dynamic_span),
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
                &Hasher::combine::<span_2<u16, 128>, u16, 128>(static_span),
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
                &Hasher::combine::<SpanU16, u16, 128>(const_static_span),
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
        let expected_empty = hash_range::<u16>(values as *mut u16, values as *mut u16);
        let empty_dynamic_span = <span<u16>>::new_2();
        let empty_const_dynamic_span = span::<u16, *const u16>::new();
        let empty_static_span = <span_2<u16, 0>>::with_first(values as *mut u16, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"expected_empty".as_ptr(),
                c"hash<std::span<TypeParam>>{}(empty_dynamic_span)".as_ptr(),
                &raw const expected_empty,
                &hash::<span<u16>> { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u16, { usize::MAX }>(empty_dynamic_span),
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
                &HashU16Const { _empty: 0, _of: std::marker::PhantomData }
                    .call_span::<u16, { usize::MAX }>(empty_const_dynamic_span),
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
                &HashU16_0 { _empty: 0, _of: std::marker::PhantomData }.call_span::<u16, 0>(empty_static_span),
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
                &hash_value_span_18446744073709551615::<u16>(empty_dynamic_span),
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
                &hash_value_span_const_18446744073709551615::<u16>(empty_const_dynamic_span),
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
                &hash_value_span::<u16, 0>(empty_static_span),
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
                &Hasher::combine::<span<u16>, u16, { usize::MAX }>(empty_dynamic_span),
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
                &Hasher::combine::<span<u16, *const u16>, u16, { usize::MAX }>(empty_const_dynamic_span),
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
                &Hasher::combine::<span_2<u16, 0>, u16, 0>(empty_static_span),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_gtest_hashing_test_hash_span_uses_hash_range_registered() {
    *GTEST_HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_REGISTERED.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestHashSpanUsesHashRangeTest<i8>,
            TypesI16I64F32,
            HashingTestHashSpanUsesHashRangeTest<u8>,
            TypesU16I64F32,
            HashingTestHashSpanUsesHashRangeTest<i16>,
            TypesI32I64F32,
            HashingTestHashSpanUsesHashRangeTest<u16>,
            TypesU32I64F32,
            HashingTestHashSpanUsesHashRangeTest<i32>,
            TypesIsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<u32>,
            TypesUsizeI64F32,
            HashingTestHashSpanUsesHashRangeTest<isize>,
            TypesI64F32,
            HashingTestHashSpanUsesHashRangeTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    122,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"HashSpanUsesHashRange".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestHashSpanUsesHashRangeTest_2<gtest_TypeParam_> {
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
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<f64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<f32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<i32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<i64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<isize> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<i16> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<i8> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<u8> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<u32> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<u64> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<usize> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTest_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestHashSpanUsesHashRangeTest_2::<u16> {
        destroy: HashingTestHashSpanUsesHashRangeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestHashSpanUsesHashRangeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestHashSpanUsesHashRangeTest::<u16>::test_body,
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }.call_5(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<i64> { _empty: 0, _of: std::marker::PhantomData }.call_i64(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData }.call_isize(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<i16> { _empty: 0, _of: std::marker::PhantomData }.call_i16(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<i8> { _empty: 0, _of: std::marker::PhantomData }.call_i8(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }.call_5(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_5(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<u64> { _empty: 0, _of: std::marker::PhantomData }.call_u64(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(v1, v2),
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
        (*this).base.base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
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
                    &equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }.call_5(v1, v2),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestBitEqualToTest<i8>,
            TypesI16I64F32,
            HashingTestBitEqualToTest<u8>,
            TypesU16I64F32,
            HashingTestBitEqualToTest<i16>,
            TypesI32I64F32,
            HashingTestBitEqualToTest<u16>,
            TypesU32I64F32,
            HashingTestBitEqualToTest<i32>,
            TypesIsizeI64F32,
            HashingTestBitEqualToTest<u32>,
            TypesUsizeI64F32,
            HashingTestBitEqualToTest<isize>,
            TypesI64F32,
            HashingTestBitEqualToTest<usize>,
            TypesU64F32,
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
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    171,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualTo".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToTest_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut HashingTestBitEqualToTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<f64> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<f32> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<i32> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<i64> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<isize> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<i16> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<i8> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<u8> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<u32> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<u64> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<usize> {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTest_2<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HashingTestBitEqualToTest_2::<u16> {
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
pub struct HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_> {
    pub base: HashingTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF64);
        let e = rt::room!(BitEqualToF64);
        rt::local!(values, [f64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f64>::rng(this as *mut HashingTest<f64>),
            values as *mut rt::c_void,
            size_of::<[f64; 32]>(),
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashF32);
        let e = rt::room!(BitEqualToF32);
        rt::local!(values, [f32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<f32>::rng(this as *mut HashingTest<f32>),
            values as *mut rt::c_void,
            size_of::<[f32; 32]>(),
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI32);
        let e = rt::room!(BitEqualToI32);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i32>::rng(this as *mut HashingTest<i32>),
            values as *mut rt::c_void,
            size_of::<[i32; 32]>(),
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
                                        if (equal_to::<i32> { _empty: 0, _of: std::marker::PhantomData }).call_5(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI64);
        let e = rt::room!(BitEqualToI64);
        rt::local!(values, [i64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i64>::rng(this as *mut HashingTest<i64>),
            values as *mut rt::c_void,
            size_of::<[i64; 32]>(),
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
                                        if (equal_to::<i64> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_i64(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashIsize);
        let e = rt::room!(BitEqualToIsize);
        rt::local!(values, [isize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<isize>::rng(this as *mut HashingTest<isize>),
            values as *mut rt::c_void,
            size_of::<[isize; 32]>(),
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
                                        if (equal_to::<isize> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_isize(v1, v2)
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI16);
        let e = rt::room!(BitEqualToI16);
        rt::local!(values, [i16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i16>::rng(this as *mut HashingTest<i16>),
            values as *mut rt::c_void,
            size_of::<[i16; 32]>(),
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
                                        if (equal_to::<i16> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_i16(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashI8);
        let e = rt::room!(BitEqualToI8);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<i8>::rng(this as *mut HashingTest<i8>),
            values as *mut rt::c_void,
            size_of::<[i8; 32]>(),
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
                                        if (equal_to::<i8> { _empty: 0, _of: std::marker::PhantomData }).call_i8(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU8);
        let e = rt::room!(BitEqualToU8);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u8>::rng(this as *mut HashingTest<u8>),
            values as *mut rt::c_void,
            size_of::<[u8; 32]>(),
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
                            Message::shl_2::<u8, CharTraitsI8>(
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
                                            Message::shl_2::<u8, CharTraitsI8>(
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
                                        if (equal_to::<u8> { _empty: 0, _of: std::marker::PhantomData }).call_5(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU32);
        let e = rt::room!(BitEqualToU32);
        rt::local!(values, [u32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u32>::rng(this as *mut HashingTest<u32>),
            values as *mut rt::c_void,
            size_of::<[u32; 32]>(),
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
                                        if (equal_to::<u32> { _empty: 0, _of: std::marker::PhantomData }).call_5(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU64);
        let e = rt::room!(BitEqualToU64);
        rt::local!(values, [u64; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u64>::rng(this as *mut HashingTest<u64>),
            values as *mut rt::c_void,
            size_of::<[u64; 32]>(),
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
                                        if (equal_to::<u64> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_u64(v1, v2)
                                        {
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashUsize);
        let e = rt::room!(BitEqualToUsize);
        rt::local!(values, [usize; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<usize>::rng(this as *mut HashingTest<usize>),
            values as *mut rt::c_void,
            size_of::<[usize; 32]>(),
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
                                        if (equal_to::<usize> { _empty: 0, _of: std::marker::PhantomData })
                                            .call_usize(v1, v2)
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

impl HashingTestBitEqualToImpliesSameBitHashTestVtable<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr =
            &raw const HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn test_body(this: *mut Self) {
        let h = rt::room!(BitHashU16);
        let e = rt::room!(BitEqualToU16);
        rt::local!(values, [u16; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::<u16>::rng(this as *mut HashingTest<u16>),
            values as *mut rt::c_void,
            size_of::<[u16; 32]>(),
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
                                        if (equal_to::<u16> { _empty: 0, _of: std::marker::PhantomData }).call_5(v1, v2)
                                        {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, VectorStringAllocator);
        TypeParameterizedTest::<TypesU8I64F32>::register::<
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>,
            TypesI16I64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>,
            TypesU16I64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>,
            TypesI32I64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>,
            TypesU32I64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>,
            TypesIsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>,
            TypesUsizeI64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>,
            TypesI64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>,
            TypesU64F32,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>,
            HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>,
        >(
            rt::EMPTY.as_ptr(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    183,
                );
                t_2.live()
            },
            c"HashingTest".as_ptr(),
            c"BitEqualToImpliesSameBitHash".as_ptr(),
            0,
            {
                generate_names_i8::<TypesU8I64F32, TypesI16I64F32>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashingTestBitEqualToImpliesSameBitHashTestVtable_2<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut HashingTestBitEqualToImpliesSameBitHashTestVtable<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<f64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<f32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<i32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<i64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<isize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<i16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<i8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<u8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<u32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<u64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<usize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable_2<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable_2::<u16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16>::test_body,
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

pub unsafe fn hash_value(v: *const Foo) -> usize { hash_combine_i32_4::<f64>((*v).x, &raw const (*v).y) }

impl HashValue for *const Foo {
    #[inline(always)]
    unsafe fn hash_value(v: Self) -> usize { hash_value(v) }
}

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
                                                    &hash_combine_i32_4::<f64>(x, &raw const y),
                                                    &h.call_4(&raw const foo),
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
                                            let foo_span = span::<Foo, *const Foo>::with_first_ptr_2(&raw mut foo, 1);
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare::<usize, usize>(
                                                    &raw mut gtest_ar,
                                                    c"hash_range(&foo, &foo + 1)".as_ptr(),
                                                    c"hash<std::span<const Foo>>{}(foo_span)".as_ptr(),
                                                    &hash_range_foo(&raw mut foo, (&raw mut foo).add(1)),
                                                    &HashFoo { _empty: 0, _of: std::marker::PhantomData }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestHashUsesArgumentDependentLookupTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashUsesArgumentDependentLookup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrHashingTestHashUsesArgumentDependentLookupTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestHashUsesArgumentDependentLookupTest>>(TestFactoryImplVtable::<HashingTestHashUsesArgumentDependentLookupTest>::new_hashing_test_hash_uses_argument_dependent_lookup_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static INT_VALUES: rt::Const<[i32; 6]> = rt::Const::new([i32::MIN, -1, 0, 1, 42, i32::MAX]);

pub static DOUBLE_VALUES: rt::Const<[f64; 6]> = rt::Const::new([f64::MIN_POSITIVE, -1.0, 0.0, 0.0, 1.0, f64::MAX]);

impl HashingTestHashUsesArgumentDependentLookupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HASHING_TEST_HASH_USES_ARGUMENT_DEPENDENT_LOOKUP_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestBitEqualToFloatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitEqualToFloat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrHashingTestBitEqualToFloatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestBitEqualToFloatTest>>(
                    TestFactoryImplVtable::<HashingTestBitEqualToFloatTest>::new_hashing_test_bit_equal_to_float_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitEqualToFloatTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_FLOAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitHashFloatDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrHashingTestBitHashFloatDifferentForZeroAndMinusZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>>(TestFactoryImplVtable::<HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_float_different_for_zero_and_minus_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitHashFloatDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HASHING_TEST_BIT_HASH_FLOAT_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            __size: 45,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestBitEqualToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitEqualToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                242,
            ),
            UniquePtrHashingTestBitEqualToDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestBitEqualToDoubleTest>>(
                    TestFactoryImplVtable::<HashingTestBitEqualToDoubleTest>::new_hashing_test_bit_equal_to_double_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitEqualToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const HASHING_TEST_BIT_EQUAL_TO_DOUBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HashingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BitHashDoubleDifferentForZeroAndMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/hashing-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrHashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>>(TestFactoryImplVtable::<HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest>::new_hashing_test_bit_hash_double_different_for_zero_and_minus_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HashingTestBitHashDoubleDifferentForZeroAndMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const HASHING_TEST_BIT_HASH_DOUBLE_DIFFERENT_FOR_ZERO_AND_MINUS_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
