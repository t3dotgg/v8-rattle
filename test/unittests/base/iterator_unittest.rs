// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/iterator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_9213_29213, __Cr_unique_ptr_ed17_0ed17, make_unique_T_712, unique_ptr_0ebb, unique_ptr_69f6,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::deque::{__Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_i32_i32_ptr_4e4a};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::test_::unittests::copies::lib::__algorithm::count::count_7b96;
use crate::test_::unittests::copies::lib::__algorithm::find::find_i32_ptr_i32;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test),
    pub delete: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test),
    pub SetUp: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test),
    pub TearDown: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test),
    pub TestBody: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test),
    pub Setup: unsafe fn(*mut IteratorTest_IteratorRangeEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorTest_IteratorRangeEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorTest_IteratorRangeEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTest_IteratorRangeEmpty_Test_vtable {
        destroy: IteratorTest_IteratorRangeEmpty_Test::dtor,
        delete: |p0| unsafe {
            IteratorTest_IteratorRangeEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorTest_IteratorRangeEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorTest_IteratorRangeEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IteratorTest_IteratorRangeEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = iterator_range::<*mut i8>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r.begin()".as_ptr(),
                c"r.end()".as_ptr(),
                &r.base_begin_const_9c209(),
                &r.base_end_const_3780d(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r.end()".as_ptr(),
                c"r.cend()".as_ptr(),
                &r.base_end_const_3780d(),
                &r.base_cend_const_67a27(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r.begin()".as_ptr(),
                c"r.cbegin()".as_ptr(),
                &r.base_begin_const_9c209(),
                &r.base_cbegin_const_e53cf(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r.base_empty_const_5835f()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        19,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"r.size()".as_ptr(),
                &0,
                &r.base_size_const_87d69(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static IteratorTest_IteratorRangeEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorTest_IteratorRangeEmpty_Test_test_info_() {
    *IteratorTest_IteratorRangeEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9213_29213);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorRangeEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                14,
            ),
            __Cr_unique_ptr_9213_29213::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IteratorTest_IteratorRangeEmpty_Test>>(TestFactoryImpl::<
                        IteratorTest_IteratorRangeEmpty_Test,
                    >::internal_new_9647f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTest_IteratorRangeEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeArray_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeArray_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test),
    pub delete: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test),
    pub SetUp: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test),
    pub TearDown: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test),
    pub TestBody: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test),
    pub Setup: unsafe fn(*mut IteratorTest_IteratorRangeArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorTest_IteratorRangeArray_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorTest_IteratorRangeArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTest_IteratorRangeArray_Test_vtable {
        destroy: IteratorTest_IteratorRangeArray_Test::dtor,
        delete: |p0| unsafe {
            IteratorTest_IteratorRangeArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorTest_IteratorRangeArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorTest_IteratorRangeArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IteratorTest_IteratorRangeArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut array: [i32; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut r1 = iterator_range::<*mut i32>::new_T(&raw mut array[0], (&raw mut array as *mut i32).add(10));
        for i in rt::values(r1.base_begin_const_9c209(), r1.base_end_const_3780d()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"array[i]".as_ptr(),
                    c"i".as_ptr(),
                    (&raw mut array as *mut i32).offset(i as isize),
                    &raw const i,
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
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"10".as_ptr(),
                c"r1.size()".as_ptr(),
                &10,
                &r1.base_size_const_87d69(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r1.base_empty_const_5835f()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const array) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"r1[i]".as_ptr(),
                    c"array[i]".as_ptr(),
                    iterator_range::<*mut i32>::op_index(&raw mut r1, i as isize),
                    (&raw mut array as *mut i32).add(i),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            32,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let r2 = iterator_range::<*mut i32>::new_T(&raw mut array[0], &raw mut array[0]);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"r2.size()".as_ptr(),
                &0,
                &r2.base_size_const_87d69(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(r2.base_empty_const_5835f()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.empty()".as_ptr(),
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
        for i in rt::values_in(&raw const array) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<i32>(
                    &raw mut gtest_ar,
                    c"r2.end()".as_ptr(),
                    c"std::find(r2.begin(), r2.end(), i)".as_ptr(),
                    &r2.base_end_const_3780d(),
                    &find_i32_ptr_i32(r2.base_begin_const_9c209(), r2.base_end_const_3780d(), i),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
        }
    }
}

pub static IteratorTest_IteratorRangeArray_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorTest_IteratorRangeArray_Test_test_info_() {
    *IteratorTest_IteratorRangeArray_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0ebb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorRangeArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_0ebb::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IteratorTest_IteratorRangeArray_Test>>(TestFactoryImpl::<
                        IteratorTest_IteratorRangeArray_Test,
                    >::internal_new_f12f8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTest_IteratorRangeArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeDeque_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorRangeDeque_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test),
    pub delete: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test),
    pub SetUp: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test),
    pub TearDown: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test),
    pub TestBody: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test),
    pub Setup: unsafe fn(*mut IteratorTest_IteratorRangeDeque_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorTest_IteratorRangeDeque_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorTest_IteratorRangeDeque_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTest_IteratorRangeDeque_Test_vtable {
        destroy: IteratorTest_IteratorRangeDeque_Test::dtor,
        delete: |p0| unsafe {
            IteratorTest_IteratorRangeDeque_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorTest_IteratorRangeDeque_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorTest_IteratorRangeDeque_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IteratorTest_IteratorRangeDeque_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut c = __Cr_deque_04573::<i32>::new();
        let _c = rt::guard(&raw mut c);
        __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(&raw mut c, &mut 1);
        __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(&raw mut c, &mut 2);
        __Cr_deque_04573::<i32>::__Cr_push_back_T_c3cdb::<128>(&raw mut c, &mut 2);
        let r = iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::new_T(
            __Cr_deque_04573::<i32>::__Cr_begin_a401d::<128>(&raw mut c),
            __Cr_deque_04573::<i32>::__Cr_end_062c3::<128>(&raw mut c),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"r.size()".as_ptr(),
                &3,
                &iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_size_const_a3fd7(&raw const r),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_empty_const_3096b(&raw const r),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_4611b::<i32>(
                    __Cr_deque_04573::<i32>::__Cr_begin_a401d::<128>(&raw mut c),
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_begin_const_1eae7(&raw const r),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"c.begin() == r.begin()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_4611b::<i32>(
                    __Cr_deque_04573::<i32>::__Cr_end_062c3::<128>(&raw mut c),
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_end_const_5cd47(&raw const r),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"c.end() == r.end()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"std::count(r.begin(), r.end(), 0)".as_ptr(),
                &0,
                &count_7b96(
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_begin_const_1eae7(&raw const r),
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_end_const_5cd47(&raw const r),
                    &0,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(r.begin(), r.end(), 1)".as_ptr(),
                &1,
                &count_7b96(
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_begin_const_1eae7(&raw const r),
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_end_const_5cd47(&raw const r),
                    &1,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"std::count(r.begin(), r.end(), 2)".as_ptr(),
                &2,
                &count_7b96(
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_begin_const_1eae7(&raw const r),
                    iterator_range::<__deque_iterator_i32_i32_ptr_4e4a>::base_end_const_5cd47(&raw const r),
                    &2,
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static IteratorTest_IteratorRangeDeque_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorTest_IteratorRangeDeque_Test_test_info_() {
    *IteratorTest_IteratorRangeDeque_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorRangeDeque".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_69f6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IteratorTest_IteratorRangeDeque_Test>>(TestFactoryImpl::<
                        IteratorTest_IteratorRangeDeque_Test,
                    >::internal_new_cc07e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTest_IteratorRangeDeque_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorTypeDeduction_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTest_IteratorTypeDeduction_Test_vtable {
    pub destroy: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test),
    pub delete: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test),
    pub SetUp: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test),
    pub TearDown: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test),
    pub TestBody: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test),
    pub Setup: unsafe fn(*mut IteratorTest_IteratorTypeDeduction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IteratorTest_IteratorTypeDeduction_Test_VTABLE: rt::Const<(
    rt::VTable<IteratorTest_IteratorTypeDeduction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTest_IteratorTypeDeduction_Test_vtable {
        destroy: IteratorTest_IteratorTypeDeduction_Test::dtor,
        delete: |p0| unsafe {
            IteratorTest_IteratorTypeDeduction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IteratorTest_IteratorTypeDeduction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IteratorTest_IteratorTypeDeduction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IteratorTest_IteratorTypeDeduction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r = iterator_range::<*mut i8>::new();
        let r2 = make_iterator_range::<*mut i8>(r.base_begin_const_9c209(), r.base_end_const_3780d());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r2.begin()".as_ptr(),
                c"r.begin()".as_ptr(),
                &r2.base_begin_const_9c209(),
                &r.base_begin_const_9c209(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r2.end()".as_ptr(),
                c"r2.end()".as_ptr(),
                &r2.base_end_const_3780d(),
                &r2.base_end_const_3780d(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let I = r.base_begin_const_9c209();
        let E = r.base_end_const_3780d();
        // Check that this compiles and does the correct thing even if the iterators
        // are lvalues:
        let r3 = make_iterator_range::<*mut i8>(I, E);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(true),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(std::is_same_v<decltype(r2), decltype(r3)>)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r3.begin()".as_ptr(),
                c"r.begin()".as_ptr(),
                &r3.base_begin_const_9c209(),
                &r.base_begin_const_9c209(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr(
                &raw mut gtest_ar,
                c"r3.end()".as_ptr(),
                c"r2.end()".as_ptr(),
                &r3.base_end_const_3780d(),
                &r2.base_end_const_3780d(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static IteratorTest_IteratorTypeDeduction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IteratorTest_IteratorTypeDeduction_Test_test_info_() {
    *IteratorTest_IteratorTypeDeduction_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_ed17_0ed17);
            <basic_string<i8>>::ctor_0(t_1.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IteratorTypeDeduction".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        58,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                    58,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                    58,
                ),
                __Cr_unique_ptr_ed17_0ed17::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IteratorTest_IteratorTypeDeduction_Test>>(
                        TestFactoryImpl::<IteratorTest_IteratorTypeDeduction_Test>::internal_new_a5fbf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IteratorTest_IteratorTypeDeduction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
