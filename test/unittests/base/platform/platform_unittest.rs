// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/platform-unittest.cc

use crate::imports::{
    SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data, fclose, fileno, fwrite, getpid, kArray, rewind,
    tmpfile,
};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_platform::{SharedMemoryHandle, VirtualAddressSpace_vtable, page_permissions};
use crate::include::v8_primitive::{Integer, String_};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_ccd3_3ccd3, __Cr_unique_ptr_dee1_7dee1, make_unique_T_712, unique_ptr_2ccf, unique_ptr_4bff,
    unique_ptr_4f44, unique_ptr_6b32, unique_ptr_793e, unique_ptr_8230, unique_ptr_8ee9, unique_ptr_DeathTest,
    unique_ptr_a888, unique_ptr_b2aa, unique_ptr_c291, unique_ptr_fc27,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_SharedLibraryAddress;
use crate::lib::string::{basic_string, strstr_i8_ptr_i8_ptr_f5909};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::lib::x86_64_linux_gnu::sys::sysmacros::gnu_dev_makedev;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{
    CmpEQImpl_void_ptr_void_ptr, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::page_allocator::PageAllocator;
use crate::src::base::platform::platform::{OS, Stack, Stack_StackSlot, Thread, Thread_Options, os_memory_permission};
use crate::src::base::platform::platform_linux::{GetSharedLibraryAddresses, MemoryRegion, SignalSafeMapsParser};
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_void_ptr_StackSlot, CmpHelperLE_usize_usize, CmpHelperLE_void_ptr_StackSlot, CmpHelperLT_usize_usize,
    CmpHelperNE_mutrtcvoid_StackSlot, CmpHelperNE_mutrtcvoid_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ThreadLocalStorageTest, internal_GetTypeId_TestWithIsolate_417_8eb79,
};
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, Test_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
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
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, CmpHelperSTREQ, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};
use rt::offset_of;

pub const kMaxPageSize: usize = 16384;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetCurrentProcessId_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetCurrentProcessId_Test_vtable {
    pub destroy: unsafe fn(*mut OS_GetCurrentProcessId_Test),
    pub delete: unsafe fn(*mut OS_GetCurrentProcessId_Test),
    pub SetUp: unsafe fn(*mut OS_GetCurrentProcessId_Test),
    pub TearDown: unsafe fn(*mut OS_GetCurrentProcessId_Test),
    pub TestBody: unsafe fn(*mut OS_GetCurrentProcessId_Test),
    pub Setup: unsafe fn(*mut OS_GetCurrentProcessId_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_GetCurrentProcessId_Test_VTABLE: rt::Const<(rt::VTable<OS_GetCurrentProcessId_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OS_GetCurrentProcessId_Test_vtable {
            destroy: OS_GetCurrentProcessId_Test::dtor,
            delete: |p0| unsafe {
                OS_GetCurrentProcessId_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: OS_GetCurrentProcessId_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl OS_GetCurrentProcessId_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OS_GetCurrentProcessId_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"static_cast<int>(getpid())".as_ptr(),
                c"OS::GetCurrentProcessId()".as_ptr(),
                &getpid(),
                &OS::GetCurrentProcessId(),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static OS_GetCurrentProcessId_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_GetCurrentProcessId_Test_test_info_() {
    *OS_GetCurrentProcessId_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetCurrentProcessId".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_6b32::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_GetCurrentProcessId_Test>>(TestFactoryImpl::<
                    OS_GetCurrentProcessId_Test,
                >::internal_new_5e3ac(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_GetCurrentProcessId_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_RemapPages_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_RemapPages_Test_vtable {
    pub destroy: unsafe fn(*mut OS_RemapPages_Test),
    pub delete: unsafe fn(*mut OS_RemapPages_Test),
    pub SetUp: unsafe fn(*mut OS_RemapPages_Test),
    pub TearDown: unsafe fn(*mut OS_RemapPages_Test),
    pub TestBody: unsafe fn(*mut OS_RemapPages_Test),
    pub Setup: unsafe fn(*mut OS_RemapPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_RemapPages_Test_VTABLE: rt::Const<(rt::VTable<OS_RemapPages_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OS_RemapPages_Test_vtable {
            destroy: OS_RemapPages_Test::dtor,
            delete: |p0| unsafe {
                OS_RemapPages_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: OS_RemapPages_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl OS_RemapPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OS_RemapPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let size = OS::AllocatePageSize();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(size <= kMaxPageSize),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"size <= kMaxPageSize".as_ptr(),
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
        let data = kArray.p() as *const rt::c_void;
        // Target mapping.
        let remapped_data = OS::Allocate(
            std::ptr::null_mut::<rt::c_void>(),
            size,
            OS::AllocatePageSize(),
            os_memory_permission::kReadWrite,
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<rt::c_void>(remapped_data),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remapped_data".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(OS::RemapPages(
                    data,
                    size,
                    remapped_data,
                    os_memory_permission::kReadExecute,
                )),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OS::RemapPages(data, size, remapped_data, OS::MemoryPermission::kReadExecute)"
                                    .as_ptr(),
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
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memcmp(remapped_data, data, size)".as_ptr(),
                &0,
                &rt::memcmp(remapped_data, data, size),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        OS::Free(remapped_data, size);
    }
}

pub static OS_RemapPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_RemapPages_Test_test_info_() {
    *OS_RemapPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ccf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemapPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_2ccf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_RemapPages_Test>>(TestFactoryImpl::<
                    OS_RemapPages_Test,
                >::internal_new_b066a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_RemapPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetRandomMmapAddr_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetRandomMmapAddr_Test_vtable {
    pub destroy: unsafe fn(*mut OS_GetRandomMmapAddr_Test),
    pub delete: unsafe fn(*mut OS_GetRandomMmapAddr_Test),
    pub SetUp: unsafe fn(*mut OS_GetRandomMmapAddr_Test),
    pub TearDown: unsafe fn(*mut OS_GetRandomMmapAddr_Test),
    pub TestBody: unsafe fn(*mut OS_GetRandomMmapAddr_Test),
    pub Setup: unsafe fn(*mut OS_GetRandomMmapAddr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_GetRandomMmapAddr_Test_VTABLE: rt::Const<(rt::VTable<OS_GetRandomMmapAddr_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OS_GetRandomMmapAddr_Test_vtable {
            destroy: OS_GetRandomMmapAddr_Test::dtor,
            delete: |p0| unsafe {
                OS_GetRandomMmapAddr_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: OS_GetRandomMmapAddr_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl OS_GetRandomMmapAddr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OS_GetRandomMmapAddr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, PageAllocator);
        PageAllocator::ctor(allocator);
        let commit_page_size = PageAllocator::CommitPageSize(allocator);
        let alloc_page_size = PageAllocator::AllocatePageSize(allocator);
        // Large enough (> 10 MB icudtl.dat) that a hint near UINTPTR_MAX on 32-bit
        // builds would overflow TASK_SIZE and cause mmap() to fail with EINVAL.
        let kLargeAllocSize: usize = 64 * 1024 * 1024;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"kLargeAllocSize % alloc_page_size".as_ptr(),
                &0,
                &rt::rem(kLargeAllocSize, alloc_page_size),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        for _ in 0..256i32 {
            let hint = PageAllocator::GetRandomMmapAddr(allocator);
            let addr = hint as usize;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"addr % commit_page_size".as_ptr(),
                    &0,
                    &rt::rem(addr, commit_page_size),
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
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            95,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLE_usize_usize(
                    &raw mut gtest_ar,
                    c"addr".as_ptr(),
                    c"std::numeric_limits<uintptr_t>::max() - kMinHeadroom".as_ptr(),
                    &raw const addr,
                    &(usize::MAX - 256 * 1024 * 1024),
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
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            96,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            let pages = PageAllocator::AllocatePages(
                allocator,
                hint,
                kLargeAllocSize,
                alloc_page_size,
                crate::include::v8_platform::PageAllocator::kNoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_void_ptr(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"pages".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const pages,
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
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(PageAllocator::FreePages(
                        allocator,
                        pages,
                        kLargeAllocSize,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                __size_: 55,
                                _of: std::marker::PhantomData,
                            },
                            101,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_16.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"allocator.FreePages(pages, kLargeAllocSize)".as_ptr(),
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
}

pub static OS_GetRandomMmapAddr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_GetRandomMmapAddr_Test_test_info_() {
    *OS_GetRandomMmapAddr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a888);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetRandomMmapAddr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_a888::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_GetRandomMmapAddr_Test>>(TestFactoryImpl::<
                    OS_GetRandomMmapAddr_Test,
                >::internal_new_ecd83(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_GetRandomMmapAddr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetSharedLibraryAddresses_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_GetSharedLibraryAddresses_Test_vtable {
    pub destroy: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test),
    pub delete: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test),
    pub SetUp: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test),
    pub TearDown: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test),
    pub TestBody: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test),
    pub Setup: unsafe fn(*mut OS_GetSharedLibraryAddresses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_GetSharedLibraryAddresses_Test_VTABLE: rt::Const<
    (rt::VTable<OS_GetSharedLibraryAddresses_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OS_GetSharedLibraryAddresses_Test_vtable {
        destroy: OS_GetSharedLibraryAddresses_Test::dtor,
        delete: |p0| unsafe {
            OS_GetSharedLibraryAddresses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OS_GetSharedLibraryAddresses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OS_GetSharedLibraryAddresses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OS_GetSharedLibraryAddresses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let fp = tmpfile();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<_IO_FILE>(fp),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fp".as_ptr(),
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
        let contents: *const i8 = c"12340000-12345000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n12365000-12376000 rw-p 00000000 00:00 0    [heap]\n12430000-12435000 r-xp 00062000 fe:01 12583839 /path/to/SomeApplication.apk\n".as_ptr();
        let length: usize = rt::strlen(contents);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"fwrite(contents, 1, length, fp)".as_ptr(),
                c"length".as_ptr(),
                &fwrite(contents as *const rt::c_void, 1, length, fp),
                &raw const length,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        rewind(fp);
        rt::local!(shared_library_addresses, vector_SharedLibraryAddress);
        GetSharedLibraryAddresses(shared_library_addresses, fp);
        let _shared_library_addresses = rt::guard(shared_library_addresses);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"shared_library_addresses.size()".as_ptr(),
                c"2u".as_ptr(),
                &vector_SharedLibraryAddress::size(shared_library_addresses),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<35>(
                &raw mut gtest_ar,
                c"shared_library_addresses[0].library_path".as_ptr(),
                c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"".as_ptr(),
                &raw const (*vector_SharedLibraryAddress::op_index(shared_library_addresses, 0)).library_path,
                rt::literal(b"/lib/x86_64-linux-gnu/libc-2.33.so\0"),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"shared_library_addresses[0].start".as_ptr(),
                c"0x12340000u - 0x26000".as_ptr(),
                &raw const (*vector_SharedLibraryAddress::op_index(shared_library_addresses, 0)).start,
                &(0x12340000 - 0x26000),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<29>(
                &raw mut gtest_ar,
                c"shared_library_addresses[1].library_path".as_ptr(),
                c"\"/path/to/SomeApplication.apk\"".as_ptr(),
                &raw const (*vector_SharedLibraryAddress::op_index(shared_library_addresses, 1)).library_path,
                rt::literal(b"/path/to/SomeApplication.apk\0"),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"shared_library_addresses[1].start".as_ptr(),
                c"0x12430000u - 0x62000".as_ptr(),
                &raw const (*vector_SharedLibraryAddress::op_index(shared_library_addresses, 1)).start,
                &(0x12430000 - 0x62000),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }
}

pub static OS_GetSharedLibraryAddresses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_GetSharedLibraryAddresses_Test_test_info_() {
    *OS_GetSharedLibraryAddresses_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_793e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetSharedLibraryAddresses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_793e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_GetSharedLibraryAddresses_Test>>(TestFactoryImpl::<
                    OS_GetSharedLibraryAddresses_Test,
                >::internal_new_edaf2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_GetSharedLibraryAddresses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserForCurrentProcess_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserForCurrentProcess_Test_vtable {
    pub destroy: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test),
    pub delete: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test),
    pub SetUp: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test),
    pub TearDown: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test),
    pub TestBody: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test),
    pub Setup: unsafe fn(*mut OS_SignalSafeMapsParserForCurrentProcess_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_SignalSafeMapsParserForCurrentProcess_Test_VTABLE: rt::Const<(
    rt::VTable<OS_SignalSafeMapsParserForCurrentProcess_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OS_SignalSafeMapsParserForCurrentProcess_Test_vtable {
        destroy: OS_SignalSafeMapsParserForCurrentProcess_Test::dtor,
        delete: |p0| unsafe {
            OS_SignalSafeMapsParserForCurrentProcess_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OS_SignalSafeMapsParserForCurrentProcess_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OS_SignalSafeMapsParserForCurrentProcess_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OS_SignalSafeMapsParserForCurrentProcess_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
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
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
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
        let mut stack_var: i32 = 42;
        let mut heap_var = make_unique_T_712::<i32>(42);
        let _heap_var = rt::guard(&raw mut heap_var);
        let stack_addr = &raw mut stack_var as usize;
        let heap_addr = heap_var.get() as usize;
        let mut found_stack = false;
        let mut found_heap = false;
        let mut found_entry = false;
        loop {
            let mut entry = SignalSafeMapsParser::Next(parser);
            if !__Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(&raw const entry) {
                break;
            }
            found_entry = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_usize_usize(
                    &raw mut gtest_ar,
                    c"entry->start".as_ptr(),
                    c"entry->end".as_ptr(),
                    &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start,
                    &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).end,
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
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            if stack_addr >= (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start
                && stack_addr < (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).end
            {
                found_stack = true;
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).permissions
                                == page_permissions::kReadWrite,
                        ),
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
                                    __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_11.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"entry->permissions == PagePermissions::kReadWrite".as_ptr(),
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
            }
            if heap_addr >= (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start
                && heap_addr < (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).end
            {
                found_heap = true;
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).permissions
                                == page_permissions::kReadWrite,
                        ),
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
                                    __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                    __size_: 55,
                                    _of: std::marker::PhantomData,
                                },
                                158,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_15.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"entry->permissions == PagePermissions::kReadWrite".as_ptr(),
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
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found_entry),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_entry".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(found_stack),
                expected_result: true,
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_stack".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(found_heap),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_heap".as_ptr(),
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
    }
}

pub static OS_SignalSafeMapsParserForCurrentProcess_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_SignalSafeMapsParserForCurrentProcess_Test_test_info_() {
    *OS_SignalSafeMapsParserForCurrentProcess_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignalSafeMapsParserForCurrentProcess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                135,
            ),
            unique_ptr_4bff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_SignalSafeMapsParserForCurrentProcess_Test>>(
                    TestFactoryImpl::<OS_SignalSafeMapsParserForCurrentProcess_Test>::internal_new_2e470(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_SignalSafeMapsParserForCurrentProcess_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// This test assumes a 64-bit architecture due to the 64-bit addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserForCustomMapsFile_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserForCustomMapsFile_Test_vtable {
    pub destroy: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test),
    pub delete: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test),
    pub SetUp: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test),
    pub TearDown: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test),
    pub TestBody: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test),
    pub Setup: unsafe fn(*mut OS_SignalSafeMapsParserForCustomMapsFile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_SignalSafeMapsParserForCustomMapsFile_Test_VTABLE: rt::Const<(
    rt::VTable<OS_SignalSafeMapsParserForCustomMapsFile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OS_SignalSafeMapsParserForCustomMapsFile_Test_vtable {
        destroy: OS_SignalSafeMapsParserForCustomMapsFile_Test::dtor,
        delete: |p0| unsafe {
            OS_SignalSafeMapsParserForCustomMapsFile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OS_SignalSafeMapsParserForCustomMapsFile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OS_SignalSafeMapsParserForCustomMapsFile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const OS_SignalSafeMapsParserForCustomMapsFile_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test assumes a 64-bit architecture due to the 64-bit addresses.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let fp = tmpfile();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_168_6fdf1::<_IO_FILE>(fp),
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fp".as_ptr(),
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
        let valid_content: *const i8 = c"123456000000-123456001000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n123456100000-123456200000 r--p 00000000 103:104 22                       /usr/local/bin/node\n123456300000-123456302000 rw-p 00000000 00:00 0                          [heap]\n123456400000-123458400000 rw-p 00000000 00:00 0\n123458500000-123458501000 -w-- 00000000 00:00 0\n123458600000-123458610000 --x- 00000000 00:00 0\n123458700000-123458703000 -wx- 00000000 00:00 0\n123458800000-123458900000 ---p 00000000 00:00 0\n".as_ptr();
        rt::fprintf(fp, c"%s".as_ptr(), rt::va!(valid_content));
        // Add a truncated line at the end.
        rt::fprintf(fp, c"00000000-12345678 r--p".as_ptr(), rt::va!());
        rewind(fp);
        rt::local!(parser, SignalSafeMapsParser);
        SignalSafeMapsParser::ctor(parser, fileno(fp), false);
        let _parser = rt::guard(parser);
        // 1. File backed (4KB)
        let mut region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456000000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123456000000,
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456001000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123456001000,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, basic_string<i8>);
                EqHelper::Compare_string_ref::<5>(
                    &raw mut gtest_ar,
                    c"std::string(region->raw_permissions)".as_ptr(),
                    c"\"r-xp\"".as_ptr(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_15.p(),
                            &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region))
                                .raw_permissions as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_15.live()
                    },
                    rt::literal(b"r-xp\0"),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadExecute".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kReadExecute,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"region->offset".as_ptr(),
                c"0x00026000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).offset,
                &0x00026000,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->dev".as_ptr(),
                c"gnu_dev_makedev (0xfe, 0x01)".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).dev,
                &gnu_dev_makedev(0xfe, 1),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"region->inode".as_ptr(),
                c"12583839u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).inode,
                &12583839,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"".as_ptr(),
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).pathname
                    as *const i8,
                c"/lib/x86_64-linux-gnu/libc-2.33.so".as_ptr(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // 2. Large dev (1MB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456100000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123456100000,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456200000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123456200000,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_44, basic_string<i8>);
                EqHelper::Compare_string_ref::<5>(
                    &raw mut gtest_ar,
                    c"std::string(region->raw_permissions)".as_ptr(),
                    c"\"r--p\"".as_ptr(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_44.p(),
                            &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region))
                                .raw_permissions as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_44.live()
                    },
                    rt::literal(b"r--p\0"),
                );
            }
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kRead".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kRead,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->dev".as_ptr(),
                c"gnu_dev_makedev (0x103, 0x104)".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).dev,
                &gnu_dev_makedev(0x103, 0x104),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"region->inode".as_ptr(),
                c"22u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).inode,
                &22,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"/usr/local/bin/node\"".as_ptr(),
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).pathname
                    as *const i8,
                c"/usr/local/bin/node".as_ptr(),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        // 3. Heap (8KB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_63, basic_string<i8>);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_62.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_63.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_63.live()
                        }),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456300000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123456300000,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456302000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123456302000,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadWrite".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kReadWrite,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"[heap]\"".as_ptr(),
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).pathname
                    as *const i8,
                c"[heap]".as_ptr(),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        // 4. Anonymous (32MB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_79, basic_string<i8>);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_78.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_79.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_79.live()
                        }),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456400000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123456400000,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458400000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123458400000,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadWrite".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kReadWrite,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"\"".as_ptr(),
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).pathname
                    as *const i8,
                rt::EMPTY.as_ptr(),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        // 5. Write only (4KB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_95, basic_string<i8>);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_94.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        233,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_95.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_95.live()
                        }),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458500000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123458500000,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458501000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123458501000,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor(
                        t_101.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kWrite".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kWrite,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor(
                        t_104.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
            }
        }
        // 6. Execute only (64KB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_105, Message);
                    rt::temp!(t_108, basic_string<i8>);
                    rt::temp!(t_107, AssertHelper);
                    Message::ctor(t_105.p());
                    let a_106 = t_105.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_107.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_108.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_108.live()
                        }),
                    );
                    AssertHelper::op_assign(t_107.live(), a_106);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458600000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123458600000,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458610000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123458610000,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kExecute".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kExecute,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        // 7. WriteExecute (12KB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_121, basic_string<i8>);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_120.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        247,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_121.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_121.live()
                        }),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458700000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123458700000,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_122, Message);
                    rt::temp!(t_124, AssertHelper);
                    Message::ctor(t_122.p());
                    let a_123 = t_122.live() as *const Message;
                    AssertHelper::ctor(
                        t_124.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458703000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123458703000,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kWriteExecute".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kWriteExecute,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_128, Message);
                    rt::temp!(t_130, AssertHelper);
                    Message::ctor(t_128.p());
                    let a_129 = t_128.live() as *const Message;
                    AssertHelper::ctor(
                        t_130.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_130.live(), a_129);
                }
            }
        }
        // 8. No access (PROT_NONE) (1MB)
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_131, Message);
                    rt::temp!(t_134, basic_string<i8>);
                    rt::temp!(t_133, AssertHelper);
                    Message::ctor(t_131.p());
                    let a_132 = t_131.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_133.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_134.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_134.live()
                        }),
                    );
                    AssertHelper::op_assign(t_133.live(), a_132);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458800000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).start,
                &0x123458800000,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_135, Message);
                    rt::temp!(t_137, AssertHelper);
                    Message::ctor(t_135.p());
                    let a_136 = t_135.live() as *const Message;
                    AssertHelper::ctor(
                        t_137.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_137.live(), a_136);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458900000u".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).end,
                &0x123458900000,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_138, Message);
                    rt::temp!(t_140, AssertHelper);
                    Message::ctor(t_138.p());
                    let a_139 = t_138.live() as *const Message;
                    AssertHelper::ctor(
                        t_140.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_140.live(), a_139);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kNoAccess".as_ptr(),
                &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut region)).permissions,
                &page_permissions::kNoAccess,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        // 9. Truncated
        region = SignalSafeMapsParser::Next(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_optional_MemoryRegion_ref_0(&raw mut region),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_144, Message);
                    rt::temp!(t_147, basic_string<i8>);
                    rt::temp!(t_146, AssertHelper);
                    Message::ctor(t_144.p());
                    let a_145 = t_144.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_146.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_147.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_147.live()
                        }),
                    );
                    AssertHelper::op_assign(t_146.live(), a_145);
                }
            }
        }
        fclose(fp);
    }
}

pub static OS_SignalSafeMapsParserForCustomMapsFile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_SignalSafeMapsParserForCustomMapsFile_Test_test_info_() {
    *OS_SignalSafeMapsParserForCustomMapsFile_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c291);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignalSafeMapsParserForCustomMapsFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_c291::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_SignalSafeMapsParserForCustomMapsFile_Test>>(
                    TestFactoryImpl::<OS_SignalSafeMapsParserForCustomMapsFile_Test>::internal_new_51cc6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OS_SignalSafeMapsParserForCustomMapsFile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserCustomName_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OS_SignalSafeMapsParserCustomName_Test_vtable {
    pub destroy: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test),
    pub delete: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test),
    pub SetUp: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test),
    pub TearDown: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test),
    pub TestBody: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test),
    pub Setup: unsafe fn(*mut OS_SignalSafeMapsParserCustomName_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OS_SignalSafeMapsParserCustomName_Test_VTABLE: rt::Const<(
    rt::VTable<OS_SignalSafeMapsParserCustomName_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OS_SignalSafeMapsParserCustomName_Test_vtable {
        destroy: OS_SignalSafeMapsParserCustomName_Test::dtor,
        delete: |p0| unsafe {
            OS_SignalSafeMapsParserCustomName_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OS_SignalSafeMapsParserCustomName_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OS_SignalSafeMapsParserCustomName_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OS_SignalSafeMapsParserCustomName_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(vas, VirtualAddressSpace);
        VirtualAddressSpace::ctor(vas);
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::CanAllocateSubspaces(vas) {
            return;
        }
        let kName: *const i8 = c"v8-test-name".as_ptr();
        let mut subspace = VirtualAddressSpace::AllocateSubspace(
            vas,
            0,
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
            page_permissions::kReadWrite,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let _subspace = rt::guard(&raw mut subspace);
        // If we can't allocate a subspace, we can't run this test.
        if !subspace.to_bool() {
            return;
        }
        // If setting the name fails (e.g. due to missing kernel support for custom
        // names), we can't run this test.
        if {
            rt::temp!(t_2, basic_string<i8>);
            let this_1 = subspace.op_arrow();
            !((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetName)(this_1, {
                <basic_string<i8>>::ctor_0(t_2.p(), kName, rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        } {
            return;
        }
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        let mut found = false;
        loop {
            let mut entry = SignalSafeMapsParser::Next(parser);
            if !__Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(&raw const entry) {
                break;
            }
            if !strstr_i8_ptr_i8_ptr_f5909(
                &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).pathname
                    as *mut i8,
                kName,
            )
            .is_null()
            {
                found = true;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"entry->start".as_ptr(),
                        c"subspace->base()".as_ptr(),
                        &raw const (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start,
                        &crate::include::v8_platform::VirtualAddressSpace::base(subspace.op_arrow()),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                291,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                break;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(found),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size_: 55,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found".as_ptr(),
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
    }
}

pub static OS_SignalSafeMapsParserCustomName_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OS_SignalSafeMapsParserCustomName_Test_test_info_() {
    *OS_SignalSafeMapsParserCustomName_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8ee9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SignalSafeMapsParserCustomName".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        267,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    267,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    267,
                ),
                unique_ptr_8ee9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<OS_SignalSafeMapsParserCustomName_Test>>(
                        TestFactoryImpl::<OS_SignalSafeMapsParserCustomName_Test>::internal_new_fc532(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl OS_SignalSafeMapsParserCustomName_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTest {
    pub base_Thread: Thread,
    pub base_Test: Test,
    /// Older versions of Android have fewer TLS slots (nominally 64, but the
    /// system uses "about 5 of them" itself).
    pub keys_: [i32; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTest_vtable {
    pub destroy: unsafe fn(*mut ThreadLocalStorageTest),
    pub delete: unsafe fn(*mut ThreadLocalStorageTest),
    pub Run: unsafe fn(*mut ThreadLocalStorageTest),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadLocalStorageTest),
    pub Dispatch: unsafe fn(*mut ThreadLocalStorageTest),
}

pub static ThreadLocalStorageTest_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalStorageTest_vtable>,
    rt::VTable<Test_vtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ThreadLocalStorageTest_vtable {
                destroy: ThreadLocalStorageTest::dtor,
                delete: |p0| unsafe {
                    ThreadLocalStorageTest::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                Run: ThreadLocalStorageTest::Run,
                NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
                Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(ThreadLocalStorageTest, base_Test) as isize),
            type_info: std::ptr::null(),
            slots: Test_vtable {
                destroy: |p0| unsafe {
                    ThreadLocalStorageTest::dtor((p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_Test))
                        as *mut ThreadLocalStorageTest)
                },
                delete: |p0| unsafe {
                    ThreadLocalStorageTest::dtor((p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_Test))
                        as *mut ThreadLocalStorageTest);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_Test)) as *mut rt::c_void
                    );
                },
                SetUp: |p0| unsafe { Test::SetUp(p0) },
                TearDown: |p0| unsafe { Test::TearDown(p0) },
                TestBody: |p0| rt::pure_virtual(),
                Setup: |p0| unsafe { Test::Setup(p0) },
            },
        },
    ));

impl ThreadLocalStorageTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadLocalStorageTest".as_ptr(), 0));
        Test::ctor(&raw mut (*this).base_Test);
        (*this).base_Thread.vptr = &raw const ThreadLocalStorageTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Test.vptr = &raw const ThreadLocalStorageTest_VTABLE.0.1.slots as *const rt::Table;
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            *(&raw mut (*this).keys_ as *mut i32).add(i) = Thread::CreateThreadLocalKey();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_Thread.vptr = &raw const ThreadLocalStorageTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_Test.vptr = &raw const ThreadLocalStorageTest_VTABLE.0.1.slots as *const rt::Table;
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            Thread::DeleteThreadLocalKey(*(&raw mut (*this).keys_ as *mut i32).add(i));
            i += 1;
        }
        Test::dtor(&raw mut (*this).base_Test);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            rt::check!(
                !Thread::HasThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
                V8_Fatal,
                c"!Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            Thread::SetThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i), Self::GetValue(i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            rt::check!(
                Thread::HasThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
                V8_Fatal,
                c"Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            let _cmp = CmpEQImpl_void_ptr_void_ptr(
                Self::GetValue(i),
                Thread::GetThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"GetValue(i) == Thread::GetThreadLocal(keys_[i])");
            let _cmp = CmpEQImpl_void_ptr_void_ptr(
                Self::GetValue(i),
                Thread::GetExistingThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"GetValue(i) == Thread::GetExistingThreadLocal(keys_[i])");
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            Thread::SetThreadLocal(
                *(&raw mut (*this).keys_ as *mut i32).add(i),
                Self::GetValue(rt::len(&raw const (*this).keys_) - i - 1),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            rt::check!(
                Thread::HasThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
                V8_Fatal,
                c"Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).keys_) {
            let _cmp = CmpEQImpl_void_ptr_void_ptr(
                Self::GetValue(rt::len(&raw const (*this).keys_) - i - 1),
                Thread::GetThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetThreadLocal(keys_[i])"
            );
            let _cmp = CmpEQImpl_void_ptr_void_ptr(
                Self::GetValue(rt::len(&raw const (*this).keys_) - i - 1),
                Thread::GetExistingThreadLocal(*(&raw mut (*this).keys_ as *mut i32).add(i)),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetExistingThreadLocal(keys_[i])"
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn GetValue(x: usize) -> *mut rt::c_void { x.wrapping_add(1) as *mut rt::c_void }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTest_DoTest_Test {
    pub base: ThreadLocalStorageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTest_DoTest_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
    pub delete: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
    pub Run: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
    pub Dispatch: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
    pub TestBody: unsafe fn(*mut ThreadLocalStorageTest_DoTest_Test),
}

pub static ThreadLocalStorageTest_DoTest_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalStorageTest_DoTest_Test_vtable>,
    rt::VTable<Test_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadLocalStorageTest_DoTest_Test_vtable {
            destroy: ThreadLocalStorageTest_DoTest_Test::dtor,
            delete: |p0| unsafe {
                ThreadLocalStorageTest_DoTest_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { ThreadLocalStorageTest::Run(p0 as *mut ThreadLocalStorageTest) },
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
            TestBody: ThreadLocalStorageTest_DoTest_Test::TestBody,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ThreadLocalStorageTest_DoTest_Test, base.base_Test) as isize),
        type_info: std::ptr::null(),
        slots: Test_vtable {
            destroy: |p0| unsafe {
                ThreadLocalStorageTest_DoTest_Test::dtor(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest_DoTest_Test, base.base_Test))
                        as *mut ThreadLocalStorageTest_DoTest_Test,
                )
            },
            delete: |p0| unsafe {
                ThreadLocalStorageTest_DoTest_Test::dtor(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest_DoTest_Test, base.base_Test))
                        as *mut ThreadLocalStorageTest_DoTest_Test,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest_DoTest_Test, base.base_Test))
                        as *mut rt::c_void,
                );
            },
            SetUp: |p0| unsafe { Test::SetUp(p0) },
            TearDown: |p0| unsafe { Test::TearDown(p0) },
            TestBody: |p0| unsafe {
                ThreadLocalStorageTest_DoTest_Test::TestBody(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest_DoTest_Test, base.base_Test))
                        as *mut ThreadLocalStorageTest_DoTest_Test,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0) },
        },
    },
));

impl ThreadLocalStorageTest_DoTest_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadLocalStorageTest::Run(this as *mut ThreadLocalStorageTest);
        rt::check!(Thread::Start(this as *mut Thread), V8_Fatal, c"Start()");
        Thread::Join(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadLocalStorageTest::ctor(this as *mut ThreadLocalStorageTest);
        (*this).base.base_Thread.vptr =
            &raw const ThreadLocalStorageTest_DoTest_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Test.vptr =
            &raw const ThreadLocalStorageTest_DoTest_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static ThreadLocalStorageTest_DoTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadLocalStorageTest_DoTest_Test_test_info_() {
    *ThreadLocalStorageTest_DoTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadLocalStorageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            GetTypeId_ThreadLocalStorageTest(),
            SuiteApiResolver::<ThreadLocalStorageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<ThreadLocalStorageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_fc27::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadLocalStorageTest_DoTest_Test>>(TestFactoryImpl::<
                    ThreadLocalStorageTest_DoTest_Test,
                >::internal_new_0894e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadLocalStorageTest_DoTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadLocalStorageTest::dtor(this as *mut ThreadLocalStorageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_GetStackStart_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_GetStackStart_Test_vtable {
    pub destroy: unsafe fn(*mut StackTest_GetStackStart_Test),
    pub delete: unsafe fn(*mut StackTest_GetStackStart_Test),
    pub SetUp: unsafe fn(*mut StackTest_GetStackStart_Test),
    pub TearDown: unsafe fn(*mut StackTest_GetStackStart_Test),
    pub TestBody: unsafe fn(*mut StackTest_GetStackStart_Test),
    pub Setup: unsafe fn(*mut StackTest_GetStackStart_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackTest_GetStackStart_Test_VTABLE: rt::Const<(rt::VTable<StackTest_GetStackStart_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTest_GetStackStart_Test_vtable {
            destroy: StackTest_GetStackStart_Test::dtor,
            delete: |p0| unsafe {
                StackTest_GetStackStart_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StackTest_GetStackStart_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StackTest_GetStackStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StackTest_GetStackStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_StackSlot(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"Stack::GetStackStart()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Stack::GetStackStart(),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static StackTest_GetStackStart_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackTest_GetStackStart_Test_test_info_() {
    *StackTest_GetStackStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ccd3_3ccd3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetStackStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                358,
            ),
            __Cr_unique_ptr_ccd3_3ccd3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackTest_GetStackStart_Test>>(TestFactoryImpl::<
                    StackTest_GetStackStart_Test,
                >::internal_new_5922a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackTest_GetStackStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_GetCurrentStackPosition_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_GetCurrentStackPosition_Test_vtable {
    pub destroy: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test),
    pub delete: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test),
    pub SetUp: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test),
    pub TearDown: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test),
    pub TestBody: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test),
    pub Setup: unsafe fn(*mut StackTest_GetCurrentStackPosition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackTest_GetCurrentStackPosition_Test_VTABLE: rt::Const<(
    rt::VTable<StackTest_GetCurrentStackPosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTest_GetCurrentStackPosition_Test_vtable {
        destroy: StackTest_GetCurrentStackPosition_Test::dtor,
        delete: |p0| unsafe {
            StackTest_GetCurrentStackPosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackTest_GetCurrentStackPosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackTest_GetCurrentStackPosition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StackTest_GetCurrentStackPosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_mutrtcvoid_StackSlot(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"Stack::GetCurrentStackPosition()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Stack::GetCurrentStackPosition(),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static StackTest_GetCurrentStackPosition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackTest_GetCurrentStackPosition_Test_test_info_() {
    *StackTest_GetCurrentStackPosition_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4f44);
            <basic_string<i8>>::ctor_0(t_1.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCurrentStackPosition".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        360,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    360,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    360,
                ),
                unique_ptr_4f44::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackTest_GetCurrentStackPosition_Test>>(
                        TestFactoryImpl::<StackTest_GetCurrentStackPosition_Test>::internal_new_4d46b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StackTest_GetCurrentStackPosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_StackVariableInBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTest_StackVariableInBounds_Test_vtable {
    pub destroy: unsafe fn(*mut StackTest_StackVariableInBounds_Test),
    pub delete: unsafe fn(*mut StackTest_StackVariableInBounds_Test),
    pub SetUp: unsafe fn(*mut StackTest_StackVariableInBounds_Test),
    pub TearDown: unsafe fn(*mut StackTest_StackVariableInBounds_Test),
    pub TestBody: unsafe fn(*mut StackTest_StackVariableInBounds_Test),
    pub Setup: unsafe fn(*mut StackTest_StackVariableInBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackTest_StackVariableInBounds_Test_VTABLE: rt::Const<(
    rt::VTable<StackTest_StackVariableInBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTest_StackVariableInBounds_Test_vtable {
        destroy: StackTest_StackVariableInBounds_Test::dtor,
        delete: |p0| unsafe {
            StackTest_StackVariableInBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackTest_StackVariableInBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackTest_StackVariableInBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StackTest_StackVariableInBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut dummy = std::ptr::null_mut::<rt::c_void>();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetStackStart())".as_ptr(),
                c"Stack::GetCurrentStackPosition()".as_ptr(),
                &Stack::GetStackStart().to_void_ptr(),
                &Stack::GetCurrentStackPosition(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetStackStart())".as_ptr(),
                c"Stack::GetRealStackAddressForSlot(&dummy)".as_ptr(),
                &Stack::GetStackStart().to_void_ptr(),
                &Stack::GetRealStackAddressForSlot(Stack_StackSlot::new(&raw mut dummy as *mut rt::c_void)),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetCurrentStackPosition())".as_ptr(),
                c"Stack::GetRealStackAddressForSlot(&dummy)".as_ptr(),
                &Stack::GetCurrentStackPosition().to_void_ptr(),
                &Stack::GetRealStackAddressForSlot(Stack_StackSlot::new(&raw mut dummy as *mut rt::c_void)),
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StackTest_StackVariableInBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackTest_StackVariableInBounds_Test_test_info_() {
    *StackTest_StackVariableInBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dee1_7dee1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackVariableInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    365,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                365,
            ),
            __Cr_unique_ptr_dee1_7dee1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StackTest_StackVariableInBounds_Test>>(TestFactoryImpl::<
                        StackTest_StackVariableInBounds_Test,
                    >::internal_new_b6421(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackTest_StackVariableInBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTest_SetDataReadOnly_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTest_SetDataReadOnly_Test_vtable {
    pub destroy: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test),
    pub delete: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test),
    pub SetUp: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test),
    pub TearDown: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test),
    pub TestBody: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test),
    pub Setup: unsafe fn(*mut SetDataReadOnlyTest_SetDataReadOnly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SetDataReadOnlyTest_SetDataReadOnly_Test_VTABLE: rt::Const<(
    rt::VTable<SetDataReadOnlyTest_SetDataReadOnly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetDataReadOnlyTest_SetDataReadOnly_Test_vtable {
        destroy: SetDataReadOnlyTest_SetDataReadOnly_Test::dtor,
        delete: |p0| unsafe {
            SetDataReadOnlyTest_SetDataReadOnly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SetDataReadOnlyTest_SetDataReadOnly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SetDataReadOnlyTest_SetDataReadOnly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SetDataReadOnlyTest_SetDataReadOnly_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        const { assert!(size_of::<SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_TestData>() == kMaxPageSize) };
        (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).x = 25;
        (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).y = 41;
        OS::SetDataReadOnly(
            SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p() as *mut rt::c_void,
            size_of::<SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_TestData>(),
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(25, (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).x);
        rt::check!(_cmp, V8_Fatal, c"25 == test_data.x");
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(41, (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).y);
        rt::check!(_cmp, V8_Fatal, c"41 == test_data.y");
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"test_data.x = 1".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        393,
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
                                (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).x = 1;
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
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        393,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(
                        c"test_data.y = 0".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                            t_5.live()
                        },
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        394,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                (*SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_test_data.p()).y = 0;
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        394,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
            break;
        }
    }
}

pub static SetDataReadOnlyTest_SetDataReadOnly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SetDataReadOnlyTest_SetDataReadOnly_Test_test_info_() {
    *SetDataReadOnlyTest_SetDataReadOnly_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8230);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SetDataReadOnlyTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SetDataReadOnly".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        378,
                    );
                    t_2.live()
                },
                GetTypeId_Test(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    378,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    378,
                ),
                unique_ptr_8230::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SetDataReadOnlyTest_SetDataReadOnly_Test>>(
                        TestFactoryImpl::<SetDataReadOnlyTest_SetDataReadOnly_Test>::internal_new_591ec(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SetDataReadOnlyTest_SetDataReadOnly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTest_SetDataReadOnly_Test_TestBody_TestData {
    pub x: i32,
    pub y: i32,
    pub pad_8: [u8; 16376],
}

pub static sp_addr: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn GetStackPointerCallback(info: *const FunctionCallbackInfo<Value>) {
    *sp_addr.p() = rt::stack_pointer();
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    ReturnValue::<Value>::Set_T::<Integer>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Integer::NewFromUnsigned(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            *sp_addr.p() as u32,
        ),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_StackAlignment_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTest_StackAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTest_StackAlignment_Test),
    pub delete: unsafe fn(*mut PlatformTest_StackAlignment_Test),
    pub SetUp: unsafe fn(*mut PlatformTest_StackAlignment_Test),
    pub TearDown: unsafe fn(*mut PlatformTest_StackAlignment_Test),
    pub TestBody: unsafe fn(*mut PlatformTest_StackAlignment_Test),
    pub Setup: unsafe fn(*mut PlatformTest_StackAlignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTest_StackAlignment_Test_VTABLE: rt::Const<(rt::VTable<PlatformTest_StackAlignment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTest_StackAlignment_Test_vtable {
            destroy: PlatformTest_StackAlignment_Test::dtor,
            delete: |p0| unsafe {
                PlatformTest_StackAlignment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PlatformTest_StackAlignment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PlatformTest_StackAlignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTest_StackAlignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global_template = ObjectTemplate::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            c"get_stack_pointer".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                Some(GetStackPointerCallback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        TestWithIsolate::TryRunJS(
            this as *mut TestWithIsolate,
            c"function foo() {  return get_stack_pointer();}".as_ptr(),
        );
        let global_object = Context::Global(Local::<Context>::op_arrow(&raw const context));
        let foo = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const global_object),
                Isolate::GetCurrentContext(TestWithIsolate::isolate(this as *const TestWithIsolate)),
                Local::<Value>::new_T_373::<String_>(TestWithIsolate::NewString(
                    this as *mut TestWithIsolate,
                    c"foo".as_ptr(),
                )),
            ),
        ));
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const foo),
            Isolate::GetCurrentContext(TestWithIsolate::isolate(this as *const TestWithIsolate)),
            Local::<Value>::new_T_373::<Object>(global_object),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            0,
            rt::rem(
                Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                    Local::<Value>::op_arrow(&raw const result),
                    Isolate::GetCurrentContext(TestWithIsolate::isolate(this as *const TestWithIsolate)),
                )),
                OS::ActivationFrameAlignment() as u32,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0u == result->Uint32Value(isolate()->GetCurrentContext()).FromJust() % base::OS::ActivationFrameAlignment()");
    }
}

pub static PlatformTest_StackAlignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTest_StackAlignment_Test_test_info_() {
    *PlatformTest_StackAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b2aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                413,
            ),
            unique_ptr_b2aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTest_StackAlignment_Test>>(TestFactoryImpl::<
                    PlatformTest_StackAlignment_Test,
                >::internal_new_e04c6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTest_StackAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}
