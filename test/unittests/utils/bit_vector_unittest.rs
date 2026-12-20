// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/bit-vector-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::utils::bit_vector::{BitVector, BitVector_IteratorBase, BitVector_Iterator_, BitVector_ReverseIterator};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_3476_712_83476, __Cr_make_unique_44f6_712_a44f6, __Cr_make_unique_a403_712_8a403,
    __Cr_unique_ptr_6246_e6246, make_unique_1daf, make_unique_293c, make_unique_3f9e, make_unique_59ed,
    make_unique_7c33, make_unique_a7e0, make_unique_ae2a, make_unique_aec2, make_unique_c507, make_unique_fe00,
    unique_ptr_2a0f, unique_ptr_4c6f, unique_ptr_4f83, unique_ptr_520e, unique_ptr_6368, unique_ptr_6c05,
    unique_ptr_7659, unique_ptr_7f35, unique_ptr_b5b2, unique_ptr_bbfd, unique_ptr_f9bd, unique_ptr_fbff,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_Iterator__Iterator_, CmpHelperNE_ReverseIterator_ReverseIterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithZone, SuiteApiResolver_TestWithZone,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_SmallBitVector_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_SmallBitVector_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_SmallBitVector_Test),
    pub delete: unsafe fn(*mut BitVectorTest_SmallBitVector_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_SmallBitVector_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_SmallBitVector_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_SmallBitVector_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_SmallBitVector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_SmallBitVector_Test_VTABLE: rt::Const<
    (rt::VTable<BitVectorTest_SmallBitVector_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_SmallBitVector_Test_vtable {
        destroy: BitVectorTest_SmallBitVector_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_SmallBitVector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_SmallBitVector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_SmallBitVector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_SmallBitVector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 1)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        21,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        BitVector::Remove(&raw mut v, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 0)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        23,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        BitVector::Add(&raw mut v, 0);
        BitVector::Add(&raw mut v, 1);
        let mut w = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut w, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut w, 1);
        BitVector::Intersect(&raw mut v, &raw const w);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 0)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        29,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 1)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        30,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static BitVectorTest_SmallBitVector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_SmallBitVector_Test_test_info_() {
    *BitVectorTest_SmallBitVector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f83);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallBitVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_4f83::release({
                *t_4.p() = make_unique_fe00();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_SmallBitVector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_SmallBitVectorIterator_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_SmallBitVectorIterator_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test),
    pub delete: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_SmallBitVectorIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_SmallBitVectorIterator_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_SmallBitVectorIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_SmallBitVectorIterator_Test_vtable {
        destroy: BitVectorTest_SmallBitVectorIterator_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_SmallBitVectorIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_SmallBitVectorIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_SmallBitVectorIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_SmallBitVectorIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 64, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 27);
        BitVector::Add(&raw mut v, 30);
        BitVector::Add(&raw mut v, 31);
        BitVector::Add(&raw mut v, 33);
        let mut iter = BitVector::begin(&raw const v);
        let end = BitVector::end(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"27".as_ptr(),
                c"*iter".as_ptr(),
                &27,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"*iter".as_ptr(),
                &30,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"*iter".as_ptr(),
                &31,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"*iter".as_ptr(),
                &33,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector_IteratorBase::op_eq(
                    &raw const iter.base,
                    &raw const end.base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        53,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == end".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!BitVector_IteratorBase::op_eq(
                    &raw const iter.base,
                    &raw const end.base,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != end".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        let mut riter = BitVector::rbegin(&raw const v);
        let rend = BitVector::rend(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"33".as_ptr(),
                c"*riter".as_ptr(),
                &33,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"31".as_ptr(),
                c"*riter".as_ptr(),
                &31,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"*riter".as_ptr(),
                &30,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"27".as_ptr(),
                c"*riter".as_ptr(),
                &27,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector_IteratorBase::op_eq(
                    &raw const riter.base,
                    &raw const rend.base,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"riter == rend".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!BitVector_IteratorBase::op_eq(
                    &raw const riter.base,
                    &raw const rend.base,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, string);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        71,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"riter != rend".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
    }
}

pub static BitVectorTest_SmallBitVectorIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_SmallBitVectorIterator_Test_test_info_() {
    *BitVectorTest_SmallBitVectorIterator_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a0f);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallBitVectorIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_2a0f::release({
                *t_4.p() = make_unique_a7e0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_SmallBitVectorIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Union_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Union_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_Union_Test),
    pub delete: unsafe fn(*mut BitVectorTest_Union_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_Union_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_Union_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_Union_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_Union_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_Union_Test_VTABLE: rt::Const<(rt::VTable<BitVectorTest_Union_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTest_Union_Test_vtable {
            destroy: BitVectorTest_Union_Test::dtor,
            delete: |p0| unsafe {
                BitVectorTest_Union_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BitVectorTest_Union_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BitVectorTest_Union_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const BitVectorTest_Union_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 0);
        let mut w = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut w, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut w, 1);
        BitVector::Union(&raw mut v, &raw const w);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 0)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        80,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static BitVectorTest_Union_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_Union_Test_test_info_() {
    *BitVectorTest_Union_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9bd);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_f9bd::release({
                *t_4.p() = __Cr_make_unique_a403_712_8a403();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_Union_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_CopyFrom_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_CopyFrom_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_CopyFrom_Test),
    pub delete: unsafe fn(*mut BitVectorTest_CopyFrom_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_CopyFrom_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_CopyFrom_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_CopyFrom_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_CopyFrom_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_CopyFrom_Test_VTABLE: rt::Const<(rt::VTable<BitVectorTest_CopyFrom_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTest_CopyFrom_Test_vtable {
            destroy: BitVectorTest_CopyFrom_Test::dtor,
            delete: |p0| unsafe {
                BitVectorTest_CopyFrom_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BitVectorTest_CopyFrom_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BitVectorTest_CopyFrom_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const BitVectorTest_CopyFrom_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 0);
        let mut w = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut w, 15, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::CopyFrom(&raw mut w, &raw const v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const w, 0)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        89,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"w.Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        BitVector::Add(&raw mut w, 1);
        let mut u = rt::room!(BitVector);
        BitVector::ctor_BitVector_ref_Zone_ptr(&raw mut u, &raw const w, TestWithZone::zone(this as *mut TestWithZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const u, 0)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        92,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"u.Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const u, 1)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        93,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"u.Contains(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        BitVector::Union(&raw mut v, &raw const w);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 0)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        95,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 1)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        96,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static BitVectorTest_CopyFrom_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_CopyFrom_Test_test_info_() {
    *BitVectorTest_CopyFrom_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_520e);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyFrom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_520e::release({
                *t_4.p() = __Cr_make_unique_3476_712_83476();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_CopyFrom_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Union2_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Union2_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_Union2_Test),
    pub delete: unsafe fn(*mut BitVectorTest_Union2_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_Union2_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_Union2_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_Union2_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_Union2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_Union2_Test_VTABLE: rt::Const<(rt::VTable<BitVectorTest_Union2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTest_Union2_Test_vtable {
            destroy: BitVectorTest_Union2_Test::dtor,
            delete: |p0| unsafe {
                BitVectorTest_Union2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BitVectorTest_Union2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BitVectorTest_Union2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const BitVectorTest_Union2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 0);
        let mut w = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut w, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut w, 33);
        BitVector::Union(&raw mut v, &raw const w);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 0)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        105,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 33)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static BitVectorTest_Union2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_Union2_Test_test_info_() {
    *BitVectorTest_Union2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7659);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Union2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_7659::release({
                *t_4.p() = make_unique_aec2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_Union2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Intersect_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Intersect_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_Intersect_Test),
    pub delete: unsafe fn(*mut BitVectorTest_Intersect_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_Intersect_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_Intersect_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_Intersect_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_Intersect_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_Intersect_Test_VTABLE: rt::Const<(rt::VTable<BitVectorTest_Intersect_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTest_Intersect_Test_vtable {
            destroy: BitVectorTest_Intersect_Test::dtor,
            delete: |p0| unsafe {
                BitVectorTest_Intersect_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BitVectorTest_Intersect_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BitVectorTest_Intersect_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const BitVectorTest_Intersect_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 32);
        BitVector::Add(&raw mut v, 33);
        let mut w = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut w, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut w, 33);
        BitVector::Intersect(&raw mut v, &raw const w);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 32)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        116,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 33)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        117,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let mut r = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut r, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::CopyFrom(&raw mut r, &raw const v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const r, 32)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Contains(32)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const r, 33)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        121,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static BitVectorTest_Intersect_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_Intersect_Test_test_info_() {
    *BitVectorTest_Intersect_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5b2);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Intersect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_b5b2::release({
                *t_4.p() = make_unique_3f9e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_Intersect_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Resize_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_Resize_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_Resize_Test),
    pub delete: unsafe fn(*mut BitVectorTest_Resize_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_Resize_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_Resize_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_Resize_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_Resize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_Resize_Test_VTABLE: rt::Const<(rt::VTable<BitVectorTest_Resize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTest_Resize_Test_vtable {
            destroy: BitVectorTest_Resize_Test::dtor,
            delete: |p0| unsafe {
                BitVectorTest_Resize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BitVectorTest_Resize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BitVectorTest_Resize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = &raw const BitVectorTest_Resize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 35, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 32);
        BitVector::Add(&raw mut v, 33);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 32)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 33)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        130,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 34)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        131,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        BitVector::Resize(&raw mut v, 50, TestWithZone::zone(this as *mut TestWithZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 32)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        133,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 33)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        134,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 34)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        136,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 43)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(43)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        BitVector::Resize(&raw mut v, 300, TestWithZone::zone(this as *mut TestWithZone));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 32)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        139,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 33)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        140,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        141,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 34)),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        142,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 43)),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        143,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(43)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 243)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, string);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        144,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(243)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
    }
}

pub static BitVectorTest_Resize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_Resize_Test_test_info_() {
    *BitVectorTest_Resize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fbff);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_fbff::release({
                *t_4.p() = make_unique_293c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_Resize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_BigBitVectorIterator_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_BigBitVectorIterator_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test),
    pub delete: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_BigBitVectorIterator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_BigBitVectorIterator_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_BigBitVectorIterator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_BigBitVectorIterator_Test_vtable {
        destroy: BitVectorTest_BigBitVectorIterator_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_BigBitVectorIterator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_BigBitVectorIterator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_BigBitVectorIterator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_BigBitVectorIterator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Big BitVector with big and small entries.
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 500, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 27);
        BitVector::Add(&raw mut v, 300);
        BitVector::Add(&raw mut v, 499);
        let mut iter = BitVector::begin(&raw const v);
        let mut end = BitVector::end(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"27".as_ptr(),
                c"*iter".as_ptr(),
                &27,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"300".as_ptr(),
                c"*iter".as_ptr(),
                &300,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"499".as_ptr(),
                c"*iter".as_ptr(),
                &499,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_1cf58(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let mut riter = BitVector::rbegin(&raw const v);
        let mut rend = BitVector::rend(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"499".as_ptr(),
                c"*riter".as_ptr(),
                &499,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"300".as_ptr(),
                c"*riter".as_ptr(),
                &300,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        174,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"27".as_ptr(),
                c"*riter".as_ptr(),
                &27,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // Remove small entries, add another big one.
        BitVector::Resize(&raw mut v, 1000, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Remove(&raw mut v, 27);
        BitVector::Remove(&raw mut v, 300);
        BitVector::Add(&raw mut v, 500);
        iter = BitVector::begin(&raw const v);
        end = BitVector::end(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"499".as_ptr(),
                c"*iter".as_ptr(),
                &499,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Iterator__Iterator_(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"*iter".as_ptr(),
                &500,
                &BitVector_IteratorBase::op_deref(&raw const iter.base),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        BitVector_Iterator_::op_inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_1cf58(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        riter = BitVector::rbegin(&raw const v);
        rend = BitVector::rend(&raw const v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"500".as_ptr(),
                c"*riter".as_ptr(),
                &500,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"499".as_ptr(),
                c"*riter".as_ptr(),
                &499,
                &BitVector_IteratorBase::op_deref(&raw const riter.base),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        BitVector_ReverseIterator::op_inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ReverseIterator_ReverseIterator(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
    }
}

pub static BitVectorTest_BigBitVectorIterator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_BigBitVectorIterator_Test_test_info_() {
    *BitVectorTest_BigBitVectorIterator_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6246_e6246);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BigBitVectorIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_6246_e6246::release({
                *t_4.p() = make_unique_ae2a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_BigBitVectorIterator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveConstructorInline_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveConstructorInline_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test),
    pub delete: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_MoveConstructorInline_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_MoveConstructorInline_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_MoveConstructorInline_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_MoveConstructorInline_Test_vtable {
        destroy: BitVectorTest_MoveConstructorInline_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_MoveConstructorInline_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_MoveConstructorInline_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_MoveConstructorInline_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_MoveConstructorInline_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 30, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 12);
        BitVector::Add(&raw mut v, 29);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 12)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        209,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 29)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        210,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        211,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 28)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        212,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut a = rt::room!(BitVector);
        BitVector::ctor_BitVector_ref(&raw mut a, &raw mut v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 12)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        214,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 29)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        215,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        216,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 28)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        217,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            let mut t_33 = rt::room!(BitVector);
            BitVector::ctor_i32(&raw mut t_33, 31, TestWithZone::zone(this as *mut TestWithZone));
            BitVector::op_assign(&raw mut v, &raw mut t_33)
        };
        BitVector::Add(&raw mut v, 22);
        BitVector::Add(&raw mut v, 28);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 12)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        224,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 29)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, string);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        225,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, string);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        226,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 28)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        227,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static BitVectorTest_MoveConstructorInline_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_MoveConstructorInline_Test_test_info_() {
    *BitVectorTest_MoveConstructorInline_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c6f);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveConstructorInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                205,
            ),
            unique_ptr_4c6f::release({
                *t_4.p() = make_unique_c507();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_MoveConstructorInline_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveAssignInline_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveAssignInline_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test),
    pub delete: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_MoveAssignInline_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_MoveAssignInline_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_MoveAssignInline_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_MoveAssignInline_Test_vtable {
        destroy: BitVectorTest_MoveAssignInline_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_MoveAssignInline_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_MoveAssignInline_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_MoveAssignInline_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_MoveAssignInline_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 30, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 12);
        BitVector::Add(&raw mut v, 29);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 12)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        234,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 29)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        235,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        236,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 28)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        237,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut a = rt::room!(BitVector);
        BitVector::ctor(&raw mut a);
        BitVector::op_assign(&raw mut a, &raw mut v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 12)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        240,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 29)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        241,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        242,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 28)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            let mut t_33 = rt::room!(BitVector);
            BitVector::ctor_i32(&raw mut t_33, 31, TestWithZone::zone(this as *mut TestWithZone));
            BitVector::op_assign(&raw mut v, &raw mut t_33)
        };
        BitVector::Add(&raw mut v, 22);
        BitVector::Add(&raw mut v, 28);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 12)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        250,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 29)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, string);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        251,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, string);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        252,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 28)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        253,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static BitVectorTest_MoveAssignInline_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_MoveAssignInline_Test_test_info_() {
    *BitVectorTest_MoveAssignInline_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c05);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveAssignInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_6c05::release({
                *t_4.p() = make_unique_1daf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_MoveAssignInline_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveConstructorLarge_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveConstructorLarge_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test),
    pub delete: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_MoveConstructorLarge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_MoveConstructorLarge_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_MoveConstructorLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_MoveConstructorLarge_Test_vtable {
        destroy: BitVectorTest_MoveConstructorLarge_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_MoveConstructorLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_MoveConstructorLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_MoveConstructorLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_MoveConstructorLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 200, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 31);
        BitVector::Add(&raw mut v, 133);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 31)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 133)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        261,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        262,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 134)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        263,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut a = rt::room!(BitVector);
        BitVector::ctor_BitVector_ref(&raw mut a, &raw mut v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 31)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        265,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 133)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        266,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        267,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 134)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        268,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            let mut t_33 = rt::room!(BitVector);
            BitVector::ctor_i32(&raw mut t_33, 205, TestWithZone::zone(this as *mut TestWithZone));
            BitVector::op_assign(&raw mut v, &raw mut t_33)
        };
        BitVector::Add(&raw mut v, 22);
        BitVector::Add(&raw mut v, 134);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 31)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        275,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 133)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, string);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        276,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, string);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        277,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 134)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        278,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static BitVectorTest_MoveConstructorLarge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_MoveConstructorLarge_Test_test_info_() {
    *BitVectorTest_MoveConstructorLarge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6368);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveConstructorLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_6368::release({
                *t_4.p() = make_unique_59ed();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_MoveConstructorLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveAssignLarge_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_MoveAssignLarge_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test),
    pub delete: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test),
    pub Setup: unsafe fn(*mut BitVectorTest_MoveAssignLarge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_MoveAssignLarge_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_MoveAssignLarge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_MoveAssignLarge_Test_vtable {
        destroy: BitVectorTest_MoveAssignLarge_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_MoveAssignLarge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_MoveAssignLarge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_MoveAssignLarge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_MoveAssignLarge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(BitVector);
        BitVector::ctor_i32(&raw mut v, 200, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::Add(&raw mut v, 31);
        BitVector::Add(&raw mut v, 133);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 31)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        285,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 133)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        286,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 22)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        287,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const v, 134)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        288,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let mut a = rt::room!(BitVector);
        BitVector::ctor(&raw mut a);
        BitVector::op_assign(&raw mut a, &raw mut v);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 31)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        291,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 133)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        292,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        293,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 134)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        294,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            let mut t_33 = rt::room!(BitVector);
            BitVector::ctor_i32(&raw mut t_33, 205, TestWithZone::zone(this as *mut TestWithZone));
            BitVector::op_assign(&raw mut v, &raw mut t_33)
        };
        BitVector::Add(&raw mut v, 22);
        BitVector::Add(&raw mut v, 134);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 31)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, string);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        301,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 133)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, string);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        302,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 22)),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, string);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        303,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(&raw const a, 134)),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, string);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size_: 49,
                        },
                        304,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static BitVectorTest_MoveAssignLarge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_MoveAssignLarge_Test_test_info_() {
    *BitVectorTest_MoveAssignLarge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbfd);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveAssignLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    281,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            unique_ptr_bbfd::release({
                *t_4.p() = make_unique_7c33();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_MoveAssignLarge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_BoundedAddRemoveAndCopyFrom_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_vtable {
    pub destroy: unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test),
    pub delete: unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test),
    pub SetUp: unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test),
    pub TearDown: unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test),
    pub TestBody: unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test),
    pub Setup:
        unsafe fn(*mut BitVectorTest_BoundedAddRemoveAndCopyFrom_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_VTABLE: rt::Const<(
    rt::VTable<BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_vtable {
        destroy: BitVectorTest_BoundedAddRemoveAndCopyFrom_Test::dtor,
        delete: |p0| unsafe {
            BitVectorTest_BoundedAddRemoveAndCopyFrom_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BitVectorTest_BoundedAddRemoveAndCopyFrom_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BitVectorTest_BoundedAddRemoveAndCopyFrom_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kLength: i32 = 250;
        {
            rt::large!(t_1, [i32; 11]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 7;
            *(t_1 as *mut i32).add(3) = 31;
            *(t_1 as *mut i32).add(4) = 32;
            *(t_1 as *mut i32).add(5) = 63;
            *(t_1 as *mut i32).add(6) = 64;
            *(t_1 as *mut i32).add(7) = 65;
            *(t_1 as *mut i32).add(8) = 127;
            *(t_1 as *mut i32).add(9) = 128;
            *(t_1 as *mut i32).add(10) = 190;
            let range_1 = initializer_list_i32 { __begin_: t_1 as *const i32, __size_: 11 };
            for start in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::large!(t_2, [i32; 12]);
                    *(t_2 as *mut i32) = 0;
                    *(t_2 as *mut i32).add(1) = 1;
                    *(t_2 as *mut i32).add(2) = 2;
                    *(t_2 as *mut i32).add(3) = 5;
                    *(t_2 as *mut i32).add(4) = 31;
                    *(t_2 as *mut i32).add(5) = 32;
                    *(t_2 as *mut i32).add(6) = 33;
                    *(t_2 as *mut i32).add(7) = 63;
                    *(t_2 as *mut i32).add(8) = 64;
                    *(t_2 as *mut i32).add(9) = 65;
                    *(t_2 as *mut i32).add(10) = 128;
                    *(t_2 as *mut i32).add(11) = 135;
                    let range_2 = initializer_list_i32 { __begin_: t_2 as *const i32, __size_: 12 };
                    for count in rt::values(range_2.begin(), range_2.end()) {
                        if start.wrapping_add(count) > kLength {
                            continue;
                        }
                        let mut added = rt::room!(BitVector);
                        BitVector::ctor_i32(&raw mut added, kLength, TestWithZone::zone(this as *mut TestWithZone));
                        BitVector::Add_i32(&raw mut added, start, count);
                        for i in 0..kLength {
                            let expected: bool = i >= start && i < start.wrapping_add(count);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_bool_bool(
                                    &raw mut gtest_ar,
                                    c"expected".as_ptr(),
                                    c"added.Contains(i)".as_ptr(),
                                    &raw const expected,
                                    &BitVector::Contains(&raw const added, i),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_3, Message);
                                        rt::temp!(t_5, AssertHelper);
                                        Message::ctor(t_3.p());
                                        let a_4 = t_3.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_5.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                            317,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_5.live(), a_4);
                                    }
                                }
                            }
                        }
                        let mut removed = rt::room!(BitVector);
                        BitVector::ctor_i32(&raw mut removed, kLength, TestWithZone::zone(this as *mut TestWithZone));
                        BitVector::AddAll(&raw mut removed);
                        BitVector::Remove_i32(&raw mut removed, start, count);
                        for i in 0..kLength {
                            let expected: bool = i < start || i >= start.wrapping_add(count);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_bool_bool(
                                    &raw mut gtest_ar,
                                    c"expected".as_ptr(),
                                    c"removed.Contains(i)".as_ptr(),
                                    &raw const expected,
                                    &BitVector::Contains(&raw const removed, i),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_6, Message);
                                        rt::temp!(t_8, AssertHelper);
                                        Message::ctor(t_6.p());
                                        let a_7 = t_6.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_8.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                            325,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_8.live(), a_7);
                                    }
                                }
                            }
                        }
                        let mut src = rt::room!(BitVector);
                        BitVector::ctor_i32(&raw mut src, kLength, TestWithZone::zone(this as *mut TestWithZone));
                        for i in 0..kLength {
                            if i.wrapping_mul(7).wrapping_add(3) % 5 < 2 {
                                BitVector::Add(&raw mut src, i);
                            }
                        }
                        let mut dst_ones = rt::room!(BitVector);
                        BitVector::ctor_i32(&raw mut dst_ones, kLength, TestWithZone::zone(this as *mut TestWithZone));
                        BitVector::AddAll(&raw mut dst_ones);
                        BitVector::CopyFrom_i32(&raw mut dst_ones, &raw const src, start, count);
                        let mut dst_zeros = rt::room!(BitVector);
                        BitVector::ctor_i32(&raw mut dst_zeros, kLength, TestWithZone::zone(this as *mut TestWithZone));
                        BitVector::CopyFrom_i32(&raw mut dst_zeros, &raw const src, start, count);
                        for i in 0..kLength {
                            if i >= start && i < start.wrapping_add(count) {
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::Compare_bool_bool(
                                        &raw mut gtest_ar,
                                        c"src.Contains(i)".as_ptr(),
                                        c"dst_ones.Contains(i)".as_ptr(),
                                        &BitVector::Contains(&raw const src, i),
                                        &BitVector::Contains(&raw const dst_ones, i),
                                    );
                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_9, Message);
                                            rt::temp!(t_11, AssertHelper);
                                            Message::ctor(t_9.p());
                                            let a_10 = t_9.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_11.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                                342,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_11.live(), a_10);
                                        }
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::Compare_bool_bool(
                                        &raw mut gtest_ar,
                                        c"src.Contains(i)".as_ptr(),
                                        c"dst_zeros.Contains(i)".as_ptr(),
                                        &BitVector::Contains(&raw const src, i),
                                        &BitVector::Contains(&raw const dst_zeros, i),
                                    );
                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_12, Message);
                                            rt::temp!(t_14, AssertHelper);
                                            Message::ctor(t_12.p());
                                            let a_13 = t_12.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_14.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                                343,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_14.live(), a_13);
                                        }
                                    }
                                }
                            } else {
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(BitVector::Contains(
                                            &raw const dst_ones,
                                            i,
                                        )),
                                        expected_result: true,
                                    };
                                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_15, Message);
                                            rt::temp!(t_18, string);
                                            rt::temp!(t_17, AssertHelper);
                                            Message::ctor(t_15.p());
                                            let a_16 = t_15.live() as *const Message;
                                            AssertHelper::ctor_string_view(
                                                t_17.p(),
                                                TestPartResult::kNonFatalFailure,
                                                string_view {
                                                    __data_: c"../../test/unittests/utils/bit-vector-unittest.cc"
                                                        .as_ptr(),
                                                    __size_: 49,
                                                },
                                                345,
                                                string::to_string_view({
                                                    GetBoolAssertionFailureMessage(
                                                        t_18.p(),
                                                        &raw const gtest_are_.assertion_result,
                                                        c"dst_ones.Contains(i)".as_ptr(),
                                                        c"false".as_ptr(),
                                                        c"true".as_ptr(),
                                                    );
                                                    t_18.live()
                                                }),
                                            );
                                            AssertHelper::op_assign(t_17.live(), a_16);
                                        }
                                    }
                                }
                                {
                                    let mut gtest_are_ = AssertionResultExpectation {
                                        assertion_result: AssertionResult::new_bool_0(BitVector::Contains(
                                            &raw const dst_zeros,
                                            i,
                                        )),
                                        expected_result: false,
                                    };
                                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                        {
                                            rt::temp!(t_19, Message);
                                            rt::temp!(t_22, string);
                                            rt::temp!(t_21, AssertHelper);
                                            Message::ctor(t_19.p());
                                            let a_20 = t_19.live() as *const Message;
                                            AssertHelper::ctor_string_view(
                                                t_21.p(),
                                                TestPartResult::kNonFatalFailure,
                                                string_view {
                                                    __data_: c"../../test/unittests/utils/bit-vector-unittest.cc"
                                                        .as_ptr(),
                                                    __size_: 49,
                                                },
                                                346,
                                                string::to_string_view({
                                                    GetBoolAssertionFailureMessage(
                                                        t_22.p(),
                                                        &raw const gtest_are_.assertion_result,
                                                        c"dst_zeros.Contains(i)".as_ptr(),
                                                        c"true".as_ptr(),
                                                        c"false".as_ptr(),
                                                    );
                                                    t_22.live()
                                                }),
                                            );
                                            AssertHelper::op_assign(t_21.live(), a_20);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_test_info_() {
    *BitVectorTest_BoundedAddRemoveAndCopyFrom_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7f35);
        string::ctor_0(t_1.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BoundedAddRemoveAndCopyFrom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_7f35::release({
                *t_4.p() = __Cr_make_unique_44f6_712_a44f6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTest_BoundedAddRemoveAndCopyFrom_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}
