// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/torque-utils-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0932, unique_ptr_a2dc};
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::torque::utils::FileUriDecode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtils_FileUriDecodeIllegal_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtils_FileUriDecodeIllegal_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test),
    pub delete: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test),
    pub SetUp: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test),
    pub TearDown: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test),
    pub TestBody: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test),
    pub Setup: unsafe fn(*mut TorqueUtils_FileUriDecodeIllegal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueUtils_FileUriDecodeIllegal_Test_VTABLE: rt::Const<(
    rt::VTable<TorqueUtils_FileUriDecodeIllegal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TorqueUtils_FileUriDecodeIllegal_Test_vtable {
        destroy: TorqueUtils_FileUriDecodeIllegal_Test::dtor,
        delete: |p0| unsafe {
            TorqueUtils_FileUriDecodeIllegal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TorqueUtils_FileUriDecodeIllegal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TorqueUtils_FileUriDecodeIllegal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                EqHelper::Compare_optional_string_nullopt_t(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"http://wrong.scheme\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        FileUriDecode(
                            t_1.p(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"http://wrong.scheme".as_ptr(),
                                __size_: 19,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_1.live()
                    },
                    nullopt_.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        15,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                EqHelper::Compare_optional_string_nullopt_t(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://wrong-escape%\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        FileUriDecode(
                            t_5.p(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"file://wrong-escape%".as_ptr(),
                                __size_: 20,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_5.live()
                    },
                    nullopt_.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_9, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                EqHelper::Compare_optional_string_nullopt_t(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://another-wrong-escape%a\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        FileUriDecode(
                            t_9.p(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"file://another-wrong-escape%a".as_ptr(),
                                __size_: 29,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_9.live()
                    },
                    nullopt_.p(),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_13, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                EqHelper::Compare_optional_string_nullopt_t(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file://no-hex-escape%0g\")".as_ptr(),
                    c"std::nullopt".as_ptr(),
                    {
                        FileUriDecode(
                            t_13.p(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"file://no-hex-escape%0g".as_ptr(),
                                __size_: 23,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_13.live()
                    },
                    nullopt_.p(),
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueUtils_FileUriDecodeIllegal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueUtils_FileUriDecodeIllegal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueUtils_FileUriDecodeIllegal_Test_test_info_() {
    *TorqueUtils_FileUriDecodeIllegal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2dc);
        string::ctor_0(t_1.p(), c"TorqueUtils".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FileUriDecodeIllegal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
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
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_a2dc::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TorqueUtils_FileUriDecodeIllegal_Test>>(TestFactoryImpl::<
                        TorqueUtils_FileUriDecodeIllegal_Test,
                    >::internal_new_aa611(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUtils_FileUriDecodeIllegal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtils_FileUriDecode_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueUtils_FileUriDecode_Test_vtable {
    pub destroy: unsafe fn(*mut TorqueUtils_FileUriDecode_Test),
    pub delete: unsafe fn(*mut TorqueUtils_FileUriDecode_Test),
    pub SetUp: unsafe fn(*mut TorqueUtils_FileUriDecode_Test),
    pub TearDown: unsafe fn(*mut TorqueUtils_FileUriDecode_Test),
    pub TestBody: unsafe fn(*mut TorqueUtils_FileUriDecode_Test),
    pub Setup: unsafe fn(*mut TorqueUtils_FileUriDecode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TorqueUtils_FileUriDecode_Test_VTABLE: rt::Const<(rt::VTable<TorqueUtils_FileUriDecode_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TorqueUtils_FileUriDecode_Test_vtable {
            destroy: TorqueUtils_FileUriDecode_Test::dtor,
            delete: |p0| unsafe {
                TorqueUtils_FileUriDecode_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TorqueUtils_FileUriDecode_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TorqueUtils_FileUriDecode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                EqHelper::Compare_string_ref::<18>(
                    &raw mut gtest_ar,
                    c"FileUriDecode(\"file:///some/src/file.tq\").value()".as_ptr(),
                    c"\"/some/src/file.tq\"".as_ptr(),
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_afa9d({
                        FileUriDecode(
                            t_1.p(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"file:///some/src/file.tq".as_ptr(),
                                __size_: 24,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t_1.live()
                    }),
                    c"/some/src/file.tq".as_ptr() as *const [i8; 18],
                );
            }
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
                        c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TorqueUtils_FileUriDecode_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TorqueUtils_FileUriDecode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TorqueUtils_FileUriDecode_Test_test_info_() {
    *TorqueUtils_FileUriDecode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0932);
        string::ctor_0(t_1.p(), c"TorqueUtils".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FileUriDecode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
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
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/torque-utils-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_0932::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TorqueUtils_FileUriDecode_Test>>(TestFactoryImpl::<
                    TorqueUtils_FileUriDecode_Test,
                >::internal_new_654ce(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TorqueUtils_FileUriDecode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
