// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-progress-tracker-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6a49_c6a49, __Cr_unique_ptr_8288_68288, make_unique_T_712, unique_ptr_5de3, unique_ptr_ab0f,
    unique_ptr_b5fb, unique_ptr_d22c, unique_ptr_fe86,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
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

pub const kObjectSize: usize = 1 << 18;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_DefaultDisabled_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_DefaultDisabled_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test),
    pub Setup: unsafe fn(*mut MarkingProgressTracker_DefaultDisabled_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_DefaultDisabled_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_DefaultDisabled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_DefaultDisabled_Test_vtable {
        destroy: MarkingProgressTracker_DefaultDisabled_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_DefaultDisabled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_DefaultDisabled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_DefaultDisabled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MarkingProgressTracker_DefaultDisabled_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let progress_tracker = MarkingProgressTracker::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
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
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        16,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
    }
}

pub static MarkingProgressTracker_DefaultDisabled_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_DefaultDisabled_Test_test_info_() {
    *MarkingProgressTracker_DefaultDisabled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5de3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultDisabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_5de3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_DefaultDisabled_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_DefaultDisabled_Test>::internal_new_37a63(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_DefaultDisabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_EnabledAfterExplicitEnable_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_EnabledAfterExplicitEnable_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test),
    pub Setup: unsafe fn(
        *mut MarkingProgressTracker_EnabledAfterExplicitEnable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_EnabledAfterExplicitEnable_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_EnabledAfterExplicitEnable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_EnabledAfterExplicitEnable_Test_vtable {
        destroy: MarkingProgressTracker_EnabledAfterExplicitEnable_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_EnabledAfterExplicitEnable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_EnabledAfterExplicitEnable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_EnabledAfterExplicitEnable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const MarkingProgressTracker_EnabledAfterExplicitEnable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::Enable(&raw mut progress_tracker, kObjectSize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
                )),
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
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        22,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
    }
}

pub static MarkingProgressTracker_EnabledAfterExplicitEnable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_EnabledAfterExplicitEnable_Test_test_info_() {
    *MarkingProgressTracker_EnabledAfterExplicitEnable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d22c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnabledAfterExplicitEnable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                19,
            ),
            unique_ptr_d22c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_EnabledAfterExplicitEnable_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_EnabledAfterExplicitEnable_Test>::internal_new_c261d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_EnabledAfterExplicitEnable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ZerothChunkFirst_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ZerothChunkFirst_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test),
    pub Setup: unsafe fn(*mut MarkingProgressTracker_ZerothChunkFirst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_ZerothChunkFirst_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_ZerothChunkFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_ZerothChunkFirst_Test_vtable {
        destroy: MarkingProgressTracker_ZerothChunkFirst_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_ZerothChunkFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_ZerothChunkFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_ZerothChunkFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const MarkingProgressTracker_ZerothChunkFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::Enable(&raw mut progress_tracker, kObjectSize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                &0,
                &MarkingProgressTracker::GetNextChunkToMark(&raw mut progress_tracker),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingProgressTracker_ZerothChunkFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_ZerothChunkFirst_Test_test_info_() {
    *MarkingProgressTracker_ZerothChunkFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6a49_c6a49);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZerothChunkFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                25,
            ),
            __Cr_unique_ptr_6a49_c6a49::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_ZerothChunkFirst_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_ZerothChunkFirst_Test>::internal_new_dd48b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_ZerothChunkFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_NumberOfChunks_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_NumberOfChunks_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test),
    pub Setup: unsafe fn(*mut MarkingProgressTracker_NumberOfChunks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_NumberOfChunks_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_NumberOfChunks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_NumberOfChunks_Test_vtable {
        destroy: MarkingProgressTracker_NumberOfChunks_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_NumberOfChunks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_NumberOfChunks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_NumberOfChunks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MarkingProgressTracker_NumberOfChunks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::Enable(&raw mut progress_tracker, kObjectSize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"(kObjectSize + MarkingProgressTracker::kChunkSize - 1) / MarkingProgressTracker::kChunkSize".as_ptr(),
                c"progress_tracker.TotalNumberOfChunks()".as_ptr(),
                &((kObjectSize + MarkingProgressTracker::kChunkSize - 1) / MarkingProgressTracker::kChunkSize),
                &MarkingProgressTracker::TotalNumberOfChunks(&raw const progress_tracker),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingProgressTracker_NumberOfChunks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_NumberOfChunks_Test_test_info_() {
    *MarkingProgressTracker_NumberOfChunks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5fb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberOfChunks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_b5fb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_NumberOfChunks_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_NumberOfChunks_Test>::internal_new_cc052(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_NumberOfChunks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_GetNextChunkToMarkIncrements_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test),
    pub Setup: unsafe fn(
        *mut MarkingProgressTracker_GetNextChunkToMarkIncrements_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_vtable {
        destroy: MarkingProgressTracker_GetNextChunkToMarkIncrements_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_GetNextChunkToMarkIncrements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_GetNextChunkToMarkIncrements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_GetNextChunkToMarkIncrements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::Enable(&raw mut progress_tracker, kObjectSize);
        let num_chunks = MarkingProgressTracker::TotalNumberOfChunks(&raw const progress_tracker);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        45,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut i: usize = 0;
        while i < num_chunks {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                    c"i".as_ptr(),
                    &MarkingProgressTracker::GetNextChunkToMark(&raw mut progress_tracker),
                    &raw const i,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_test_info_() {
    *MarkingProgressTracker_GetNextChunkToMarkIncrements_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe86);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetNextChunkToMarkIncrements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_fe86::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_GetNextChunkToMarkIncrements_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_GetNextChunkToMarkIncrements_Test>::internal_new_b4b8f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_GetNextChunkToMarkIncrements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ResetIfEnabledOnDisabled_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test),
    pub Setup:
        unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnDisabled_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_vtable {
        destroy: MarkingProgressTracker_ResetIfEnabledOnDisabled_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_ResetIfEnabledOnDisabled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_ResetIfEnabledOnDisabled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_ResetIfEnabledOnDisabled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::ResetIfEnabled(&raw mut progress_tracker);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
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
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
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
    }
}

pub static MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_test_info_() {
    *MarkingProgressTracker_ResetIfEnabledOnDisabled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab0f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResetIfEnabledOnDisabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_ab0f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_ResetIfEnabledOnDisabled_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_ResetIfEnabledOnDisabled_Test>::internal_new_d3728(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_ResetIfEnabledOnDisabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ResetIfEnabledOnEnabled_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test),
    pub delete: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test),
    pub SetUp: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test),
    pub TearDown: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test),
    pub TestBody: unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test),
    pub Setup:
        unsafe fn(*mut MarkingProgressTracker_ResetIfEnabledOnEnabled_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_vtable {
        destroy: MarkingProgressTracker_ResetIfEnabledOnEnabled_Test::dtor,
        delete: |p0| unsafe {
            MarkingProgressTracker_ResetIfEnabledOnEnabled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingProgressTracker_ResetIfEnabledOnEnabled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingProgressTracker_ResetIfEnabledOnEnabled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut progress_tracker = MarkingProgressTracker::new();
        MarkingProgressTracker::Enable(&raw mut progress_tracker, kObjectSize);
        MarkingProgressTracker::GetNextChunkToMark(&raw mut progress_tracker);
        MarkingProgressTracker::ResetIfEnabled(&raw mut progress_tracker);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingProgressTracker::IsEnabled(
                    &raw const progress_tracker,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"progress_tracker.IsEnabled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"progress_tracker.GetNextChunkToMark()".as_ptr(),
                &0,
                &MarkingProgressTracker::GetNextChunkToMark(&raw mut progress_tracker),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_test_info_() {
    *MarkingProgressTracker_ResetIfEnabledOnEnabled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8288_68288);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingProgressTracker".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResetIfEnabledOnEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-progress-tracker-unittest.cc".as_ptr(),
                57,
            ),
            __Cr_unique_ptr_8288_68288::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingProgressTracker_ResetIfEnabledOnEnabled_Test>>(
                    TestFactoryImpl::<MarkingProgressTracker_ResetIfEnabledOnEnabled_Test>::internal_new_b2b31(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingProgressTracker_ResetIfEnabledOnEnabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
