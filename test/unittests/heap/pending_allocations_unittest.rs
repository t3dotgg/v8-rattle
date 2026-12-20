// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/pending-allocations-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_c3f5};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::pending_allocations::{YoungPendingAllocations, YoungPendingAllocations_Snapshot};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternals;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_vtable {
    pub destroy: unsafe fn(*mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test),
    pub delete: unsafe fn(*mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test),
    pub SetUp: unsafe fn(*mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test),
    pub TearDown: unsafe fn(*mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test),
    pub TestBody: unsafe fn(*mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test),
    pub Setup: unsafe fn(
        *mut YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_VTABLE: rt::Const<(
    rt::VTable<YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_vtable {
        destroy: YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test::dtor,
        delete: |p0| unsafe {
            YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        rt::local!(young, YoungPendingAllocations);
        YoungPendingAllocations::ctor(young, TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let _young = rt::guard(young);
        let mut snap = YoungPendingAllocations_Snapshot::new();
        YoungPendingAllocations::UpdateSnapshotIfOutdated(young, &raw mut snap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    100,
                )),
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
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(100)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations::ContainsSynchronized(
                    young, 100,
                )),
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
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"young.ContainsSynchronized(100)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"snap.version".as_ptr(),
                c"1u".as_ptr(),
                &raw const snap.version,
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        YoungPendingAllocations::UpdateLab(young, 100, 200);
        YoungPendingAllocations::UpdateSnapshotIfOutdated(young, &raw mut snap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    100,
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
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(100)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    150,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(150)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    200,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(200)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations::ContainsSynchronized(
                    young, 150,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"young.ContainsSynchronized(150)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"snap.version".as_ptr(),
                c"2u".as_ptr(),
                &raw const snap.version,
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        YoungPendingAllocations::UpdateLargeObject(young, 300);
        YoungPendingAllocations::UpdateSnapshotIfOutdated(young, &raw mut snap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    150,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(150)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    300,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_38.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(300)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_38.live()
                        }),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    301,
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(301)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations::ContainsSynchronized(
                    young, 300,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"young.ContainsSynchronized(300)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"snap.version".as_ptr(),
                c"3u".as_ptr(),
                &raw const snap.version,
                &3,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        YoungPendingAllocations::RemoveLab(young);
        YoungPendingAllocations::UpdateSnapshotIfOutdated(young, &raw mut snap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    150,
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(150)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    300,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        49,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(300)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"snap.version".as_ptr(),
                c"4u".as_ptr(),
                &raw const snap.version,
                &4,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        YoungPendingAllocations::RemoveLargeObject(young);
        YoungPendingAllocations::UpdateSnapshotIfOutdated(young, &raw mut snap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations_Snapshot::Contains(
                    &raw const snap,
                    300,
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"snap.Contains(300)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(YoungPendingAllocations::ContainsSynchronized(
                    young, 300,
                )),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"young.ContainsSynchronized(300)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"snap.version".as_ptr(),
                c"5u".as_ptr(),
                &raw const snap.version,
                &5,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_test_info_() {
    *YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c3f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungPendingAllocationsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicTrackingAndSnapshot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/pending-allocations-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_c3f5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test>,
                >(TestFactoryImpl::<
                    YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test,
                >::internal_new_1e725());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungPendingAllocationsTest_BasicTrackingAndSnapshot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}
