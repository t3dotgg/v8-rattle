// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/platform-unittest.cc

use crate::imports::{fclose, fileno, fwrite, getpid, k_array, rewind, test_data, tmpfile};
use crate::include::v8_platform;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_platform::{PageAllocatorPermission, PagePermissions, SharedMemoryHandle, VirtualAddressSpaceVtable};
use crate::include::v8_primitive::Integer;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrI32, UniquePtrOSGetCurrentProcessIdTest, UniquePtrOSGetRandomMmapAddrTest,
    UniquePtrOSGetSharedLibraryAddressesTest, UniquePtrOSRemapPagesTest, UniquePtrOSSignalSafeMapsParserCustomNameTest,
    UniquePtrOSSignalSafeMapsParserForCurrentProcessTest, UniquePtrOSSignalSafeMapsParserForCustomMapsFileTest,
    UniquePtrPlatformTestStackAlignmentTest, UniquePtrSetDataReadOnlyTestSetDataReadOnlyTest,
    UniquePtrStackTestGetCurrentStackPositionTest, UniquePtrStackTestGetStackStartTest,
    UniquePtrStackTestStackVariableInBoundsTest, UniquePtrThreadLocalStorageTestDoTestTest,
    UniquePtrVirtualAddressSpace, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::string::{CharTraitsI8, basic_string, strstr};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorSharedLibraryAddress;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::lib::x86_64_linux_gnu::sys::sysmacros::gnu_dev_makedev;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_eq, check_eq_2, cmp_eq_impl_void, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::base::platform::platform::{MemoryPermission, OS, Stack, StackSlot, Thread, ThreadOptions};
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser, get_shared_library_addresses};
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_void, cmp_helper_le_usize, cmp_helper_le_void, cmp_helper_lt_usize_usize, cmp_helper_ne_stack_slot,
    cmp_helper_ne_void_mutrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_isolate_scope_mixin, get_type_id_thread_local_storage_test,
};
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, cmp_helper_streq, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;

pub const MAX_PAGE_SIZE: usize = 16384;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetCurrentProcessIdTest {
    pub base: Test,
}

impl OSGetCurrentProcessIdTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"static_cast<int>(getpid())".as_ptr(),
                c"OS::GetCurrentProcessId()".as_ptr(),
                &getpid(),
                &OS::get_current_process_id(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrOSGetCurrentProcessIdTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"GetCurrentProcessId".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    51,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                    51,
                ),
                UniquePtrOSGetCurrentProcessIdTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<OSGetCurrentProcessIdTest>>(
                        TestFactoryImplVtable::<OSGetCurrentProcessIdTest>::new_os_get_current_process_id_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl OSGetCurrentProcessIdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OS_GET_CURRENT_PROCESS_ID_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetCurrentProcessIdTestVtable {
    pub destroy: unsafe fn(*mut OSGetCurrentProcessIdTest),
    pub delete: unsafe fn(*mut OSGetCurrentProcessIdTest),
    pub set_up: unsafe fn(*mut OSGetCurrentProcessIdTest),
    pub tear_down: unsafe fn(*mut OSGetCurrentProcessIdTest),
    pub test_body: unsafe fn(*mut OSGetCurrentProcessIdTest),
    pub setup: unsafe fn(*mut OSGetCurrentProcessIdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_GET_CURRENT_PROCESS_ID_TEST_VTABLE: rt::Const<(rt::VTable<OSGetCurrentProcessIdTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OSGetCurrentProcessIdTestVtable {
            destroy: OSGetCurrentProcessIdTest::destroy,
            delete: |p0| unsafe {
                OSGetCurrentProcessIdTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OSGetCurrentProcessIdTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSRemapPagesTest {
    pub base: Test,
}

impl OSRemapPagesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let size = OS::allocate_page_size();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(size <= MAX_PAGE_SIZE),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"size <= kMaxPageSize".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let data = k_array.p() as *const rt::c_void;
        // Target mapping.
        let remapped_data = OS::allocate(
            std::ptr::null_mut::<rt::c_void>(),
            size,
            OS::allocate_page_size(),
            MemoryPermission::ReadWrite,
            optional::<SharedMemoryHandle>::from_nullopt_t(NULLOPT),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<rt::c_void>(remapped_data),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"remapped_data".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(OS::remap_pages(
                        data,
                        size,
                        remapped_data,
                        MemoryPermission::ReadExecute
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"OS::RemapPages(data, size, remapped_data, OS::MemoryPermission::kReadExecute)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"memcmp(remapped_data, data, size)".as_ptr(),
                &0,
                &rt::memcmp(remapped_data, data, size),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        OS::free(remapped_data, size);
    }
}

pub static OS_REMAP_PAGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_remap_pages_test_test_info() {
    *OS_REMAP_PAGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSRemapPagesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemapPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrOSRemapPagesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OSRemapPagesTest>>(TestFactoryImplVtable::<
                    OSRemapPagesTest,
                >::new_os_remap_pages_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSRemapPagesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OS_REMAP_PAGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSRemapPagesTestVtable {
    pub destroy: unsafe fn(*mut OSRemapPagesTest),
    pub delete: unsafe fn(*mut OSRemapPagesTest),
    pub set_up: unsafe fn(*mut OSRemapPagesTest),
    pub tear_down: unsafe fn(*mut OSRemapPagesTest),
    pub test_body: unsafe fn(*mut OSRemapPagesTest),
    pub setup: unsafe fn(*mut OSRemapPagesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_REMAP_PAGES_TEST_VTABLE: rt::Const<(rt::VTable<OSRemapPagesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OSRemapPagesTestVtable {
            destroy: OSRemapPagesTest::destroy,
            delete: |p0| unsafe {
                OSRemapPagesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OSRemapPagesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetRandomMmapAddrTest {
    pub base: Test,
}

impl OSGetRandomMmapAddrTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(allocator = PageAllocator::construct());
        let commit_page_size = PageAllocator::commit_page_size(allocator);
        let alloc_page_size = PageAllocator::allocate_page_size(allocator);
        // Large enough (> 10 MB icudtl.dat) that a hint near UINTPTR_MAX on 32-bit
        // builds would overflow TASK_SIZE and cause mmap() to fail with EINVAL.
        let large_alloc_size: usize = 64 * 1024 * 1024;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"kLargeAllocSize % alloc_page_size".as_ptr(),
                &0,
                &rt::rem(large_alloc_size, alloc_page_size),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        for _ in 0..256i32 {
            let hint = PageAllocator::get_random_mmap_addr(allocator);
            let addr = hint as usize;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"addr % commit_page_size".as_ptr(),
                    &0,
                    &rt::rem(addr, commit_page_size),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            95,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_le_usize(
                    &raw mut gtest_ar,
                    c"addr".as_ptr(),
                    c"std::numeric_limits<uintptr_t>::max() - kMinHeadroom".as_ptr(),
                    &raw const addr,
                    &(usize::MAX - 256 * 1024 * 1024),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            96,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let pages = PageAllocator::allocate_pages(
                allocator,
                hint,
                large_alloc_size,
                alloc_page_size,
                PageAllocatorPermission::NoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_void_mutrtcvoid(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"pages".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const pages,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(PageAllocator::free_pages(
                            allocator,
                            pages,
                            large_alloc_size
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                __size: 55,
                                _of: std::marker::PhantomData,
                            },
                            101,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"allocator.FreePages(pages, kLargeAllocSize)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static OS_GET_RANDOM_MMAP_ADDR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_get_random_mmap_addr_test_test_info() {
    *OS_GET_RANDOM_MMAP_ADDR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSGetRandomMmapAddrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetRandomMmapAddr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrOSGetRandomMmapAddrTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<OSGetRandomMmapAddrTest>>(TestFactoryImplVtable::<
                        OSGetRandomMmapAddrTest,
                    >::new_os_get_random_mmap_addr_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSGetRandomMmapAddrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OS_GET_RANDOM_MMAP_ADDR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetRandomMmapAddrTestVtable {
    pub destroy: unsafe fn(*mut OSGetRandomMmapAddrTest),
    pub delete: unsafe fn(*mut OSGetRandomMmapAddrTest),
    pub set_up: unsafe fn(*mut OSGetRandomMmapAddrTest),
    pub tear_down: unsafe fn(*mut OSGetRandomMmapAddrTest),
    pub test_body: unsafe fn(*mut OSGetRandomMmapAddrTest),
    pub setup: unsafe fn(*mut OSGetRandomMmapAddrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_GET_RANDOM_MMAP_ADDR_TEST_VTABLE: rt::Const<(rt::VTable<OSGetRandomMmapAddrTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OSGetRandomMmapAddrTestVtable {
            destroy: OSGetRandomMmapAddrTest::destroy,
            delete: |p0| unsafe {
                OSGetRandomMmapAddrTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OSGetRandomMmapAddrTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetSharedLibraryAddressesTest {
    pub base: Test,
}

impl OSGetSharedLibraryAddressesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let fp = tmpfile();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<IOFILE>(fp),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fp".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let contents: *const i8 = c"12340000-12345000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n12365000-12376000 rw-p 00000000 00:00 0    [heap]\n12430000-12435000 r-xp 00062000 fe:01 12583839 /path/to/SomeApplication.apk\n".as_ptr();
        let length: usize = rt::strlen(contents);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"fwrite(contents, 1, length, fp)".as_ptr(),
                c"length".as_ptr(),
                &fwrite(contents as *const rt::c_void, 1, length, fp),
                &raw const length,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rewind(fp);
        rt::object!(VectorSharedLibraryAddress, shared_library_addresses = get_shared_library_addresses(fp));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"shared_library_addresses.size()".as_ptr(),
                c"2u".as_ptr(),
                &VectorSharedLibraryAddress::size(shared_library_addresses),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 35]>(
                &raw mut gtest_ar,
                c"shared_library_addresses[0].library_path".as_ptr(),
                c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"".as_ptr(),
                &raw const (*VectorSharedLibraryAddress::index(shared_library_addresses, 0)).library_path,
                rt::literal(b"/lib/x86_64-linux-gnu/libc-2.33.so\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"shared_library_addresses[0].start".as_ptr(),
                c"0x12340000u - 0x26000".as_ptr(),
                &raw const (*VectorSharedLibraryAddress::index(shared_library_addresses, 0)).start,
                &(0x12340000 - 0x26000),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string<i8>, [i8; 29]>(
                &raw mut gtest_ar,
                c"shared_library_addresses[1].library_path".as_ptr(),
                c"\"/path/to/SomeApplication.apk\"".as_ptr(),
                &raw const (*VectorSharedLibraryAddress::index(shared_library_addresses, 1)).library_path,
                rt::literal(b"/path/to/SomeApplication.apk\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"shared_library_addresses[1].start".as_ptr(),
                c"0x12430000u - 0x62000".as_ptr(),
                &raw const (*VectorSharedLibraryAddress::index(shared_library_addresses, 1)).start,
                &(0x12430000 - 0x62000),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_get_shared_library_addresses_test_test_info() {
    *OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSGetSharedLibraryAddressesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetSharedLibraryAddresses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrOSGetSharedLibraryAddressesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OSGetSharedLibraryAddressesTest>>(
                    TestFactoryImplVtable::<OSGetSharedLibraryAddressesTest>::new_os_get_shared_library_addresses_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSGetSharedLibraryAddressesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetSharedLibraryAddressesTestVtable {
    pub destroy: unsafe fn(*mut OSGetSharedLibraryAddressesTest),
    pub delete: unsafe fn(*mut OSGetSharedLibraryAddressesTest),
    pub set_up: unsafe fn(*mut OSGetSharedLibraryAddressesTest),
    pub tear_down: unsafe fn(*mut OSGetSharedLibraryAddressesTest),
    pub test_body: unsafe fn(*mut OSGetSharedLibraryAddressesTest),
    pub setup: unsafe fn(*mut OSGetSharedLibraryAddressesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_VTABLE: rt::Const<
    (rt::VTable<OSGetSharedLibraryAddressesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OSGetSharedLibraryAddressesTestVtable {
        destroy: OSGetSharedLibraryAddressesTest::destroy,
        delete: |p0| unsafe {
            OSGetSharedLibraryAddressesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OSGetSharedLibraryAddressesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCurrentProcessTest {
    pub base: Test,
}

impl OSSignalSafeMapsParserForCurrentProcessTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SignalSafeMapsParser::is_valid(parser)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut stack_var: i32 = 42;
        rt::scoped!(UniquePtrI32, heap_var = make_unique::<i32>(42));
        let stack_addr = &raw mut stack_var as usize;
        let heap_addr = heap_var.get() as usize;
        let mut found_stack = false;
        let mut found_heap = false;
        let mut found_entry = false;
        loop {
            let mut entry = SignalSafeMapsParser::next(parser);
            if !optional::<MemoryRegion>::to_bool_3(&raw const entry) {
                break;
            }
            found_entry = true;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_usize_usize(
                    &raw mut gtest_ar,
                    c"entry->start".as_ptr(),
                    c"entry->end".as_ptr(),
                    &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start,
                    &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).end,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if stack_addr >= (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start
                && stack_addr < (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).end
            {
                found_stack = true;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(matches!(
                                (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).permissions,
                                PagePermissions::ReadWrite
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                154,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"entry->permissions == PagePermissions::kReadWrite".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            if heap_addr >= (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start
                && heap_addr < (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).end
            {
                found_heap = true;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(matches!(
                                (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).permissions,
                                PagePermissions::ReadWrite
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                    __size: 55,
                                    _of: std::marker::PhantomData,
                                },
                                158,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"entry->permissions == PagePermissions::kReadWrite".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_entry),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_entry".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_stack),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_stack".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found_heap),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found_heap".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_for_current_process_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSSignalSafeMapsParserForCurrentProcessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignalSafeMapsParserForCurrentProcess".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrOSSignalSafeMapsParserForCurrentProcessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OSSignalSafeMapsParserForCurrentProcessTest>>(TestFactoryImplVtable::<OSSignalSafeMapsParserForCurrentProcessTest>::new_os_signal_safe_maps_parser_for_current_process_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSSignalSafeMapsParserForCurrentProcessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCurrentProcessTestVtable {
    pub destroy: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest),
    pub delete: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest),
    pub set_up: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest),
    pub tear_down: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest),
    pub test_body: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest),
    pub setup: unsafe fn(*mut OSSignalSafeMapsParserForCurrentProcessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_VTABLE: rt::Const<(
    rt::VTable<OSSignalSafeMapsParserForCurrentProcessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OSSignalSafeMapsParserForCurrentProcessTestVtable {
        destroy: OSSignalSafeMapsParserForCurrentProcessTest::destroy,
        delete: |p0| unsafe {
            OSSignalSafeMapsParserForCurrentProcessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OSSignalSafeMapsParserForCurrentProcessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This test assumes a 64-bit architecture due to the 64-bit addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCustomMapsFileTest {
    pub base: Test,
}

impl OSSignalSafeMapsParserForCustomMapsFileTest {
    pub unsafe fn test_body(this: *mut Self) {
        let fp = tmpfile();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<IOFILE>(fp),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fp".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let valid_content: *const i8 = c"123456000000-123456001000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n123456100000-123456200000 r--p 00000000 103:104 22                       /usr/local/bin/node\n123456300000-123456302000 rw-p 00000000 00:00 0                          [heap]\n123456400000-123458400000 rw-p 00000000 00:00 0\n123458500000-123458501000 -w-- 00000000 00:00 0\n123458600000-123458610000 --x- 00000000 00:00 0\n123458700000-123458703000 -wx- 00000000 00:00 0\n123458800000-123458900000 ---p 00000000 00:00 0\n".as_ptr();
        rt::fprintf(fp, c"%s".as_ptr(), rt::va!(valid_content));
        // Add a truncated line at the end.
        rt::fprintf(fp, c"00000000-12345678 r--p".as_ptr(), rt::va!());
        rewind(fp);
        rt::object!(parser = SignalSafeMapsParser::construct(fileno(fp), false));
        // 1. File backed (4KB)
        let mut region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456000000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123456000000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456001000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123456001000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 5]>(
                    &raw mut gtest_ar,
                    c"std::string(region->raw_permissions)".as_ptr(),
                    c"\"r-xp\"".as_ptr(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region))
                                .raw_permissions as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    rt::literal(b"r-xp\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadExecute".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::ReadExecute,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"region->offset".as_ptr(),
                c"0x00026000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).offset,
                &0x00026000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->dev".as_ptr(),
                c"gnu_dev_makedev (0xfe, 0x01)".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).dev,
                &gnu_dev_makedev(0xfe, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"region->inode".as_ptr(),
                c"12583839u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).inode,
                &12583839,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        201,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"".as_ptr(),
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).pathname as *const i8,
                c"/lib/x86_64-linux-gnu/libc-2.33.so".as_ptr(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 2. Large dev (1MB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456100000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123456100000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456200000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123456200000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 5]>(
                    &raw mut gtest_ar,
                    c"std::string(region->raw_permissions)".as_ptr(),
                    c"\"r--p\"".as_ptr(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region))
                                .raw_permissions as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    rt::literal(b"r--p\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kRead".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::Read,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->dev".as_ptr(),
                c"gnu_dev_makedev (0x103, 0x104)".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).dev,
                &gnu_dev_makedev(0x103, 0x104),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"region->inode".as_ptr(),
                c"22u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).inode,
                &22,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"/usr/local/bin/node\"".as_ptr(),
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).pathname as *const i8,
                c"/usr/local/bin/node".as_ptr(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 3. Heap (8KB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456300000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123456300000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123456302000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123456302000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadWrite".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::ReadWrite,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"[heap]\"".as_ptr(),
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).pathname as *const i8,
                c"[heap]".as_ptr(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 4. Anonymous (32MB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123456400000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123456400000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458400000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123458400000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kReadWrite".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::ReadWrite,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"region->pathname".as_ptr(),
                c"\"\"".as_ptr(),
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).pathname as *const i8,
                rt::EMPTY.as_ptr(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 5. Write only (4KB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        233,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458500000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123458500000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458501000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123458501000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kWrite".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::Write,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 6. Execute only (64KB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458600000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123458600000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458610000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123458610000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kExecute".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::Execute,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 7. WriteExecute (12KB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        247,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458700000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123458700000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458703000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123458703000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kWriteExecute".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::WriteExecute,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 8. No access (PROT_NONE) (1MB)
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        254,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->start".as_ptr(),
                c"0x123458800000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).start,
                &0x123458800000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"region->end".as_ptr(),
                c"0x123458900000u".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).end,
                &0x123458900000,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<PagePermissions, PagePermissions>(
                &raw mut gtest_ar,
                c"region->permissions".as_ptr(),
                c"PagePermissions::kNoAccess".as_ptr(),
                &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut region)).permissions,
                &PagePermissions::NoAccess,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 9. Truncated
        region = SignalSafeMapsParser::next(parser);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(&raw mut region),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"region".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        fclose(fp);
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_for_custom_maps_file_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSSignalSafeMapsParserForCustomMapsFileTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignalSafeMapsParserForCustomMapsFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrOSSignalSafeMapsParserForCustomMapsFileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OSSignalSafeMapsParserForCustomMapsFileTest>>(TestFactoryImplVtable::<OSSignalSafeMapsParserForCustomMapsFileTest>::new_os_signal_safe_maps_parser_for_custom_maps_file_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSSignalSafeMapsParserForCustomMapsFileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test assumes a 64-bit architecture due to the 64-bit addresses.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCustomMapsFileTestVtable {
    pub destroy: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest),
    pub delete: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest),
    pub set_up: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest),
    pub tear_down: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest),
    pub test_body: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest),
    pub setup: unsafe fn(*mut OSSignalSafeMapsParserForCustomMapsFileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_VTABLE: rt::Const<(
    rt::VTable<OSSignalSafeMapsParserForCustomMapsFileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OSSignalSafeMapsParserForCustomMapsFileTestVtable {
        destroy: OSSignalSafeMapsParserForCustomMapsFileTest::destroy,
        delete: |p0| unsafe {
            OSSignalSafeMapsParserForCustomMapsFileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OSSignalSafeMapsParserForCustomMapsFileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserCustomNameTest {
    pub base: Test,
}

impl OSSignalSafeMapsParserCustomNameTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !VirtualAddressSpace::can_allocate_subspaces(vas) {
            return;
        }
        let name: *const i8 = c"v8-test-name".as_ptr();
        rt::scoped!(
            UniquePtrVirtualAddressSpace,
            subspace = VirtualAddressSpace::allocate_subspace(
                vas,
                0,
                v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
                v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*vas).base.base),
                PagePermissions::ReadWrite,
                optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
                optional::<SharedMemoryHandle>::from_nullopt_t(NULLOPT)
            )
        );
        // If we can't allocate a subspace, we can't run this test.
        if !subspace.to_bool() {
            return;
        }
        // If setting the name fails (e.g. due to missing kernel support for custom
        // names), we can't run this test.
        if {
            rt::temp!(t, basic_string<i8>);
            let object = subspace.arrow();
            !((**(object as *const *const VirtualAddressSpaceVtable)).set_name)(object, {
                <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
                t.live()
            })
        } {
            return;
        }
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SignalSafeMapsParser::is_valid(parser)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut found = false;
        loop {
            let mut entry = SignalSafeMapsParser::next(parser);
            if !optional::<MemoryRegion>::to_bool_3(&raw const entry) {
                break;
            }
            if !strstr(
                &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).pathname as *mut i8,
                name,
            )
            .is_null()
            {
                found = true;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"entry->start".as_ptr(),
                        c"subspace->base()".as_ptr(),
                        &raw const (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start,
                        &v8_platform::VirtualAddressSpace::base(subspace.arrow()),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                                291,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                break;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(found),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                            __size: 55,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"found".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_custom_name_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOSSignalSafeMapsParserCustomNameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OS".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SignalSafeMapsParserCustomName".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrOSSignalSafeMapsParserCustomNameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OSSignalSafeMapsParserCustomNameTest>>(TestFactoryImplVtable::<OSSignalSafeMapsParserCustomNameTest>::new_os_signal_safe_maps_parser_custom_name_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OSSignalSafeMapsParserCustomNameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserCustomNameTestVtable {
    pub destroy: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest),
    pub delete: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest),
    pub set_up: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest),
    pub tear_down: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest),
    pub test_body: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest),
    pub setup: unsafe fn(*mut OSSignalSafeMapsParserCustomNameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_VTABLE: rt::Const<(
    rt::VTable<OSSignalSafeMapsParserCustomNameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OSSignalSafeMapsParserCustomNameTestVtable {
        destroy: OSSignalSafeMapsParserCustomNameTest::destroy,
        delete: |p0| unsafe {
            OSSignalSafeMapsParserCustomNameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OSSignalSafeMapsParserCustomNameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTest {
    pub base_thread: Thread,
    pub base_test: Test,
    /// Older versions of Android have fewer TLS slots (nominally 64, but the
    /// system uses "about 5 of them" itself).
    pub keys: [i32; 32],
}

impl ThreadLocalStorageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadLocalStorageTest".as_ptr(), 0));
        Test::construct(&raw mut (*this).base_test);
        (*this).base_thread.vptr = &raw const THREAD_LOCAL_STORAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_test.vptr = &raw const THREAD_LOCAL_STORAGE_TEST_VTABLE.0.1.slots as *const rt::Table;
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            *(&raw mut (*this).keys as *mut i32).add(i) = Thread::create_thread_local_key();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_thread.vptr = &raw const THREAD_LOCAL_STORAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_test.vptr = &raw const THREAD_LOCAL_STORAGE_TEST_VTABLE.0.1.slots as *const rt::Table;
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            Thread::delete_thread_local_key(*(&raw mut (*this).keys as *mut i32).add(i));
            i += 1;
        }
        Test::destroy(&raw mut (*this).base_test);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            check!(
                !Thread::has_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
                c"!Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            Thread::set_thread_local(*(&raw mut (*this).keys as *mut i32).add(i), Self::get_value(i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            check!(
                Thread::has_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
                c"Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            let _cmp = cmp_eq_impl_void(
                Self::get_value(i),
                Thread::get_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
            );
            rt::check!(_cmp, v8_fatal, c"GetValue(i) == Thread::GetThreadLocal(keys_[i])");
            let _cmp = cmp_eq_impl_void(
                Self::get_value(i),
                Thread::get_existing_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
            );
            rt::check!(_cmp, v8_fatal, c"GetValue(i) == Thread::GetExistingThreadLocal(keys_[i])");
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            Thread::set_thread_local(
                *(&raw mut (*this).keys as *mut i32).add(i),
                Self::get_value(arraysize!((*this).keys) - i - 1),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            check!(
                Thread::has_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
                c"Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!((*this).keys) {
            let _cmp = cmp_eq_impl_void(
                Self::get_value(arraysize!((*this).keys) - i - 1),
                Thread::get_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetThreadLocal(keys_[i])"
            );
            let _cmp = cmp_eq_impl_void(
                Self::get_value(arraysize!((*this).keys) - i - 1),
                Thread::get_existing_thread_local(*(&raw mut (*this).keys as *mut i32).add(i)),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetExistingThreadLocal(keys_[i])"
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_value(x: usize) -> *mut rt::c_void { x.wrapping_add(1) as *mut rt::c_void }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTestVtable {
    pub destroy: unsafe fn(*mut ThreadLocalStorageTest),
    pub delete: unsafe fn(*mut ThreadLocalStorageTest),
    pub run: unsafe fn(*mut ThreadLocalStorageTest),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadLocalStorageTest),
    pub dispatch: unsafe fn(*mut ThreadLocalStorageTest),
}

pub static THREAD_LOCAL_STORAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalStorageTestVtable>,
    rt::VTable<TestVtable>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: ThreadLocalStorageTestVtable {
                destroy: ThreadLocalStorageTest::destroy,
                delete: |p0| unsafe {
                    ThreadLocalStorageTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                run: ThreadLocalStorageTest::run,
                notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
                dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(ThreadLocalStorageTest, base_test) as isize),
            type_info: std::ptr::null(),
            slots: TestVtable {
                destroy: |p0| unsafe {
                    ThreadLocalStorageTest::destroy((p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_test))
                        as *mut ThreadLocalStorageTest)
                },
                delete: |p0| unsafe {
                    ThreadLocalStorageTest::destroy((p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_test))
                        as *mut ThreadLocalStorageTest);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_test)) as *mut rt::c_void
                    );
                },
                set_up: |p0| unsafe { Test::set_up(p0) },
                tear_down: |p0| unsafe { Test::tear_down(p0) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0) },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTestDoTestTest {
    pub base: ThreadLocalStorageTest,
}

impl ThreadLocalStorageTestDoTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadLocalStorageTest::run(this as *mut ThreadLocalStorageTest);
        check!(Thread::start(this as *mut Thread), c"Start()");
        Thread::join(this as *mut Thread);
    }
}

pub static THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_local_storage_test_do_test_test_test_info() {
    *THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadLocalStorageTestDoTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadLocalStorageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_thread_local_storage_test(),
            SuiteApiResolver::<ThreadLocalStorageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<ThreadLocalStorageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                352,
            ),
            UniquePtrThreadLocalStorageTestDoTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadLocalStorageTestDoTestTest>>(TestFactoryImplVtable::<ThreadLocalStorageTestDoTestTest>::new_thread_local_storage_test_do_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadLocalStorageTestDoTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadLocalStorageTest::construct(this as *mut ThreadLocalStorageTest);
        (*this).base.base_thread.vptr =
            &raw const THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_test.vptr =
            &raw const THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadLocalStorageTest::destroy(this as *mut ThreadLocalStorageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTestDoTestTestVtable {
    pub destroy: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
    pub delete: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
    pub run: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
    pub dispatch: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
    pub test_body: unsafe fn(*mut ThreadLocalStorageTestDoTestTest),
}

pub static THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadLocalStorageTestDoTestTestVtable>,
    rt::VTable<TestVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadLocalStorageTestDoTestTestVtable {
            destroy: ThreadLocalStorageTestDoTestTest::destroy,
            delete: |p0| unsafe {
                ThreadLocalStorageTestDoTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { ThreadLocalStorageTest::run(p0 as *mut ThreadLocalStorageTest) },
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
            test_body: ThreadLocalStorageTestDoTestTest::test_body,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test) as isize),
        type_info: std::ptr::null(),
        slots: TestVtable {
            destroy: |p0| unsafe {
                ThreadLocalStorageTestDoTestTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                        as *mut ThreadLocalStorageTestDoTestTest,
                )
            },
            delete: |p0| unsafe {
                ThreadLocalStorageTestDoTestTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                        as *mut ThreadLocalStorageTestDoTestTest,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                    as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0) },
            tear_down: |p0| unsafe { Test::tear_down(p0) },
            test_body: |p0| unsafe {
                ThreadLocalStorageTestDoTestTest::test_body(
                    (p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                        as *mut ThreadLocalStorageTestDoTestTest,
                )
            },
            setup: |p0| unsafe { Test::setup(p0) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetStackStartTest {
    pub base: Test,
}

impl StackTestGetStackStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_stack_slot(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"Stack::GetStackStart()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Stack::get_stack_start(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        358,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_TEST_GET_STACK_START_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stack_test_get_stack_start_test_test_info() {
    *STACK_TEST_GET_STACK_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackTestGetStackStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetStackStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrStackTestGetStackStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackTestGetStackStartTest>>(
                    TestFactoryImplVtable::<StackTestGetStackStartTest>::new_stack_test_get_stack_start_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackTestGetStackStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STACK_TEST_GET_STACK_START_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetStackStartTestVtable {
    pub destroy: unsafe fn(*mut StackTestGetStackStartTest),
    pub delete: unsafe fn(*mut StackTestGetStackStartTest),
    pub set_up: unsafe fn(*mut StackTestGetStackStartTest),
    pub tear_down: unsafe fn(*mut StackTestGetStackStartTest),
    pub test_body: unsafe fn(*mut StackTestGetStackStartTest),
    pub setup: unsafe fn(*mut StackTestGetStackStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_TEST_GET_STACK_START_TEST_VTABLE: rt::Const<(rt::VTable<StackTestGetStackStartTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackTestGetStackStartTestVtable {
            destroy: StackTestGetStackStartTest::destroy,
            delete: |p0| unsafe {
                StackTestGetStackStartTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StackTestGetStackStartTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetCurrentStackPositionTest {
    pub base: Test,
}

impl StackTestGetCurrentStackPositionTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_stack_slot(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"Stack::GetCurrentStackPosition()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Stack::get_current_stack_position(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stack_test_get_current_stack_position_test_test_info() {
    *STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackTestGetCurrentStackPositionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCurrentStackPosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                360,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                360,
            ),
            UniquePtrStackTestGetCurrentStackPositionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackTestGetCurrentStackPositionTest>>(TestFactoryImplVtable::<StackTestGetCurrentStackPositionTest>::new_stack_test_get_current_stack_position_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackTestGetCurrentStackPositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetCurrentStackPositionTestVtable {
    pub destroy: unsafe fn(*mut StackTestGetCurrentStackPositionTest),
    pub delete: unsafe fn(*mut StackTestGetCurrentStackPositionTest),
    pub set_up: unsafe fn(*mut StackTestGetCurrentStackPositionTest),
    pub tear_down: unsafe fn(*mut StackTestGetCurrentStackPositionTest),
    pub test_body: unsafe fn(*mut StackTestGetCurrentStackPositionTest),
    pub setup: unsafe fn(*mut StackTestGetCurrentStackPositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<StackTestGetCurrentStackPositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTestGetCurrentStackPositionTestVtable {
        destroy: StackTestGetCurrentStackPositionTest::destroy,
        delete: |p0| unsafe {
            StackTestGetCurrentStackPositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackTestGetCurrentStackPositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestStackVariableInBoundsTest {
    pub base: Test,
}

impl StackTestStackVariableInBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut dummy = std::ptr::null_mut::<rt::c_void>();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_void(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetStackStart())".as_ptr(),
                c"Stack::GetCurrentStackPosition()".as_ptr(),
                &Stack::get_stack_start().to_void_ptr(),
                &Stack::get_current_stack_position(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_void(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetStackStart())".as_ptr(),
                c"Stack::GetRealStackAddressForSlot(&dummy)".as_ptr(),
                &Stack::get_stack_start().to_void_ptr(),
                &Stack::get_real_stack_address_for_slot(StackSlot::new(&raw mut dummy as *mut rt::c_void)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_void(
                &raw mut gtest_ar,
                c"static_cast<void*>(Stack::GetCurrentStackPosition())".as_ptr(),
                c"Stack::GetRealStackAddressForSlot(&dummy)".as_ptr(),
                &Stack::get_current_stack_position().to_void_ptr(),
                &Stack::get_real_stack_address_for_slot(StackSlot::new(&raw mut dummy as *mut rt::c_void)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_stack_test_stack_variable_in_bounds_test_test_info() {
    *STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStackTestStackVariableInBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackVariableInBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                365,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                365,
            ),
            UniquePtrStackTestStackVariableInBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StackTestStackVariableInBoundsTest>>(TestFactoryImplVtable::<StackTestStackVariableInBoundsTest>::new_stack_test_stack_variable_in_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackTestStackVariableInBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestStackVariableInBoundsTestVtable {
    pub destroy: unsafe fn(*mut StackTestStackVariableInBoundsTest),
    pub delete: unsafe fn(*mut StackTestStackVariableInBoundsTest),
    pub set_up: unsafe fn(*mut StackTestStackVariableInBoundsTest),
    pub tear_down: unsafe fn(*mut StackTestStackVariableInBoundsTest),
    pub test_body: unsafe fn(*mut StackTestStackVariableInBoundsTest),
    pub setup: unsafe fn(*mut StackTestStackVariableInBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<StackTestStackVariableInBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackTestStackVariableInBoundsTestVtable {
        destroy: StackTestStackVariableInBoundsTest::destroy,
        delete: |p0| unsafe {
            StackTestStackVariableInBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StackTestStackVariableInBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTestSetDataReadOnlyTest {
    pub base: Test,
}

impl SetDataReadOnlyTestSetDataReadOnlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        const { assert!(size_of::<TestData>() == MAX_PAGE_SIZE) };
        (*test_data.p()).x = 25;
        (*test_data.p()).y = 41;
        OS::set_data_read_only(test_data.p() as *mut rt::c_void, size_of::<TestData>());
        check_eq!(25, (*test_data.p()).x, c"25 == test_data.x");
        check_eq!(41, (*test_data.p()).y, c"41 == test_data.y");
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"test_data.x = 1".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                (*test_data.p()).x = 1;
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        393,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"test_data.y = 0".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                (*test_data.p()).y = 0;
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                        394,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_set_data_read_only_test_set_data_read_only_test_test_info() {
    *SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSetDataReadOnlyTestSetDataReadOnlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SetDataReadOnlyTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetDataReadOnly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(),
                378,
            ),
            UniquePtrSetDataReadOnlyTestSetDataReadOnlyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SetDataReadOnlyTestSetDataReadOnlyTest>>(TestFactoryImplVtable::<SetDataReadOnlyTestSetDataReadOnlyTest>::new_set_data_read_only_test_set_data_read_only_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct TestData {
    pub x: i32,
    pub y: i32,
    pub pad_8: [u8; 16376],
}

impl SetDataReadOnlyTestSetDataReadOnlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTestSetDataReadOnlyTestVtable {
    pub destroy: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest),
    pub delete: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest),
    pub set_up: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest),
    pub tear_down: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest),
    pub test_body: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest),
    pub setup: unsafe fn(*mut SetDataReadOnlyTestSetDataReadOnlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_VTABLE: rt::Const<(
    rt::VTable<SetDataReadOnlyTestSetDataReadOnlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetDataReadOnlyTestSetDataReadOnlyTestVtable {
        destroy: SetDataReadOnlyTestSetDataReadOnlyTest::destroy,
        delete: |p0| unsafe {
            SetDataReadOnlyTestSetDataReadOnlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SetDataReadOnlyTestSetDataReadOnlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static SP_ADDR: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn get_stack_pointer_callback(info: *const FunctionCallbackInfo<Value>) {
    *SP_ADDR.p() = rt::stack_pointer();
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    ReturnValue::<Value>::set_local::<Integer>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Integer::new_from_unsigned(FunctionCallbackInfo::<Value>::get_isolate(info), *SP_ADDR.p() as u32),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTestStackAlignmentTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl PlatformTestStackAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global_template = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set_isolate(Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"get_stack_pointer".as_ptr(), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(get_stack_pointer_callback), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function foo() {  return get_stack_pointer();}".as_ptr(),
        );
        let global_object = Context::global(Local::<Context>::arrow(&raw const context));
        let foo = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const global_object),
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
        )));
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const foo),
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            Local::<Value>::from_local_object(global_object),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        check_eq_2!(0, rt::rem(Maybe::<u32>::from_just_mut(&mut Value::uint32_value(Local::<Value>::arrow(&raw const result), Isolate::get_current_context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)))), OS::activation_frame_alignment() as u32), c"0u == result->Uint32Value(isolate()->GetCurrentContext()).FromJust() % base::OS::ActivationFrameAlignment()");
    }
}

pub static PLATFORM_TEST_STACK_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_platform_test_stack_alignment_test_test_info() {
    *PLATFORM_TEST_STACK_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTestStackAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(), 413
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".as_ptr(), 413
            ),
            UniquePtrPlatformTestStackAlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTestStackAlignmentTest>>(
                    TestFactoryImplVtable::<PlatformTestStackAlignmentTest>::new_platform_test_stack_alignment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTestStackAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TEST_STACK_ALIGNMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTestStackAlignmentTestVtable {
    pub destroy: unsafe fn(*mut PlatformTestStackAlignmentTest),
    pub delete: unsafe fn(*mut PlatformTestStackAlignmentTest),
    pub set_up: unsafe fn(*mut PlatformTestStackAlignmentTest),
    pub tear_down: unsafe fn(*mut PlatformTestStackAlignmentTest),
    pub test_body: unsafe fn(*mut PlatformTestStackAlignmentTest),
    pub setup: unsafe fn(*mut PlatformTestStackAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TEST_STACK_ALIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<PlatformTestStackAlignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTestStackAlignmentTestVtable {
            destroy: PlatformTestStackAlignmentTest::destroy,
            delete: |p0| unsafe {
                PlatformTestStackAlignmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PlatformTestStackAlignmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
