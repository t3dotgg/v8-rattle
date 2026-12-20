// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/source-location-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0697, unique_ptr_15b6, unique_ptr_c140};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::string_view::basic_string_view;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_287c0, __Cr_source_location___impl_value_7fb68,
};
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
use crate::third_party::libc__::src::src::string::to_string_i32;

pub static kFileName: rt::Const<[i8; 28]> = rt::Const::new(rt::chars(b"source-location-unittest.cc"));

pub unsafe fn Contains(base_string: *const basic_string<i8>, substring: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::find_string_ref(base_string, substring, 0) != usize::MAX
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_DefaultCtor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_DefaultCtor_Test_vtable {
    pub destroy: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test),
    pub delete: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test),
    pub SetUp: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test),
    pub TearDown: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test),
    pub TestBody: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test),
    pub Setup: unsafe fn(*mut SourceLocationTest_DefaultCtor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourceLocationTest_DefaultCtor_Test_VTABLE: rt::Const<(
    rt::VTable<SourceLocationTest_DefaultCtor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SourceLocationTest_DefaultCtor_Test_vtable {
        destroy: SourceLocationTest_DefaultCtor_Test::dtor,
        delete: |p0| unsafe {
            SourceLocationTest_DefaultCtor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SourceLocationTest_DefaultCtor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SourceLocationTest_DefaultCtor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SourceLocationTest_DefaultCtor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_array_const_i8_ptr(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"loc.Function()".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &(*SourceLocationTest_DefaultCtor_Test_TestBody_loc.p()).Function(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_array_const_i8_ptr(
                &raw mut gtest_ar,
                c"\"\"".as_ptr(),
                c"loc.FileName()".as_ptr(),
                rt::EMPTY.as_ptr() as *const [i8; 1],
                &(*SourceLocationTest_DefaultCtor_Test_TestBody_loc.p()).FileName(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"loc.Line()".as_ptr(), &0, &0);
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_SourceLocation(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"loc".as_ptr(),
                &false,
                SourceLocationTest_DefaultCtor_Test_TestBody_loc.p(),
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
                        c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SourceLocationTest_DefaultCtor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SourceLocationTest_DefaultCtor_Test_test_info_() {
    *SourceLocationTest_DefaultCtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c140);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_c140::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SourceLocationTest_DefaultCtor_Test>>(TestFactoryImpl::<
                        SourceLocationTest_DefaultCtor_Test,
                    >::internal_new_553f6(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourceLocationTest_DefaultCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub static SourceLocationTest_DefaultCtor_Test_TestBody_loc: rt::Const<SourceLocation> = rt::Const::new(rt::zeroed());

pub unsafe fn TestSourceLocationCurrent() {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_bool_SourceLocation(
            &raw mut gtest_ar,
            c"true".as_ptr(),
            c"loc".as_ptr(),
            &true,
            TestSourceLocationCurrent_loc.p(),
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
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    33,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"kNextLine".as_ptr(),
            c"loc.Line()".as_ptr(),
            TestSourceLocationCurrent_kNextLine_.p(),
            &32,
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
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    34,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_7.p(),
                (*TestSourceLocationCurrent_loc.p()).FileName(),
                rt::zeroed!(allocator<i8>),
            );
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains(t_7.live(), {
                    <basic_string<i8>>::ctor_0(t_8.p(), kFileName.p() as *const i8, rt::zeroed!(allocator<i8>));
                    t_8.live()
                })),
                expected_result: true,
            }
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                        __data_: c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    35,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_12.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Contains(loc.FileName(), kFileName)".as_ptr(),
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
    {
        let mut gtest_are_: AssertionResultExpectation = {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_13.p(),
                (*TestSourceLocationCurrent_loc.p()).Function(),
                rt::zeroed!(allocator<i8>),
            );
            AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Contains(t_13.live(), {
                    <basic_string<i8>>::ctor_0(
                        t_14.p(),
                        TestSourceLocationCurrent_kFunctionName.p() as *const i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t_14.live()
                })),
                expected_result: true,
            }
        };
        let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_15, Message);
                rt::temp!(t_18, basic_string<i8>);
                rt::temp!(t_17, AssertHelper);
                Message::ctor(t_15.p());
                let a_16 = t_15.live() as *const Message;
                AssertHelper::ctor_string_view(
                    t_17.p(),
                    TestPartResult::kNonFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                        __size_: 59,
                        _of: std::marker::PhantomData,
                    },
                    36,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_18.p(),
                            &raw const gtest_are_.assertion_result,
                            c"Contains(loc.Function(), kFunctionName)".as_ptr(),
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
}

pub static TestSourceLocationCurrent_kFunctionName: rt::Const<[i8; 26]> =
    rt::Const::new(rt::chars(b"TestSourceLocationCurrent"));

pub const TestSourceLocationCurrent_kNextLine: usize = 31 + 1;

pub static TestSourceLocationCurrent_kNextLine_: rt::Const<usize> = rt::Const::new(TestSourceLocationCurrent_kNextLine);

pub static TestSourceLocationCurrent_loc: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc_: source_location { __ptr_: __Cr_source_location___impl_value_7fb68.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_Current_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_Current_Test_vtable {
    pub destroy: unsafe fn(*mut SourceLocationTest_Current_Test),
    pub delete: unsafe fn(*mut SourceLocationTest_Current_Test),
    pub SetUp: unsafe fn(*mut SourceLocationTest_Current_Test),
    pub TearDown: unsafe fn(*mut SourceLocationTest_Current_Test),
    pub TestBody: unsafe fn(*mut SourceLocationTest_Current_Test),
    pub Setup: unsafe fn(*mut SourceLocationTest_Current_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourceLocationTest_Current_Test_VTABLE: rt::Const<(rt::VTable<SourceLocationTest_Current_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceLocationTest_Current_Test_vtable {
            destroy: SourceLocationTest_Current_Test::dtor,
            delete: |p0| unsafe {
                SourceLocationTest_Current_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SourceLocationTest_Current_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SourceLocationTest_Current_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SourceLocationTest_Current_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestSourceLocationCurrent(); }
}

pub static SourceLocationTest_Current_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SourceLocationTest_Current_Test_test_info_() {
    *SourceLocationTest_Current_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Current".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_15b6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourceLocationTest_Current_Test>>(TestFactoryImpl::<
                    SourceLocationTest_Current_Test,
                >::internal_new_f0c76(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourceLocationTest_Current_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn TestToString() {
    if TestToString_kDescriptor_guard.begin() {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                TestToString_kDescriptor.start(),
                c"void cppgc::internal::TestToString()@../../test/unittests/heap/cppgc/source-location-unittest.cc:"
                    .as_ptr(),
                {
                    to_string_i32(t_1.p(), 44 + 1);
                    t_1.live()
                },
            );
        }
        rt::at_exit!(TestToString_kDescriptor.start());
        TestToString_kDescriptor_guard.end();
    }
    rt::local!(string, basic_string<i8>);
    SourceLocation::ToString(string, TestToString_loc.p());
    let _string = rt::guard(string);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_string_string(
            &raw mut gtest_ar,
            c"kDescriptor".as_ptr(),
            c"string".as_ptr(),
            TestToString_kDescriptor.p(),
            string,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                    47,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
}

pub static TestToString_kDescriptor: rt::Late<basic_string<i8>> = rt::Late::zeroed();

pub static TestToString_kDescriptor_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static TestToString_loc: rt::Const<SourceLocation> =
    rt::Const::new(SourceLocation { loc_: source_location { __ptr_: __Cr_source_location___impl_value_287c0.p() } });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_ToString_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceLocationTest_ToString_Test_vtable {
    pub destroy: unsafe fn(*mut SourceLocationTest_ToString_Test),
    pub delete: unsafe fn(*mut SourceLocationTest_ToString_Test),
    pub SetUp: unsafe fn(*mut SourceLocationTest_ToString_Test),
    pub TearDown: unsafe fn(*mut SourceLocationTest_ToString_Test),
    pub TestBody: unsafe fn(*mut SourceLocationTest_ToString_Test),
    pub Setup: unsafe fn(*mut SourceLocationTest_ToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SourceLocationTest_ToString_Test_VTABLE: rt::Const<(rt::VTable<SourceLocationTest_ToString_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourceLocationTest_ToString_Test_vtable {
            destroy: SourceLocationTest_ToString_Test::dtor,
            delete: |p0| unsafe {
                SourceLocationTest_ToString_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SourceLocationTest_ToString_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SourceLocationTest_ToString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SourceLocationTest_ToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { TestToString(); }
}

pub static SourceLocationTest_ToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SourceLocationTest_ToString_Test_test_info_() {
    *SourceLocationTest_ToString_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0697);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SourceLocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/source-location-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_0697::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SourceLocationTest_ToString_Test>>(TestFactoryImpl::<
                    SourceLocationTest_ToString_Test,
                >::internal_new_9e317(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SourceLocationTest_ToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
