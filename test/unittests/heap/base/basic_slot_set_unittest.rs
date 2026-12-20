// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/basic-slot-set-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_554c_d554c, __Cr_unique_ptr_5f30_b5f30, __Cr_unique_ptr_d776_6a99087003dcd776, make_unique_T_712,
    unique_ptr_3f75, unique_ptr_4770, unique_ptr_b564,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::base::basic_slot_set::{
    BasicSlotSet, BasicSlotSet_EmptyBucketMode, FREE_EMPTY_BUCKETS, KEEP_EMPTY_BUCKETS, KEEP_SLOT, REMOVE_SLOT,
    SlotCallbackResult,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

pub const kTestGranularity: usize = size_of::<*mut rt::c_void>();

pub const kTestPageSize: usize = 1 << 17;

pub const kBucketsTestPage: usize = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_InsertAndLookup1_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_InsertAndLookup1_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_InsertAndLookup1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_InsertAndLookup1_Test_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSet_InsertAndLookup1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSet_InsertAndLookup1_Test_vtable {
        destroy: BasicSlotSet_InsertAndLookup1_Test::dtor,
        delete: |p0| unsafe {
            BasicSlotSet_InsertAndLookup1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicSlotSet_InsertAndLookup1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicSlotSet_InsertAndLookup1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_InsertAndLookup1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        let mut i: usize = 0;
        while i < kTestPageSize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                __size_: 57,
                                _of: std::marker::PhantomData,
                            },
                            24,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set->Lookup(i)".as_ptr(),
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
            i = i.wrapping_add(kTestGranularity);
        }
        let mut i: usize = 0;
        while i < kTestPageSize {
            BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i);
            i = i.wrapping_add(kTestGranularity);
        }
        let mut i: usize = 0;
        while i < kTestPageSize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                __size_: 57,
                                _of: std::marker::PhantomData,
                            },
                            30,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"set->Lookup(i)".as_ptr(),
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
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_InsertAndLookup1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_InsertAndLookup1_Test_test_info_() {
    *BasicSlotSet_InsertAndLookup1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b564);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertAndLookup1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_b564::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicSlotSet_InsertAndLookup1_Test>>(TestFactoryImpl::<
                    BasicSlotSet_InsertAndLookup1_Test,
                >::internal_new_24329(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_InsertAndLookup1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_InsertAndLookup2_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_InsertAndLookup2_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_InsertAndLookup2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_InsertAndLookup2_Test_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSet_InsertAndLookup2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSet_InsertAndLookup2_Test_vtable {
        destroy: BasicSlotSet_InsertAndLookup2_Test::dtor,
        delete: |p0| unsafe {
            BasicSlotSet_InsertAndLookup2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicSlotSet_InsertAndLookup2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicSlotSet_InsertAndLookup2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_InsertAndLookup2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 7 == 0 {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i);
            }
            i = i.wrapping_add(kTestGranularity);
        }
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 7 == 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                44,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                46,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_InsertAndLookup2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_InsertAndLookup2_Test_test_info_() {
    *BasicSlotSet_InsertAndLookup2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f75);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertAndLookup2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_3f75::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicSlotSet_InsertAndLookup2_Test>>(TestFactoryImpl::<
                    BasicSlotSet_InsertAndLookup2_Test,
                >::internal_new_01047(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_InsertAndLookup2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Iterate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Iterate_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_Iterate_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_Iterate_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_Iterate_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_Iterate_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_Iterate_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_Iterate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_Iterate_Test_VTABLE: rt::Const<(rt::VTable<BasicSlotSet_Iterate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSet_Iterate_Test_vtable {
            destroy: BasicSlotSet_Iterate_Test::dtor,
            delete: |p0| unsafe {
                BasicSlotSet_Iterate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BasicSlotSet_Iterate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BasicSlotSet_Iterate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_Iterate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 7 == 0 {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i);
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_1927e(
            set,
            0,
            0,
            kBucketsTestPage,
            BasicSlotSet_Iterate_Test_TestBody_Lambda { _empty: 0 },
            KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 21 == 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                74,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                76,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_Iterate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_Iterate_Test_test_info_() {
    *BasicSlotSet_Iterate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5f30_b5f30);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    52,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                52,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                52,
            ),
            __Cr_unique_ptr_5f30_b5f30::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicSlotSet_Iterate_Test>>(TestFactoryImpl::<
                    BasicSlotSet_Iterate_Test,
                >::internal_new_dd64d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_Iterate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Iterate_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl BasicSlotSet_Iterate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        if slot % 3 == 0 { KEEP_SLOT } else { REMOVE_SLOT }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_IterateFromHalfway_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_IterateFromHalfway_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_IterateFromHalfway_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_IterateFromHalfway_Test_VTABLE: rt::Const<(
    rt::VTable<BasicSlotSet_IterateFromHalfway_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicSlotSet_IterateFromHalfway_Test_vtable {
        destroy: BasicSlotSet_IterateFromHalfway_Test::dtor,
        delete: |p0| unsafe {
            BasicSlotSet_IterateFromHalfway_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicSlotSet_IterateFromHalfway_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicSlotSet_IterateFromHalfway_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_IterateFromHalfway_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 7 == 0 {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i);
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::base_Iterate_0_Lambda_usize_usize_usize_Lambda_EmptyBucketMode_266_d5067(
            set,
            0,
            kBucketsTestPage / 2,
            kBucketsTestPage,
            BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda { _empty: 0 },
            KEEP_EMPTY_BUCKETS,
        );
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i < kTestPageSize / 2 && i % 7 == 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                105,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else if i >= kTestPageSize / 2 && i % 21 == 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                107,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: false,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_12, basic_string<i8>);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                109,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_12.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_IterateFromHalfway_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_IterateFromHalfway_Test_test_info_() {
    *BasicSlotSet_IterateFromHalfway_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d776_6a99087003dcd776);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterateFromHalfway".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                83,
            ),
            __Cr_unique_ptr_d776_6a99087003dcd776::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<BasicSlotSet_IterateFromHalfway_Test>>(TestFactoryImpl::<
                        BasicSlotSet_IterateFromHalfway_Test,
                    >::internal_new_ec02d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_IterateFromHalfway_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl BasicSlotSet_IterateFromHalfway_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: usize) -> SlotCallbackResult {
        if slot % 3 == 0 { KEEP_SLOT } else { REMOVE_SLOT }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Remove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_Remove_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_Remove_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_Remove_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_Remove_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_Remove_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_Remove_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_Remove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_Remove_Test_VTABLE: rt::Const<(rt::VTable<BasicSlotSet_Remove_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSet_Remove_Test_vtable {
            destroy: BasicSlotSet_Remove_Test::dtor,
            delete: |p0| unsafe {
                BasicSlotSet_Remove_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BasicSlotSet_Remove_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BasicSlotSet_Remove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_Remove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 7 == 0 {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i);
            }
            i = i.wrapping_add(kTestGranularity);
        }
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 3 != 0 {
                BasicSlotSet::<8>::Remove(set, i);
            }
            i = i.wrapping_add(kTestGranularity);
        }
        let mut i: usize = 0;
        while i < kTestPageSize {
            if i % 21 == 0 {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_4, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                133,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            } else {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                135,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_8.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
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
            }
            i = i.wrapping_add(kTestGranularity);
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_Remove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_Remove_Test_test_info_() {
    *BasicSlotSet_Remove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_554c_d554c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                116,
            ),
            __Cr_unique_ptr_554c_d554c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicSlotSet_Remove_Test>>(TestFactoryImpl::<
                    BasicSlotSet_Remove_Test,
                >::internal_new_30f87(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_Remove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn CheckRemoveRangeOn(start: u32, end: u32) {
    let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
    let first = if start == 0 { 0usize } else { (start as usize).wrapping_sub(kTestGranularity) } as u32;
    let last =
        if end as usize == kTestPageSize { (end as usize).wrapping_sub(kTestGranularity) } else { end as usize } as u32;
    {
        let mut t_1 = rt::room!([BasicSlotSet_EmptyBucketMode; 2]);
        *(&raw mut t_1 as *mut BasicSlotSet_EmptyBucketMode) = FREE_EMPTY_BUCKETS;
        *(&raw mut t_1 as *mut BasicSlotSet_EmptyBucketMode).add(1) = KEEP_EMPTY_BUCKETS;
        let range_1 =
            initializer_list::<u32> { __begin_: &raw mut t_1 as *const BasicSlotSet_EmptyBucketMode, __size_: 2 };
        for mode in rt::values(range_1.begin(), range_1.end()) {
            let mut i = first;
            while i <= last {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(set, i as usize);
                i = i.wrapping_add(kTestGranularity as u32);
            }
            BasicSlotSet::<8>::RemoveRange::<
                { BasicSlotSet::<8>::base_kBitsPerBucket_bb7c5 },
                { BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca },
            >(set, start as usize, end as usize, kBucketsTestPage, mode);
            if first != start {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, first as usize)),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(first)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
            }
            if last == end {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, last as usize)),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                157,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(last)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
            }
            let mut i = start as usize;
            while i < end as usize {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i)),
                        expected_result: false,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                                    __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                160,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_13.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"set->Lookup(i)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_13.live()
                                }),
                            );
                            AssertHelper::op_assign(t_12.live(), a_11);
                        }
                    }
                }
                i = i.wrapping_add(kTestGranularity);
            }
        }
    }
    BasicSlotSet::<8>::Delete(set);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_RemoveRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicSlotSet_RemoveRange_Test_vtable {
    pub destroy: unsafe fn(*mut BasicSlotSet_RemoveRange_Test),
    pub delete: unsafe fn(*mut BasicSlotSet_RemoveRange_Test),
    pub SetUp: unsafe fn(*mut BasicSlotSet_RemoveRange_Test),
    pub TearDown: unsafe fn(*mut BasicSlotSet_RemoveRange_Test),
    pub TestBody: unsafe fn(*mut BasicSlotSet_RemoveRange_Test),
    pub Setup: unsafe fn(*mut BasicSlotSet_RemoveRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicSlotSet_RemoveRange_Test_VTABLE: rt::Const<(rt::VTable<BasicSlotSet_RemoveRange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicSlotSet_RemoveRange_Test_vtable {
            destroy: BasicSlotSet_RemoveRange_Test::dtor,
            delete: |p0| unsafe {
                BasicSlotSet_RemoveRange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BasicSlotSet_RemoveRange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BasicSlotSet_RemoveRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BasicSlotSet_RemoveRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckRemoveRangeOn(0, kTestPageSize as u32);
        CheckRemoveRangeOn((1 * kTestGranularity) as u32, (1023 * kTestGranularity) as u32);
        let mut start: u32 = 0;
        while start <= 32 {
            CheckRemoveRangeOn(
                start.wrapping_mul(kTestGranularity as u32),
                start.wrapping_add(1).wrapping_mul(kTestGranularity as u32),
            );
            CheckRemoveRangeOn(
                start.wrapping_mul(kTestGranularity as u32),
                start.wrapping_add(2).wrapping_mul(kTestGranularity as u32),
            );
            for i in 0..size_of::<[u32; 7]>() / size_of::<u32>() {
                let mut k: i32 = -3;
                while k <= 3 {
                    let end = (*(BasicSlotSet_RemoveRange_Test_TestBody_kEnds.p() as *const u32).add(i))
                        .wrapping_add(k as u32);
                    if start < end {
                        CheckRemoveRangeOn(
                            start.wrapping_mul(kTestGranularity as u32),
                            end.wrapping_mul(kTestGranularity as u32),
                        );
                    }
                    k = k.wrapping_add(1);
                }
            }
            start = start.wrapping_add(1);
        }
        let set = BasicSlotSet::<8>::Allocate(kBucketsTestPage);
        {
            let mut t_1 = rt::room!([BasicSlotSet_EmptyBucketMode; 2]);
            *(&raw mut t_1 as *mut BasicSlotSet_EmptyBucketMode) = FREE_EMPTY_BUCKETS;
            *(&raw mut t_1 as *mut BasicSlotSet_EmptyBucketMode).add(1) = KEEP_EMPTY_BUCKETS;
            let range_1 =
                initializer_list::<u32> { __begin_: &raw mut t_1 as *const BasicSlotSet_EmptyBucketMode, __size_: 2 };
            for mode in rt::values(range_1.begin(), range_1.end()) {
                BasicSlotSet::<8>::Insert::<{ BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca }>(
                    set,
                    kTestPageSize / 2,
                );
                BasicSlotSet::<8>::RemoveRange::<
                    { BasicSlotSet::<8>::base_kBitsPerBucket_bb7c5 },
                    { BasicSlotSet::<8>::base_kBitsPerBucketLog2_1c6ca },
                >(set, 0, kTestPageSize, kBucketsTestPage, mode);
                let mut i: u32 = 0;
                while (i as usize) < kTestPageSize {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(BasicSlotSet::<8>::Lookup(set, i as usize)),
                            expected_result: false,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_5, basic_string<i8>);
                                rt::temp!(t_4, AssertHelper);
                                Message::ctor(t_2.p());
                                let a_3 = t_2.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_4.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                                        __size_: 57,
                                        _of: std::marker::PhantomData,
                                    },
                                    191,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_5.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"set->Lookup(i)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_5.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_4.live(), a_3);
                            }
                        }
                    }
                    i = i.wrapping_add(kTestGranularity as u32);
                }
            }
        }
        BasicSlotSet::<8>::Delete(set);
    }
}

pub static BasicSlotSet_RemoveRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicSlotSet_RemoveRange_Test_test_info_() {
    *BasicSlotSet_RemoveRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4770);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicSlotSet".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/basic-slot-set-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_4770::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicSlotSet_RemoveRange_Test>>(TestFactoryImpl::<
                    BasicSlotSet_RemoveRange_Test,
                >::internal_new_37b6c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicSlotSet_RemoveRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static BasicSlotSet_RemoveRange_Test_TestBody_kEnds: rt::Const<[u32; 7]> =
    rt::Const::new([32, 64, 100, 128, 1024, 1500, 2048]);
