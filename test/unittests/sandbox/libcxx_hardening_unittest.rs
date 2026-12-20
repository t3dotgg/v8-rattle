// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/libcxx-hardening-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3cae, unique_ptr_3f31, unique_ptr_50d7, unique_ptr_5ef1, unique_ptr_DeathTest,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_VectorOutOfBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_VectorOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test),
    pub delete: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test),
    pub Setup: unsafe fn(*mut LibcxxHardeningTest_VectorOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LibcxxHardeningTest_VectorOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTest_VectorOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTest_VectorOutOfBounds_Test_vtable {
        destroy: LibcxxHardeningTest_VectorOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            LibcxxHardeningTest_VectorOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LibcxxHardeningTest_VectorOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LibcxxHardeningTest_VectorOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LibcxxHardeningTest_VectorOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(v, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            v,
            initializer_list::<i32> { __begin_: &[1i32, 2, 3] as *const [i32; 3] as *const i32, __size_: 3 },
        );
        let _v = rt::guard(v);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"(void)v[3]".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        26,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                vector_i32::op_index(v, 3);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        26,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static LibcxxHardeningTest_VectorOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LibcxxHardeningTest_VectorOutOfBounds_Test_test_info_() {
    *LibcxxHardeningTest_VectorOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ef1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_5ef1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LibcxxHardeningTest_VectorOutOfBounds_Test>>(
                    TestFactoryImpl::<LibcxxHardeningTest_VectorOutOfBounds_Test>::internal_new_f6340(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTest_VectorOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_SpanOutOfBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_SpanOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test),
    pub delete: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test),
    pub Setup: unsafe fn(*mut LibcxxHardeningTest_SpanOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LibcxxHardeningTest_SpanOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTest_SpanOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTest_SpanOutOfBounds_Test_vtable {
        destroy: LibcxxHardeningTest_SpanOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            LibcxxHardeningTest_SpanOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LibcxxHardeningTest_SpanOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LibcxxHardeningTest_SpanOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LibcxxHardeningTest_SpanOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut arr: [i32; 3] = [1, 2, 3];
        let s = <__Cr_span_af3c9<i32>>::__Cr_new_T_452_e3f5f::<3>(&raw mut arr);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"(void)s[3]".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        32,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                s.__Cr_op_index_usize_const_83f89(3);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        32,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static LibcxxHardeningTest_SpanOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LibcxxHardeningTest_SpanOutOfBounds_Test_test_info_() {
    *LibcxxHardeningTest_SpanOutOfBounds_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3f31);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SpanOutOfBounds".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        29,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                    29,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                    29,
                ),
                unique_ptr_3f31::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LibcxxHardeningTest_SpanOutOfBounds_Test>>(
                        TestFactoryImpl::<LibcxxHardeningTest_SpanOutOfBounds_Test>::internal_new_56c20(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LibcxxHardeningTest_SpanOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_OptionalNullAccess_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_OptionalNullAccess_Test_vtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test),
    pub delete: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test),
    pub SetUp: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test),
    pub TearDown: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test),
    pub TestBody: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test),
    pub Setup: unsafe fn(*mut LibcxxHardeningTest_OptionalNullAccess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LibcxxHardeningTest_OptionalNullAccess_Test_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTest_OptionalNullAccess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTest_OptionalNullAccess_Test_vtable {
        destroy: LibcxxHardeningTest_OptionalNullAccess_Test::dtor,
        delete: |p0| unsafe {
            LibcxxHardeningTest_OptionalNullAccess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LibcxxHardeningTest_OptionalNullAccess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LibcxxHardeningTest_OptionalNullAccess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LibcxxHardeningTest_OptionalNullAccess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut o = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"(void)*o".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        37,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut o);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        37,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static LibcxxHardeningTest_OptionalNullAccess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LibcxxHardeningTest_OptionalNullAccess_Test_test_info_() {
    *LibcxxHardeningTest_OptionalNullAccess_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptionalNullAccess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_50d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LibcxxHardeningTest_OptionalNullAccess_Test>>(
                    TestFactoryImpl::<LibcxxHardeningTest_OptionalNullAccess_Test>::internal_new_1300c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTest_OptionalNullAccess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_StringViewOutOfBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LibcxxHardeningTest_StringViewOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test),
    pub delete: unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test),
    pub Setup:
        unsafe fn(*mut LibcxxHardeningTest_StringViewOutOfBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LibcxxHardeningTest_StringViewOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<LibcxxHardeningTest_StringViewOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LibcxxHardeningTest_StringViewOutOfBounds_Test_vtable {
        destroy: LibcxxHardeningTest_StringViewOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            LibcxxHardeningTest_StringViewOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LibcxxHardeningTest_StringViewOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LibcxxHardeningTest_StringViewOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LibcxxHardeningTest_StringViewOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let sv = basic_string_view::<i8, char_traits_i8> {
            __data_: c"abc".as_ptr(),
            __size_: 3,
            _of: std::marker::PhantomData,
        };
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"(void)sv[3]".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        42,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                sv.op_index(3);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                        42,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static LibcxxHardeningTest_StringViewOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LibcxxHardeningTest_StringViewOutOfBounds_Test_test_info_() {
    *LibcxxHardeningTest_StringViewOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3cae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LibcxxHardeningTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringViewOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_Test(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/libcxx-hardening-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_3cae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LibcxxHardeningTest_StringViewOutOfBounds_Test>>(
                    TestFactoryImpl::<LibcxxHardeningTest_StringViewOutOfBounds_Test>::internal_new_070dc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LibcxxHardeningTest_StringViewOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
