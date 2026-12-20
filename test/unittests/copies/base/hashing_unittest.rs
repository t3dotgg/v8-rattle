// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/hashing-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::equal_to;
use crate::lib::set::{
    SetF32, SetF64, SetI16, SetI32Allocator, SetI64, SetI8, SetIsize, SetU16, SetU32Allocator, SetU64, SetU8,
    SetUsizeAllocator,
};
use crate::lib::tree::{__tree_const_iterator, ne_tree_const_iterator};
use crate::src::base::hashing::{
    BitEqualToF32, BitEqualToF64, BitEqualToI16, BitEqualToI32, BitEqualToI64, BitEqualToI8, BitEqualToIsize,
    BitEqualToU16, BitEqualToU32, BitEqualToU64, BitEqualToU8, BitEqualToUsize, BitHashF32, BitHashF64, BitHashI16,
    BitHashI32, BitHashI64, BitHashI8, BitHashIsize, BitHashU16, BitHashU32, BitHashU64, BitHashU8, BitHashUsize, hash,
    hash_value_f32, hash_value_f64, hash_value_i16, hash_value_i32, hash_value_i64, hash_value_i8, hash_value_isize,
    hash_value_u16, hash_value_u32, hash_value_u64, hash_value_u8, hash_value_usize,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::base::hashing_unittest::{
    HashingTest, HashingTestBitEqualToImpliesSameBitHashTest, HashingTestBitEqualToImpliesSameBitHashTestVtable,
    HashingTestBitEqualToTest, HashingTestBitEqualToTestVtable, HashingTestEqualToImpliesSameHashCodeTest,
    HashingTestEqualToImpliesSameHashCodeTestVtable, HashingTestHashEqualsHashValueTest,
    HashingTestHashEqualsHashValueTestVtable, HashingTestHashIsOkishTest, HashingTestHashIsOkishTestVtable,
    HashingTestHashIsStatelessTest, HashingTestHashIsStatelessTestVtable, HashingTestHashSpanUsesHashRangeTest,
    HashingTestHashSpanUsesHashRangeTestVtable, HashingTestHashValueArrayUsesHashRangeTest,
    HashingTestHashValueArrayUsesHashRangeTestVtable, HashingTestVtable, get_random_seed_from_flag,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, expect_le,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_pred_impl::{
    assert_pred2_helper_f32, assert_pred2_helper_f64, assert_pred2_helper_i8, assert_pred2_helper_u8, expect_pred2,
    expect_pred2_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;

impl HashingTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(HASHING_TEST_F64_VTABLE);
        RandomNumberGenerator::construct_with_seed(
            &raw mut (*this).rng,
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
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
            get_random_seed_from_flag(V8_FLAGS.random_seed.to_value()),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

pub static HASHING_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_ISIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_USIZE_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

impl HashingTestEqualToImpliesSameHashCodeTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body_i32(this: *mut Self) {
        let h = rt::room!(hash<i32>);
        let e = rt::room!(equal_to<i32>);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<i32>),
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
                                        if e.call_2(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_i32(v1),
                                                    &h.call_i32(v2),
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body_i8(this: *mut Self) {
        let h = rt::room!(hash<i8>);
        let e = rt::room!(equal_to<i8>);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<i8>),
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
                                            Message::shl_i8(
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
                                        if e.call_i8(v1, v2) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body_u8(this: *mut Self) {
        let h = rt::room!(hash<u8>);
        let e = rt::room!(equal_to<u8>);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<u8>),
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
                            Message::shl_3(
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
                                            Message::shl_3(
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
                                        if e.call_2(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &h.call_u8(v1),
                                                    &h.call_u8(v2),
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestEqualToImpliesSameHashCodeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<f64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<f32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<f32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i32>::test_body_i32,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<isize> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<isize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i16> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<i8> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<i8>::test_body_i8,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u8> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u8>::test_body_u8,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u32> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u64> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<usize> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<usize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_EQUAL_TO_IMPLIES_SAME_HASH_CODE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestEqualToImpliesSameHashCodeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestEqualToImpliesSameHashCodeTestVtable::<u16> {
        destroy: HashingTestEqualToImpliesSameHashCodeTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestEqualToImpliesSameHashCodeTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestEqualToImpliesSameHashCodeTest::<u16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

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
                HashingTest::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            let h = rt::room!(hash<f64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            let h = rt::room!(hash<f32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            let h = rt::room!(hash<i32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            let h = rt::room!(hash<i64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            let h = rt::room!(hash<isize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            let h = rt::room!(hash<i16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            let h = rt::room!(hash<i8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            let h = rt::room!(hash<u8>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            let h = rt::room!(hash<u32>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            let h = rt::room!(hash<u64>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            let h = rt::room!(hash<usize>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            let h = rt::room!(hash<u16>);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_EQUALS_HASH_VALUE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashEqualsHashValueTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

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
                HashingTest::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"h1(v)".as_ptr(), c"h2(v)".as_ptr(), &h1.call(v), &h2.call(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_STATELESS_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsStatelessTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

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
                HashingTest::rng(this as *mut HashingTest<f64>),
                &raw mut v as *mut rt::c_void,
                size_of::<f64>(),
            );
            SetF64::insert_copy_3(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF64::begin_mut(vs);
        let end = SetF64::end_mut(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<f64>(&raw const begin);
                let h = rt::room!(hash<f64>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<f32>),
                &raw mut v as *mut rt::c_void,
                size_of::<f32>(),
            );
            SetF32::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetF32::begin_mut_2(vs);
        let end = SetF32::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<f32>(&raw const begin);
                let h = rt::room!(hash<f32>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<i32>),
                &raw mut v as *mut rt::c_void,
                size_of::<i32>(),
            );
            SetI32Allocator::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI32Allocator::begin_mut_2(vs);
        let end = SetI32Allocator::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<i32>(&raw const begin);
                let h = rt::room!(hash<i32>);
                SetUsizeAllocator::insert_move(hs, &mut h.call_i32(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<i64>),
                &raw mut v as *mut rt::c_void,
                size_of::<i64>(),
            );
            SetI64::insert_copy_3(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI64::begin_mut(vs);
        let end = SetI64::end_mut(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<i64>(&raw const begin);
                let h = rt::room!(hash<i64>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<isize>),
                &raw mut v as *mut rt::c_void,
                size_of::<isize>(),
            );
            SetIsize::insert_copy_3(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetIsize::begin_mut(vs);
        let end = SetIsize::end_mut(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<isize>(&raw const begin);
                let h = rt::room!(hash<isize>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<i16>),
                &raw mut v as *mut rt::c_void,
                size_of::<i16>(),
            );
            SetI16::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI16::begin_mut_2(vs);
        let end = SetI16::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<i16>(&raw const begin);
                let h = rt::room!(hash<i16>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<i8>),
                &raw mut v as *mut rt::c_void,
                size_of::<i8>(),
            );
            SetI8::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetI8::begin_mut_2(vs);
        let end = SetI8::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<i8>(&raw const begin);
                let h = rt::room!(hash<i8>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<u8>),
                &raw mut v as *mut rt::c_void,
                size_of::<u8>(),
            );
            SetU8::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU8::begin_mut_2(vs);
        let end = SetU8::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<u8>(&raw const begin);
                let h = rt::room!(hash<u8>);
                SetUsizeAllocator::insert_move(hs, &mut h.call_u8(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<u32>),
                &raw mut v as *mut rt::c_void,
                size_of::<u32>(),
            );
            SetU32Allocator::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU32Allocator::begin_mut_2(vs);
        let end = SetU32Allocator::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<u32>(&raw const begin);
                let h = rt::room!(hash<u32>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<u64>),
                &raw mut v as *mut rt::c_void,
                size_of::<u64>(),
            );
            SetU64::insert_copy_3(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU64::begin_mut(vs);
        let end = SetU64::end_mut(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<u64>(&raw const begin);
                let h = rt::room!(hash<u64>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<usize>),
                &raw mut v as *mut rt::c_void,
                size_of::<usize>(),
            );
            SetUsizeAllocator::insert_copy_3(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetUsizeAllocator::begin_mut(vs);
        let end = SetUsizeAllocator::end_mut(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<usize>(&raw const begin);
                let h = rt::room!(hash<usize>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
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
                HashingTest::rng(this as *mut HashingTest<u16>),
                &raw mut v as *mut rt::c_void,
                size_of::<u16>(),
            );
            SetU16::insert_copy_2(vs, &raw const v);
        }
        rt::object!(hs = SetUsizeAllocator::construct());
        let mut begin = SetU16::begin_mut_2(vs);
        let end = SetU16::end_mut_2(vs);
        while ne_tree_const_iterator(begin, end) {
            {
                let mut v = __tree_const_iterator::deref::<u16>(&raw const begin);
                let h = rt::room!(hash<u16>);
                SetUsizeAllocator::insert_move(hs, &mut h.call(*v));
            }
            __tree_const_iterator::inc(&raw mut begin);
        }
        expect_le!(&(SetU16::size(vs) / 4), &SetUsizeAllocator::size(hs));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashIsOkishTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_IS_OKISH_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestHashIsOkishTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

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

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_VALUE_ARRAY_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashValueArrayUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

impl HashingTestHashSpanUsesHashRangeTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut f64, *const f64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut f32, *const f32>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<(), ()>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut i64, *const i64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut isize, *const isize>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut i16, *const i16>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestHashSpanUsesHashRangeTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2::<*mut i8, *const i8>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2::<(), ()>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut u32, *const u32>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut u64, *const u64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestHashSpanUsesHashRangeTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut usize, *const usize>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestHashSpanUsesHashRangeTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<*mut u16, *const u16>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_HASH_SPAN_USES_HASH_RANGE_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestHashSpanUsesHashRangeTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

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
                HashingTest::rng(this as *mut HashingTest<f64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<f64>),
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
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<f32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<f32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<f32>),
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
                EqHelper::compare(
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
                HashingTest::rng(this as *mut HashingTest<i32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<i32>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i32>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToI32, i32);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToI32, i32);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i32>())
                        == 0),
                    &equal_to::<i32> { _empty: 0, _of: PhantomData }.call_2(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<i64>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i64>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToI64, i64);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToI64, i64);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i64>())
                        == 0),
                    &equal_to::<i64> { _empty: 0, _of: PhantomData }.call_i64(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<isize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<isize>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<isize>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<isize>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToIsize, isize);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToIsize, isize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<isize>(),
                    ) == 0),
                    &equal_to::<isize> { _empty: 0, _of: PhantomData }.call_isize(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i16>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<i16>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<i16>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToI16, i16);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToI16, i16);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i16>())
                        == 0),
                    &equal_to::<i16> { _empty: 0, _of: PhantomData }.call_i16(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<i8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<i8>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<i8>),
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
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<i8>())
                        == 0),
                    &equal_to::<i8> { _empty: 0, _of: PhantomData }.call_i8(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u8>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u8>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<u8>),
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
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u8>())
                        == 0),
                    &equal_to::<u8> { _empty: 0, _of: PhantomData }.call_2(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u32>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u32>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<u32>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u32>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToU32, u32);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToU32, u32);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u32>())
                        == 0),
                    &equal_to::<u32> { _empty: 0, _of: PhantomData }.call_2(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u64>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u64>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<u64>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u64>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToU64, u64);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToU64, u64);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u64>())
                        == 0),
                    &equal_to::<u64> { _empty: 0, _of: PhantomData }.call_u64(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<usize>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<usize>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<usize>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<usize>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToUsize, usize);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToUsize, usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(
                        &raw mut v1 as *const rt::c_void,
                        &raw mut v2 as *const rt::c_void,
                        size_of::<usize>(),
                    ) == 0),
                    &equal_to::<usize> { _empty: 0, _of: PhantomData }.call_usize(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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
                HashingTest::rng(this as *mut HashingTest<u16>),
                &raw mut v1 as *mut rt::c_void,
                size_of::<u16>(),
            );
            RandomNumberGenerator::next_bytes(
                HashingTest::rng(this as *mut HashingTest<u16>),
                &raw mut v2 as *mut rt::c_void,
                size_of::<u16>(),
            );
            expect_pred2!(pred, &raw const v1, &raw const v1, BitEqualToU16, u16);
            expect_pred2_2!(pred, &raw const v2, &raw const v2, BitEqualToU16, u16);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"memcmp(&v1, &v2, sizeof(TypeParam)) == 0".as_ptr(),
                    c"pred(v1, v2)".as_ptr(),
                    &(rt::memcmp(&raw mut v1 as *const rt::c_void, &raw mut v2 as *const rt::c_void, size_of::<u16>())
                        == 0),
                    &equal_to::<u16> { _empty: 0, _of: PhantomData }.call_2(v1, v2),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_F32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_I8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U8_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U32_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U64_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_TEST_U16_VTABLE: rt::Const<(rt::VTable<HashingTestBitEqualToTestVtable<u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
            _of: PhantomData,
        },
    },));

impl HashingTestBitEqualToImpliesSameBitHashTest<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f64>::construct(this as *mut HashingTest<f64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2::<BitHashF64, BitEqualToF64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f64>::destroy(this as *mut HashingTest<f64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<f32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<f32>::construct(this as *mut HashingTest<f32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body_2::<BitHashF32, BitEqualToF32>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<f32>::destroy(this as *mut HashingTest<f32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i32>::construct(this as *mut HashingTest<i32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE);
    }

    pub unsafe fn test_body_i32(this: *mut Self) {
        let h = rt::room!(BitHashI32);
        let e = rt::room!(BitEqualToI32);
        rt::local!(values, [i32; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<i32>),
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
                                        if (equal_to::<i32> { _empty: 0, _of: PhantomData }).call_2(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(v1),
                                                    &hash::<i32> { _empty: 0, _of: PhantomData }.call_i32(v2),
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i32>::destroy(this as *mut HashingTest<i32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i64>::construct(this as *mut HashingTest<i64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashI64, BitEqualToI64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i64>::destroy(this as *mut HashingTest<i64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<isize>::construct(this as *mut HashingTest<isize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashIsize, BitEqualToIsize>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<isize>::destroy(this as *mut HashingTest<isize>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i16>::construct(this as *mut HashingTest<i16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashI16, BitEqualToI16>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i16>::destroy(this as *mut HashingTest<i16>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<i8>::construct(this as *mut HashingTest<i8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE);
    }

    pub unsafe fn test_body_i8(this: *mut Self) {
        let h = rt::room!(BitHashI8);
        let e = rt::room!(BitEqualToI8);
        rt::local!(values, [i8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<i8>),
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
                                            Message::shl_i8(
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
                                        if (equal_to::<i8> { _empty: 0, _of: PhantomData }).call_i8(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<i8> { _empty: 0, _of: PhantomData }.call(v1),
                                                    &hash::<i8> { _empty: 0, _of: PhantomData }.call(v2),
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<i8>::destroy(this as *mut HashingTest<i8>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u8>::construct(this as *mut HashingTest<u8>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE);
    }

    pub unsafe fn test_body_u8(this: *mut Self) {
        let h = rt::room!(BitHashU8);
        let e = rt::room!(BitEqualToU8);
        rt::local!(values, [u8; 32]);
        RandomNumberGenerator::next_bytes(
            HashingTest::rng(this as *mut HashingTest<u8>),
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
                            Message::shl_3(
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
                                            Message::shl_3(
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
                                        if (equal_to::<u8> { _empty: 0, _of: PhantomData }).call_2(v1, v2) {
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                EqHelper::compare(
                                                    &raw mut gtest_ar,
                                                    c"h(v1)".as_ptr(),
                                                    c"h(v2)".as_ptr(),
                                                    &hash::<u8> { _empty: 0, _of: PhantomData }.call_u8(v1),
                                                    &hash::<u8> { _empty: 0, _of: PhantomData }.call_u8(v2),
                                                );
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u8>::destroy(this as *mut HashingTest<u8>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u32>::construct(this as *mut HashingTest<u32>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashU32, BitEqualToU32>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u32>::destroy(this as *mut HashingTest<u32>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u64>::construct(this as *mut HashingTest<u64>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashU64, BitEqualToU64>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u64>::destroy(this as *mut HashingTest<u64>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<usize>::construct(this as *mut HashingTest<usize>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashUsize, BitEqualToUsize>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<usize>::destroy(this as *mut HashingTest<usize>); }
}

impl HashingTestBitEqualToImpliesSameBitHashTest<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashingTest::<u16>::construct(this as *mut HashingTest<u16>);
        (*this).base.base.vptr = rt::table!(HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body::<BitHashU16, BitEqualToU16>(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HashingTest::<u16>::destroy(this as *mut HashingTest<u16>); }
}

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<f64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<f64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_F32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<f32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<f32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<f32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<f32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<f32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i32>::test_body_i32,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_ISIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<isize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<isize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<isize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<isize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_I8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<i8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<i8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<i8>::test_body_i8,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U8_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u8> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u8>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u8>::test_body_u8,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U32_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u32> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u32>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u32>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U64_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u64> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u64>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u64>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_USIZE_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<usize> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<usize>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<usize>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));

pub static HASHING_TEST_BIT_EQUAL_TO_IMPLIES_SAME_BIT_HASH_TEST_U16_VTABLE: rt::Const<(
    rt::VTable<HashingTestBitEqualToImpliesSameBitHashTestVtable<u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HashingTestBitEqualToImpliesSameBitHashTestVtable::<u16> {
        destroy: HashingTestBitEqualToImpliesSameBitHashTest::<u16>::destroy,
        delete: |p0| unsafe {
            HashingTestBitEqualToImpliesSameBitHashTest::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HashingTestBitEqualToImpliesSameBitHashTest::<u16>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: PhantomData,
    },
},));
