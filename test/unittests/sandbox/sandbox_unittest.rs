// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/sandbox-unittest.cc

use crate::include::v8_internal::{GB, kNullAddress_, kSandboxGuardRegionSize, kSandboxSize};
use crate::include::v8_platform::{SharedMemoryHandle, VirtualAddressSpace_vtable, page_permissions};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_003e, unique_ptr_681c, unique_ptr_81bc, unique_ptr_9f91, unique_ptr_a8f8,
    unique_ptr_b5b3,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::string::{basic_string, strstr_i8_ptr_i8_ptr_f5909};
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::src::sandbox::sandbox::{Sandbox, Sandbox_kSandboxAddressSpaceName};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_usize_usize, internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SandboxTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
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
    FLAGS_gtest_random_seed, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_vtable {
    pub destroy: unsafe fn(*mut SandboxTest),
    pub delete: unsafe fn(*mut SandboxTest),
    pub SetUp: unsafe fn(*mut SandboxTest),
    pub TearDown: unsafe fn(*mut SandboxTest),
    pub TestBody: unsafe fn(*mut SandboxTest),
    pub Setup: unsafe fn(*mut SandboxTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_VTABLE: rt::Const<(rt::VTable<SandboxTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTest_vtable {
        destroy: SandboxTest::dtor,
        delete: |p0| unsafe {
            SandboxTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const SandboxTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_Initialization_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_Initialization_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_Initialization_Test),
    pub delete: unsafe fn(*mut SandboxTest_Initialization_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_Initialization_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_Initialization_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_Initialization_Test),
    pub Setup: unsafe fn(*mut SandboxTest_Initialization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_Initialization_Test_VTABLE: rt::Const<(rt::VTable<SandboxTest_Initialization_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTest_Initialization_Test_vtable {
            destroy: SandboxTest_Initialization_Test::dtor,
            delete: |p0| unsafe {
                SandboxTest_Initialization_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SandboxTest_Initialization_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SandboxTest_Initialization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SandboxTest_Initialization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_partially_reserved(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sandbox::Initialize(
            &raw mut sandbox,
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"sandbox.base()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::base(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &0,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        Sandbox::TearDown(&raw mut sandbox);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static SandboxTest_Initialization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_Initialization_Test_test_info_() {
    *SandboxTest_Initialization_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_681c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Initialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            GetTypeId_SandboxTest(),
            SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                25,
            ),
            unique_ptr_681c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_Initialization_Test>>(TestFactoryImpl::<
                    SandboxTest_Initialization_Test,
                >::internal_new_f2761(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTest_Initialization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_InitializationWithSize_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_InitializationWithSize_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_InitializationWithSize_Test),
    pub delete: unsafe fn(*mut SandboxTest_InitializationWithSize_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_InitializationWithSize_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_InitializationWithSize_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_InitializationWithSize_Test),
    pub Setup: unsafe fn(*mut SandboxTest_InitializationWithSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_InitializationWithSize_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxTest_InitializationWithSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTest_InitializationWithSize_Test_vtable {
        destroy: SandboxTest_InitializationWithSize_Test::dtor,
        delete: |p0| unsafe {
            SandboxTest_InitializationWithSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxTest_InitializationWithSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxTest_InitializationWithSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SandboxTest_InitializationWithSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::CanAllocateSubspaces(vas) {
            return;
        }
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        let size = (8 * GB as u64) as usize;
        let use_guard_regions = false;
        Sandbox::Initialize_usize(
            &raw mut sandbox,
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
            size,
            use_guard_regions,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        55,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_partially_reserved(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"size".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &raw const size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        Sandbox::TearDown(&raw mut sandbox);
    }
}

pub static SandboxTest_InitializationWithSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_InitializationWithSize_Test_test_info_() {
    *SandboxTest_InitializationWithSize_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9f91);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InitializationWithSize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        45,
                    );
                    t_2.live()
                },
                GetTypeId_SandboxTest(),
                SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    45,
                ),
                SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    45,
                ),
                unique_ptr_9f91::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_InitializationWithSize_Test>>(
                        TestFactoryImpl::<SandboxTest_InitializationWithSize_Test>::internal_new_7f39a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SandboxTest_InitializationWithSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_PartiallyReservedSandbox_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_PartiallyReservedSandbox_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test),
    pub delete: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test),
    pub Setup: unsafe fn(*mut SandboxTest_PartiallyReservedSandbox_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_PartiallyReservedSandbox_Test_VTABLE: rt::Const<(
    rt::VTable<SandboxTest_PartiallyReservedSandbox_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SandboxTest_PartiallyReservedSandbox_Test_vtable {
        destroy: SandboxTest_PartiallyReservedSandbox_Test::dtor,
        delete: |p0| unsafe {
            SandboxTest_PartiallyReservedSandbox_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SandboxTest_PartiallyReservedSandbox_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SandboxTest_PartiallyReservedSandbox_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SandboxTest_PartiallyReservedSandbox_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        // Total size of the sandbox.
        let size = kSandboxSize;
        // Size of the virtual memory that is actually reserved at the start of the
        // sandbox.
        let reserved_size: usize = 2usize.wrapping_mul(
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::InitializeAsPartiallyReservedSandbox(
                    &raw mut sandbox,
                    WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
                    &raw mut (*vas).base.base,
                    size,
                    reserved_size,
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.InitializeAsPartiallyReservedSandbox( platform(), &vas, size, reserved_size)"
                                    .as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_partially_reserved(&raw const sandbox)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_partially_reserved()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"sandbox.base()".as_ptr(),
                c"0UL".as_ptr(),
                &Sandbox::base(&raw const sandbox),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.size()".as_ptr(),
                c"size".as_ptr(),
                &Sandbox::size(&raw const sandbox),
                &raw const size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"sandbox.reservation_size()".as_ptr(),
                c"reserved_size".as_ptr(),
                &Sandbox::reservation_size(&raw const sandbox),
                &raw const reserved_size,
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
                        c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    Sandbox::base(&raw const sandbox).wrapping_sub(1),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    Sandbox::base(&raw const sandbox),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    Sandbox::base(&raw const sandbox).wrapping_add(reserved_size).wrapping_sub(1),
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() + reserved_size - 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    Sandbox::base(&raw const sandbox).wrapping_add(reserved_size),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(sandbox.base() + reserved_size)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        Sandbox::TearDown(&raw mut sandbox);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::is_initialized(&raw const sandbox)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.is_initialized()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
    }
}

pub static SandboxTest_PartiallyReservedSandbox_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_PartiallyReservedSandbox_Test_test_info_() {
    *SandboxTest_PartiallyReservedSandbox_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a8f8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PartiallyReservedSandbox".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        62,
                    );
                    t_2.live()
                },
                GetTypeId_SandboxTest(),
                SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    62,
                ),
                SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    62,
                ),
                unique_ptr_a8f8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_PartiallyReservedSandbox_Test>>(
                        TestFactoryImpl::<SandboxTest_PartiallyReservedSandbox_Test>::internal_new_1ccb2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SandboxTest_PartiallyReservedSandbox_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_Contains_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_Contains_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_Contains_Test),
    pub delete: unsafe fn(*mut SandboxTest_Contains_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_Contains_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_Contains_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_Contains_Test),
    pub Setup: unsafe fn(*mut SandboxTest_Contains_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_Contains_Test_VTABLE: rt::Const<(rt::VTable<SandboxTest_Contains_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTest_Contains_Test_vtable {
            destroy: SandboxTest_Contains_Test::dtor,
            delete: |p0| unsafe {
                SandboxTest_Contains_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SandboxTest_Contains_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SandboxTest_Contains_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = &raw const SandboxTest_Contains_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        Sandbox::Initialize(
            &raw mut sandbox,
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        if Sandbox::is_partially_reserved(&raw const sandbox) {
            // If we couldn't create a "full" sandbox, this test will fail, so skip it.
            Sandbox::TearDown(&raw mut sandbox);
            return;
        }
        let base = Sandbox::base(&raw const sandbox);
        let size = Sandbox::size(&raw const sandbox);
        rt::local!(rng, RandomNumberGenerator);
        RandomNumberGenerator::ctor_isize(rng, *FLAGS_gtest_random_seed.p() as isize);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(&raw const sandbox, base)),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(
                    &raw const sandbox,
                    base.wrapping_add(size).wrapping_sub(1),
                )),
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base + size - 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(&raw const sandbox, base)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base)".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_add(size).wrapping_sub(1),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size - 1)".as_ptr(),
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
        for _ in 0..10i32 {
            let offset: usize = rt::rem(RandomNumberGenerator::NextInt64(rng) as usize, size);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(
                        &raw const sandbox,
                        base.wrapping_add(offset),
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size_: 48,
                                _of: std::marker::PhantomData,
                            },
                            113,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.Contains(base + offset)".as_ptr(),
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
                    assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                        &raw const sandbox,
                        base.wrapping_add(offset),
                    )),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_21, Message);
                        rt::temp!(t_24, basic_string<i8>);
                        rt::temp!(t_23, AssertHelper);
                        Message::ctor(t_21.p());
                        let a_22 = t_21.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size_: 48,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.ReservationContains(base + offset)".as_ptr(),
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
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(
                    &raw const sandbox,
                    base.wrapping_sub(1),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base - 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(
                    &raw const sandbox,
                    base.wrapping_add(size),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.Contains(base + size)".as_ptr(),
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
        // ReservationContains also takes the guard regions into account.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_sub(1),
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - 1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_sub(kSandboxGuardRegionSize),
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - kSandboxGuardRegionSize)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_add(size),
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_sub(kSandboxGuardRegionSize).wrapping_sub(1),
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base - kSandboxGuardRegionSize - 1)".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                    &raw const sandbox,
                    base.wrapping_add(size).wrapping_add(kSandboxGuardRegionSize),
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sandbox.ReservationContains(base + size + kSandboxGuardRegionSize)".as_ptr(),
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
        for _ in 0..10i32 {
            let addr = RandomNumberGenerator::NextInt64(rng) as usize;
            if addr < base || addr >= base.wrapping_add(size) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(&raw const sandbox, addr)),
                        expected_result: false,
                    };
                    let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_53, Message);
                            rt::temp!(t_56, basic_string<i8>);
                            rt::temp!(t_55, AssertHelper);
                            Message::ctor(t_53.p());
                            let a_54 = t_53.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_55.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                    __size_: 48,
                                    _of: std::marker::PhantomData,
                                },
                                131,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_56.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"sandbox.Contains(addr)".as_ptr(),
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
            }
            if addr < base.wrapping_sub(kSandboxGuardRegionSize)
                || addr >= base.wrapping_add(size).wrapping_add(kSandboxGuardRegionSize)
            {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Sandbox::ReservationContains(
                            &raw const sandbox,
                            addr,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_57, Message);
                            rt::temp!(t_60, basic_string<i8>);
                            rt::temp!(t_59, AssertHelper);
                            Message::ctor(t_57.p());
                            let a_58 = t_57.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_59.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                    __size_: 48,
                                    _of: std::marker::PhantomData,
                                },
                                135,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_60.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"sandbox.ReservationContains(addr)".as_ptr(),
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
        Sandbox::TearDown(&raw mut sandbox);
    }
}

pub static SandboxTest_Contains_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_Contains_Test_test_info_() {
    *SandboxTest_Contains_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b5b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_SandboxTest(),
            SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_b5b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_Contains_Test>>(TestFactoryImpl::<
                    SandboxTest_Contains_Test,
                >::internal_new_6b45a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTest_Contains_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_PageAllocation_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_PageAllocation_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_PageAllocation_Test),
    pub delete: unsafe fn(*mut SandboxTest_PageAllocation_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_PageAllocation_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_PageAllocation_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_PageAllocation_Test),
    pub Setup: unsafe fn(*mut SandboxTest_PageAllocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_PageAllocation_Test_VTABLE: rt::Const<(rt::VTable<SandboxTest_PageAllocation_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTest_PageAllocation_Test_vtable {
            destroy: SandboxTest_PageAllocation_Test::dtor,
            delete: |p0| unsafe {
                SandboxTest_PageAllocation_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SandboxTest_PageAllocation_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SandboxTest_PageAllocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) =
            &raw const SandboxTest_PageAllocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root_vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(root_vas);
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        Sandbox::Initialize(
            &raw mut sandbox,
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*root_vas).base.base,
        );
        let kNumAllocations = rt::len(SandboxTest_PageAllocation_Test_TestBody_kAllocatinSizesInPages.p()) as i32;
        let vas = Sandbox::address_space(&raw const sandbox);
        let allocation_granularity = crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(vas);
        let mut allocations = vector_ElementOfImplCorpusType::new();
        let _allocations = rt::guard(&raw mut allocations);
        for i in 0..kNumAllocations {
            let length = allocation_granularity.wrapping_mul(
                *(SandboxTest_PageAllocation_Test_TestBody_kAllocatinSizesInPages.p() as *const usize)
                    .offset(i as isize),
            );
            let alignment = allocation_granularity;
            let ptr: usize = ((**(vas as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                vas,
                crate::include::v8_platform::VirtualAddressSpace::kNoHint,
                length,
                alignment,
                page_permissions::kNoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"ptr".as_ptr(),
                    c"kNullAddress".as_ptr(),
                    &raw const ptr,
                    kNullAddress_.p(),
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
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            158,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Sandbox::Contains(&raw const sandbox, ptr)),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                                __size_: 48,
                                _of: std::marker::PhantomData,
                            },
                            159,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sandbox.Contains(ptr)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut allocations, ptr);
        }
        for i in 0..kNumAllocations {
            let length = allocation_granularity.wrapping_mul(
                *(SandboxTest_PageAllocation_Test_TestBody_kAllocatinSizesInPages.p() as *const usize)
                    .offset(i as isize),
            );
            ((**(vas as *const *const VirtualAddressSpace_vtable)).FreePages)(
                vas,
                *vector_ElementOfImplCorpusType::op_index(&raw mut allocations, i as usize),
                length,
            );
        }
        Sandbox::TearDown(&raw mut sandbox);
    }
}

pub static SandboxTest_PageAllocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_PageAllocation_Test_test_info_() {
    *SandboxTest_PageAllocation_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PageAllocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            GetTypeId_SandboxTest(),
            SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_81bc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_PageAllocation_Test>>(TestFactoryImpl::<
                    SandboxTest_PageAllocation_Test,
                >::internal_new_28452(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTest_PageAllocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}

pub static SandboxTest_PageAllocation_Test_TestBody_kAllocatinSizesInPages: rt::Const<[usize; 9]> =
    rt::Const::new([1, 1, 2, 3, 5, 8, 13, 21, 34]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_SandboxName_Test {
    pub base: SandboxTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SandboxTest_SandboxName_Test_vtable {
    pub destroy: unsafe fn(*mut SandboxTest_SandboxName_Test),
    pub delete: unsafe fn(*mut SandboxTest_SandboxName_Test),
    pub SetUp: unsafe fn(*mut SandboxTest_SandboxName_Test),
    pub TearDown: unsafe fn(*mut SandboxTest_SandboxName_Test),
    pub TestBody: unsafe fn(*mut SandboxTest_SandboxName_Test),
    pub Setup: unsafe fn(*mut SandboxTest_SandboxName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SandboxTest_SandboxName_Test_VTABLE: rt::Const<(rt::VTable<SandboxTest_SandboxName_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SandboxTest_SandboxName_Test_vtable {
            destroy: SandboxTest_SandboxName_Test::dtor,
            delete: |p0| unsafe {
                SandboxTest_SandboxName_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SandboxTest_SandboxName_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SandboxTest_SandboxName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SandboxTest::ctor(this as *mut SandboxTest);
        *(this as *mut *const rt::Table) = &raw const SandboxTest_SandboxName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::CanAllocateSubspaces(vas) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    175,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let mut sandbox = Sandbox::new();
        let _sandbox = rt::guard(&raw mut sandbox);
        Sandbox::Initialize(
            &raw mut sandbox,
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw mut (*vas).base.base,
        );
        rt::local!(parser, SignalSafeMapsParser);
        SignalSafeMapsParser::ctor(parser, -1, true);
        let _parser = rt::guard(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignalSafeMapsParser::IsValid(parser)),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // Check if the system supports naming.
        let mut control_subspace = VirtualAddressSpace::AllocateSubspace(
            vas,
            0,
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
            page_permissions::kReadWrite,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let _control_subspace = rt::guard(&raw mut control_subspace);
        if {
            rt::temp!(t_9, basic_string<i8>);
            let this_8 = control_subspace.op_arrow();
            !((**(this_8 as *const *const VirtualAddressSpace_vtable)).SetName)(this_8, {
                <basic_string<i8>>::ctor_0(t_9.p(), c"test-name".as_ptr(), rt::zeroed!(allocator<i8>));
                t_9.live()
            })
        } {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                    187,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
            return;
        }
        // If so, we expect the sandbox mapping to be named.
        let mut found_sandbox_mapping = false;
        loop {
            let mut entry = SignalSafeMapsParser::Next(parser);
            if !__Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(&raw const entry) {
                break;
            }
            if !strstr_i8_ptr_i8_ptr_f5909(
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).pathname
                    as *mut i8,
                *Sandbox_kSandboxAddressSpaceName.p(),
            )
            .is_null()
            {
                found_sandbox_mapping = true;
                break;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_sandbox_mapping),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            __size_: 48,
                            _of: std::marker::PhantomData,
                        },
                        197,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_sandbox_mapping".as_ptr(),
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
        Sandbox::TearDown(&raw mut sandbox);
    }
}

pub static SandboxTest_SandboxName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SandboxTest_SandboxName_Test_test_info_() {
    *SandboxTest_SandboxName_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_003e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SandboxTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SandboxName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTypeId_SandboxTest(),
            SuiteApiResolver::<SandboxTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<SandboxTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/sandbox-unittest.cc".as_ptr(),
                172,
            ),
            unique_ptr_003e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SandboxTest_SandboxName_Test>>(TestFactoryImpl::<
                    SandboxTest_SandboxName_Test,
                >::internal_new_ba309(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SandboxTest_SandboxName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxTest::dtor(this as *mut SandboxTest); }
}
