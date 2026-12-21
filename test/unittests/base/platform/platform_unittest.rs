// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/platform/platform-unittest.cc

use std::ptr;
use crate::imports::{fclose, fileno, fwrite, getpid, k_array, rewind, test_data, tmpfile};
use crate::include::v8_platform;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_platform::{PageAllocatorPermission, PagePermissions};
use crate::include::v8_primitive::Integer;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrOSGetCurrentProcessIdTest, UniquePtrOSGetRandomMmapAddrTest, UniquePtrOSGetSharedLibraryAddressesTest,
    UniquePtrOSRemapPagesTest, UniquePtrOSSignalSafeMapsParserCustomNameTest,
    UniquePtrOSSignalSafeMapsParserForCurrentProcessTest, UniquePtrOSSignalSafeMapsParserForCustomMapsFileTest,
    UniquePtrPlatformTestStackAlignmentTest, UniquePtrSetDataReadOnlyTestSetDataReadOnlyTest,
    UniquePtrStackTestGetCurrentStackPositionTest, UniquePtrStackTestGetStackStartTest,
    UniquePtrStackTestStackVariableInBoundsTest, UniquePtrThreadLocalStorageTestDoTestTest, allocator, default_delete,
    make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_2};
use crate::lib::string::{string, strstr};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::sys::sysmacros::gnu_dev_makedev;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::arraysize;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::base::platform::platform::{
    MemoryPermission, OS, SharedLibraryAddress, Stack, StackSlot, Thread, ThreadOptions,
};
use crate::src::base::platform::platform_linux::{SignalSafeMapsParser, get_shared_library_addresses};
use crate::src::base::virtual_address_space::VirtualAddressSpace;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_void, cmp_helper_le_void, cmp_helper_ne_stack_slot, cmp_helper_ne_void_ptrrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_with_isolate_scope_mixin, get_type_id_thread_local_storage_test,
};
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, TestVtable, assert_eq, assert_true,
    assert_true_4, expect_eq, expect_eq_2, expect_le, expect_lt, expect_streq, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{
    assert_death_if_supported, assert_death_if_supported_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, get_type_id_test,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const MAX_PAGE_SIZE: usize = 16384;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetCurrentProcessIdTest {
    pub base: Test,
}

rt::derives!(OSGetCurrentProcessIdTest, base: Test);

impl OSGetCurrentProcessIdTest {
    pub unsafe fn test_body(&self) {
        expect_eq_2!(
            Ptr::to(&mut getpid()),
            Ptr::to(&mut OS::get_current_process_id()),
            i32,
            i32,
            c"static_cast<int>(getpid())",
            c"OS::GetCurrentProcessId()",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            53
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetCurrentProcessId".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    51,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                51,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                51,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOSGetCurrentProcessIdTest>(
                    TestFactoryImpl::<OSGetCurrentProcessIdTest>::new_os_get_current_process_id_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OSGetCurrentProcessIdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_GET_CURRENT_PROCESS_ID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: OSGetCurrentProcessIdTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSRemapPagesTest {
    pub base: Test,
}

rt::derives!(OSRemapPagesTest, base: Test);

impl OSRemapPagesTest {
    pub unsafe fn test_body(&self) {
        let size = OS::allocate_page_size();
        assert_true!(
            size <= MAX_PAGE_SIZE,
            c"../../test/unittests/base/platform/platform-unittest.cc",
            c"size <= kMaxPageSize",
            65
        );
        let data = k_array.p().cast::<rt::c_void>();
        // Target mapping.
        let remapped_data = OS::allocate(
            Ptr::null(),
            size,
            OS::allocate_page_size(),
            MemoryPermission::ReadWrite,
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        );
        assert_true_4!(remapped_data, c"../../test/unittests/base/platform/platform-unittest.cc", c"remapped_data", 72);
        expect_true!(
            OS::remap_pages(data, size, remapped_data, MemoryPermission::ReadExecute),
            c"../../test/unittests/base/platform/platform-unittest.cc",
            c"OS::RemapPages(data, size, remapped_data, OS::MemoryPermission::kReadExecute)",
            75
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::memcmp(remapped_data, data, size)),
            i32,
            i32,
            c"0",
            c"memcmp(remapped_data, data, size)",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            76
        );
        OS::free(remapped_data, size);
    }
}

pub static OS_REMAP_PAGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_remap_pages_test_test_info() {
    *OS_REMAP_PAGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0),
            c"RemapPages".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    62,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                62,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                62,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOSRemapPagesTest>(
                    TestFactoryImpl::<OSRemapPagesTest>::new_os_remap_pages_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OSRemapPagesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_REMAP_PAGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: OSRemapPagesTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetRandomMmapAddrTest {
    pub base: Test,
}

rt::derives!(OSGetRandomMmapAddrTest, base: Test);

impl OSGetRandomMmapAddrTest {
    pub unsafe fn test_body(&self) {
        rt::local!(allocator = PageAllocator::construct());
        let commit_page_size = allocator.commit_page_size();
        let alloc_page_size = allocator.allocate_page_size();
        // Large enough (> 10 MB icudtl.dat) that a hint near UINTPTR_MAX on 32-bit
        // builds would overflow TASK_SIZE and cause mmap() to fail with EINVAL.
        let large_alloc_size: usize = 64 * 1024 * 1024;
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::rem(large_alloc_size, alloc_page_size)),
            u32,
            usize,
            c"0u",
            c"kLargeAllocSize % alloc_page_size",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            90
        );
        for _ in 0..256i32 {
            let hint = allocator.get_random_mmap_addr();
            let addr = hint.raw() as usize;
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut rt::rem(addr, commit_page_size)),
                u32,
                usize,
                c"0u",
                c"addr % commit_page_size",
                c"../../test/unittests/base/platform/platform-unittest.cc",
                95
            );
            expect_le!(
                addr.p(),
                Ptr::to(&mut (usize::MAX - 256 * 1024 * 1024)),
                c"addr",
                c"std::numeric_limits<uintptr_t>::max() - kMinHeadroom",
                c"../../test/unittests/base/platform/platform-unittest.cc",
                96
            );
            let pages =
                allocator.allocate_pages(hint, large_alloc_size, alloc_page_size, PageAllocatorPermission::NoAccess);
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_ptrrtcvoid(c"nullptr".p(), c"pages".p(), Ptr::to(&mut Ptr::null()), pages.p()));
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                                100,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                    return;
                }
            }
            expect_true_2!(
                allocator.free_pages(pages, large_alloc_size),
                c"../../test/unittests/base/platform/platform-unittest.cc",
                c"allocator.FreePages(pages, kLargeAllocSize)",
                101
            );
        }
    }
}

pub static OS_GET_RANDOM_MMAP_ADDR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_get_random_mmap_addr_test_test_info() {
    *OS_GET_RANDOM_MMAP_ADDR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetRandomMmapAddr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    82,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                82,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                82,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOSGetRandomMmapAddrTest>(TestFactoryImpl::<
                    OSGetRandomMmapAddrTest,
                >::new_os_get_random_mmap_addr_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OSGetRandomMmapAddrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_GET_RANDOM_MMAP_ADDR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: OSGetRandomMmapAddrTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSGetSharedLibraryAddressesTest {
    pub base: Test,
}

rt::derives!(OSGetSharedLibraryAddressesTest, base: Test);

impl OSGetSharedLibraryAddressesTest {
    pub unsafe fn test_body(&self) {
        let fp = Ptr::new(tmpfile());
        assert_true_4!(fp, c"../../test/unittests/base/platform/platform-unittest.cc", c"fp", 109);
        let contents = c"12340000-12345000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n12365000-12376000 rw-p 00000000 00:00 0    [heap]\n12430000-12435000 r-xp 00062000 fe:01 12583839 /path/to/SomeApplication.apk\n".p();
        let length: usize = rt::strlen(contents);
        assert_eq!(
            Ptr::to(&mut fwrite(contents.raw() as *const rt::c_void, 1, length, fp.raw())),
            length.p(),
            usize,
            usize,
            c"fwrite(contents, 1, length, fp)",
            c"length",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            116
        );
        rewind(fp.raw());
        rt::object!(vector<SharedLibraryAddress, allocator<SharedLibraryAddress>>, shared_library_addresses = get_shared_library_addresses(fp));
        expect_eq!(
            Ptr::to(&mut shared_library_addresses.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"shared_library_addresses.size()",
            c"2u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            120
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 35], ()>(c"shared_library_addresses[0].library_path".p(), c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"".p(), shared_library_addresses.index_mut(0).library_path.p(), Ptr::new(rt::literal(b"/lib/x86_64-linux-gnu/libc-2.33.so\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                        123,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            shared_library_addresses.index_mut(0).start.p(),
            Ptr::to(&mut (0x12340000 - 0x26000)),
            usize,
            u32,
            c"shared_library_addresses[0].start",
            c"0x12340000u - 0x26000",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            124
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 29], ()>(c"shared_library_addresses[1].library_path".p(), c"\"/path/to/SomeApplication.apk\"".p(), shared_library_addresses.index_mut(1).library_path.p(), Ptr::new(rt::literal(b"/path/to/SomeApplication.apk\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                        127,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            shared_library_addresses.index_mut(1).start.p(),
            Ptr::to(&mut (0x12430000 - 0x62000)),
            usize,
            u32,
            c"shared_library_addresses[1].start",
            c"0x12430000u - 0x62000",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            131
        );
    }
}

pub static OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_get_shared_library_addresses_test_test_info() {
    *OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetSharedLibraryAddresses".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    107,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                107,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                107,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOSGetSharedLibraryAddressesTest>(
                    TestFactoryImpl::<OSGetSharedLibraryAddressesTest>::new_os_get_shared_library_addresses_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OSGetSharedLibraryAddressesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_GET_SHARED_LIBRARY_ADDRESSES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OSGetSharedLibraryAddressesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCurrentProcessTest {
    pub base: Test,
}

rt::derives!(OSSignalSafeMapsParserForCurrentProcessTest, base: Test);

impl OSSignalSafeMapsParserForCurrentProcessTest {
    pub unsafe fn test_body(&self) {
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        assert_true!(
            parser.is_valid(),
            c"../../test/unittests/base/platform/platform-unittest.cc",
            c"parser.IsValid()",
            137
        );
        let mut stack_var: i32 = 42;
        rt::scoped!(unique_ptr<i32, default_delete<i32>>, heap_var = make_unique::<_, unique_ptr<i32, default_delete<i32>>>(42));
        let stack_addr = stack_var.p().raw() as usize;
        let heap_addr = heap_var.get().raw() as usize;
        let mut found_stack = false;
        let mut found_heap = false;
        let mut found_entry = false;
        loop {
            let entry = parser.next();
            if !entry.to_bool_3() {
                break;
            }
            found_entry = true;
            expect_lt!(
                entry.arrow_mut_memory_region().start.p(),
                entry.arrow_mut_memory_region().end.p(),
                c"entry->start",
                c"entry->end",
                c"../../test/unittests/base/platform/platform-unittest.cc",
                150
            );
            if stack_addr >= entry.arrow_mut_memory_region().start && stack_addr < entry.arrow_mut_memory_region().end {
                found_stack = true;
                expect_true_2!(
                    matches!(entry.arrow_mut_memory_region().permissions, PagePermissions::ReadWrite),
                    c"../../test/unittests/base/platform/platform-unittest.cc",
                    c"entry->permissions == PagePermissions::kReadWrite",
                    154
                );
            }
            if heap_addr >= entry.arrow_mut_memory_region().start && heap_addr < entry.arrow_mut_memory_region().end {
                found_heap = true;
                expect_true_2!(
                    matches!(entry.arrow_mut_memory_region().permissions, PagePermissions::ReadWrite),
                    c"../../test/unittests/base/platform/platform-unittest.cc",
                    c"entry->permissions == PagePermissions::kReadWrite",
                    158
                );
            }
        }
        expect_true!(found_entry, c"../../test/unittests/base/platform/platform-unittest.cc", c"found_entry", 161);
        expect_true!(found_stack, c"../../test/unittests/base/platform/platform-unittest.cc", c"found_stack", 162);
        expect_true_2!(found_heap, c"../../test/unittests/base/platform/platform-unittest.cc", c"found_heap", 163);
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_for_current_process_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0), c"SignalSafeMapsParserForCurrentProcess".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 135), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOSSignalSafeMapsParserForCurrentProcessTest>(TestFactoryImpl::<OSSignalSafeMapsParserForCurrentProcessTest>::new_os_signal_safe_maps_parser_for_current_process_test())).0).release().cast())
    };
}

impl OSSignalSafeMapsParserForCurrentProcessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CURRENT_PROCESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OSSignalSafeMapsParserForCurrentProcessTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test assumes a 64-bit architecture due to the 64-bit addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserForCustomMapsFileTest {
    pub base: Test,
}

rt::derives!(OSSignalSafeMapsParserForCustomMapsFileTest, base: Test);

impl OSSignalSafeMapsParserForCustomMapsFileTest {
    pub unsafe fn test_body(&self) {
        let fp = Ptr::new(tmpfile());
        assert_true_4!(fp, c"../../test/unittests/base/platform/platform-unittest.cc", c"fp", 170);
        let valid_content = c"123456000000-123456001000 r-xp 00026000 fe:01 12583839                   /lib/x86_64-linux-gnu/libc-2.33.so\n123456100000-123456200000 r--p 00000000 103:104 22                       /usr/local/bin/node\n123456300000-123456302000 rw-p 00000000 00:00 0                          [heap]\n123456400000-123458400000 rw-p 00000000 00:00 0\n123458500000-123458501000 -w-- 00000000 00:00 0\n123458600000-123458610000 --x- 00000000 00:00 0\n123458700000-123458703000 -wx- 00000000 00:00 0\n123458800000-123458900000 ---p 00000000 00:00 0\n".p();
        rt::fprintf(fp, c"%s".p(), rt::va!(valid_content));
        // Add a truncated line at the end.
        rt::fprintf(fp, c"00000000-12345678 r--p".p(), rt::va!());
        rewind(fp.raw());
        rt::object!(parser = SignalSafeMapsParser::construct(fileno(fp.raw()), false));
        // 1. File backed (4KB)
        let mut region = parser.next();
        assert_true!(region.p(), 194);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123456000000),
            usize,
            usize,
            c"region->start",
            c"0x123456000000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            195
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123456001000),
            usize,
            usize,
            c"region->end",
            c"0x123456001000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            196
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 5], ()>(c"std::string(region->raw_permissions)".p(), c"\"r-xp\"".p(), Ptr::to(&mut rt::scoped(string::with_value(region.arrow_mut_memory_region().raw_permissions.p().cast(), rt::zeroed!(allocator<i8>))).0), Ptr::new(rt::literal(b"r-xp\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                        197,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::ReadExecute),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kReadExecute",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            198
        );
        expect_eq!(
            region.arrow_mut_memory_region().offset.p(),
            Ptr::to(&mut 0x00026000),
            usize,
            u32,
            c"region->offset",
            c"0x00026000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            199
        );
        expect_eq!(
            region.arrow_mut_memory_region().dev.p(),
            Ptr::to(&mut gnu_dev_makedev(0xfe, 1)),
            usize,
            usize,
            c"region->dev",
            c"gnu_dev_makedev (0xfe, 0x01)",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            200
        );
        expect_eq!(
            region.arrow_mut_memory_region().inode.p(),
            Ptr::to(&mut 12583839),
            usize,
            u32,
            c"region->inode",
            c"12583839u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            201
        );
        expect_streq!(
            region.arrow_mut_memory_region().pathname.p().cast(),
            c"/lib/x86_64-linux-gnu/libc-2.33.so".p(),
            c"region->pathname",
            c"\"/lib/x86_64-linux-gnu/libc-2.33.so\"",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            202
        );
        // 2. Large dev (1MB)
        region = parser.next();
        assert_true!(region.p(), 206);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123456100000),
            usize,
            usize,
            c"region->start",
            c"0x123456100000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            207
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123456200000),
            usize,
            usize,
            c"region->end",
            c"0x123456200000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            208
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 5], ()>(c"std::string(region->raw_permissions)".p(), c"\"r--p\"".p(), Ptr::to(&mut rt::scoped(string::with_value(region.arrow_mut_memory_region().raw_permissions.p().cast(), rt::zeroed!(allocator<i8>))).0), Ptr::new(rt::literal(b"r--p\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                        209,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::Read),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kRead",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            210
        );
        expect_eq!(
            region.arrow_mut_memory_region().dev.p(),
            Ptr::to(&mut gnu_dev_makedev(0x103, 0x104)),
            usize,
            usize,
            c"region->dev",
            c"gnu_dev_makedev (0x103, 0x104)",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            211
        );
        expect_eq!(
            region.arrow_mut_memory_region().inode.p(),
            Ptr::to(&mut 22),
            usize,
            u32,
            c"region->inode",
            c"22u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            212
        );
        expect_streq!(
            region.arrow_mut_memory_region().pathname.p().cast(),
            c"/usr/local/bin/node".p(),
            c"region->pathname",
            c"\"/usr/local/bin/node\"",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            213
        );
        // 3. Heap (8KB)
        region = parser.next();
        assert_true!(region.p(), 217);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123456300000),
            usize,
            usize,
            c"region->start",
            c"0x123456300000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            218
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123456302000),
            usize,
            usize,
            c"region->end",
            c"0x123456302000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            219
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::ReadWrite),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kReadWrite",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            220
        );
        expect_streq!(
            region.arrow_mut_memory_region().pathname.p().cast(),
            c"[heap]".p(),
            c"region->pathname",
            c"\"[heap]\"",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            221
        );
        // 4. Anonymous (32MB)
        region = parser.next();
        assert_true!(region.p(), 225);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123456400000),
            usize,
            usize,
            c"region->start",
            c"0x123456400000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            226
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123458400000),
            usize,
            usize,
            c"region->end",
            c"0x123458400000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            227
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::ReadWrite),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kReadWrite",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            228
        );
        expect_streq!(
            region.arrow_mut_memory_region().pathname.p().cast(),
            Ptr::new(rt::EMPTY.as_ptr()),
            c"region->pathname",
            c"\"\"",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            229
        );
        // 5. Write only (4KB)
        region = parser.next();
        assert_true!(region.p(), 233);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123458500000),
            usize,
            usize,
            c"region->start",
            c"0x123458500000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            234
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123458501000),
            usize,
            usize,
            c"region->end",
            c"0x123458501000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            235
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::Write),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kWrite",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            236
        );
        // 6. Execute only (64KB)
        region = parser.next();
        assert_true!(region.p(), 240);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123458600000),
            usize,
            usize,
            c"region->start",
            c"0x123458600000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            241
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123458610000),
            usize,
            usize,
            c"region->end",
            c"0x123458610000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            242
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::Execute),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kExecute",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            243
        );
        // 7. WriteExecute (12KB)
        region = parser.next();
        assert_true!(region.p(), 247);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123458700000),
            usize,
            usize,
            c"region->start",
            c"0x123458700000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            248
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123458703000),
            usize,
            usize,
            c"region->end",
            c"0x123458703000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            249
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::WriteExecute),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kWriteExecute",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            250
        );
        // 8. No access (PROT_NONE) (1MB)
        region = parser.next();
        assert_true!(region.p(), 254);
        expect_eq!(
            region.arrow_mut_memory_region().start.p(),
            Ptr::to(&mut 0x123458800000),
            usize,
            usize,
            c"region->start",
            c"0x123458800000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            255
        );
        expect_eq!(
            region.arrow_mut_memory_region().end.p(),
            Ptr::to(&mut 0x123458900000),
            usize,
            usize,
            c"region->end",
            c"0x123458900000u",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            256
        );
        expect_eq!(
            region.arrow_mut_memory_region().permissions.p(),
            Ptr::to(&mut PagePermissions::NoAccess),
            PagePermissions,
            PagePermissions,
            c"region->permissions",
            c"PagePermissions::kNoAccess",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            257
        );
        // 9. Truncated
        region = parser.next();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_memory_region(region.p()),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/base/platform/platform-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"region".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        261,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        fclose(fp.raw());
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_for_custom_maps_file_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0), c"SignalSafeMapsParserForCustomMapsFile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 168), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOSSignalSafeMapsParserForCustomMapsFileTest>(TestFactoryImpl::<OSSignalSafeMapsParserForCustomMapsFileTest>::new_os_signal_safe_maps_parser_for_custom_maps_file_test())).0).release().cast())
    };
}

impl OSSignalSafeMapsParserForCustomMapsFileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_SIGNAL_SAFE_MAPS_PARSER_FOR_CUSTOM_MAPS_FILE_TEST_VTABLE));
        // This test assumes a 64-bit architecture due to the 64-bit addresses.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OSSignalSafeMapsParserForCustomMapsFileTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OSSignalSafeMapsParserCustomNameTest {
    pub base: Test,
}

rt::derives!(OSSignalSafeMapsParserCustomNameTest, base: Test);

impl OSSignalSafeMapsParserCustomNameTest {
    pub unsafe fn test_body(&self) {
        rt::local!(vas = VirtualAddressSpace::construct());
        // This test only works if virtual memory subspaces can be allocated.
        if !vas.can_allocate_subspaces() {
            return;
        }
        let name = c"v8-test-name".p();
        rt::scoped!(unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>, subspace = vas.allocate_subspace(0, vas.allocation_granularity(), vas.allocation_granularity(), PagePermissions::ReadWrite, optional_2::from_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        // If we can't allocate a subspace, we can't run this test.
        if !subspace.to_bool() {
            return;
        }
        // If setting the name fails (e.g. due to missing kernel support for custom
        // names), we can't run this test.
        if !subspace.dyn_set_name(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0)) {
            return;
        }
        rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
        assert_true!(
            parser.is_valid(),
            c"../../test/unittests/base/platform/platform-unittest.cc",
            c"parser.IsValid()",
            285
        );
        let mut found = false;
        loop {
            let entry = parser.next();
            if !entry.to_bool_3() {
                break;
            }
            if !strstr(entry.arrow_mut_memory_region().pathname.p().cast(), name).is_null() {
                found = true;
                expect_eq!(
                    entry.arrow_mut_memory_region().start.p(),
                    Ptr::to(&mut subspace.base()),
                    usize,
                    usize,
                    c"entry->start",
                    c"subspace->base()",
                    c"../../test/unittests/base/platform/platform-unittest.cc",
                    291
                );
                break;
            }
        }
        expect_true_2!(found, c"../../test/unittests/base/platform/platform-unittest.cc", c"found", 295);
    }
}

pub static OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_os_signal_safe_maps_parser_custom_name_test_test_info() {
    *OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OS".p(), rt::zeroed!(allocator<i8>))).0), c"SignalSafeMapsParserCustomName".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 267), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOSSignalSafeMapsParserCustomNameTest>(TestFactoryImpl::<OSSignalSafeMapsParserCustomNameTest>::new_os_signal_safe_maps_parser_custom_name_test())).0).release().cast())
    };
}

impl OSSignalSafeMapsParserCustomNameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OS_SIGNAL_SAFE_MAPS_PARSER_CUSTOM_NAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OSSignalSafeMapsParserCustomNameTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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

rt::derives!(ThreadLocalStorageTest, base_thread: Thread);

impl ThreadLocalStorageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadLocalStorageTest".p(), 0)));
        rt::base_after!(self.p(), Thread, Test).construct();
        self.m().vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_VTABLE));
        self.m().base_test.vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_VTABLE, 1));
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            *self.keys.p().cast::<i32>().add(i).m() = Thread::create_thread_local_key();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_VTABLE));
        self.m().base_test.vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_VTABLE, 1));
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            Thread::delete_thread_local_key(*self.keys.p().cast::<i32>().add(i));
            i += 1;
        }
        rt::base_after!(self.p(), Thread, Test).destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn run(&self) {
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            check!(
                !Thread::has_thread_local(*self.keys.p().cast::<i32>().add(i)),
                c"!Thread::HasThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            Thread::set_thread_local(*self.keys.p().cast::<i32>().add(i), Self::get_value(i));
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            check!(Thread::has_thread_local(*self.keys.p().cast::<i32>().add(i)), c"Thread::HasThreadLocal(keys_[i])");
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            check_eq!(
                Self::get_value(i),
                Thread::get_thread_local(*self.keys.p().cast::<i32>().add(i)),
                c"GetValue(i) == Thread::GetThreadLocal(keys_[i])"
            );
            check_eq!(
                Self::get_value(i),
                Thread::get_existing_thread_local(*self.keys.p().cast::<i32>().add(i)),
                c"GetValue(i) == Thread::GetExistingThreadLocal(keys_[i])"
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            Thread::set_thread_local(
                *self.keys.p().cast::<i32>().add(i),
                Self::get_value(arraysize!(self.keys) - i - 1),
            );
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            check!(Thread::has_thread_local(*self.keys.p().cast::<i32>().add(i)), c"Thread::HasThreadLocal(keys_[i])");
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(self.keys) {
            check_eq!(
                Self::get_value(arraysize!(self.keys) - i - 1),
                Thread::get_thread_local(*self.keys.p().cast::<i32>().add(i)),
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetThreadLocal(keys_[i])"
            );
            check_eq!(
                Self::get_value(arraysize!(self.keys) - i - 1),
                Thread::get_existing_thread_local(*self.keys.p().cast::<i32>().add(i)),
                c"GetValue((sizeof(ArraySizeHelper(keys_))) - i - 1) == Thread::GetExistingThreadLocal(keys_[i])"
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_value(x: usize) -> Ptr<rt::c_void> { Ptr::new(x.wrapping_add(1) as *mut rt::c_void) }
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
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadLocalStorageTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ThreadLocalStorageTest, base_test) as isize),
        type_info: ptr::null(),
        slots: TestVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ThreadLocalStorageTest, base_test))
                    .cast::<ThreadLocalStorageTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ThreadLocalStorageTest, base_test))
                    .cast::<ThreadLocalStorageTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(ThreadLocalStorageTest, base_test)).cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = (*p0).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadLocalStorageTestDoTestTest {
    pub base: ThreadLocalStorageTest,
}

rt::derives!(ThreadLocalStorageTestDoTestTest, base: ThreadLocalStorageTest);

impl ThreadLocalStorageTestDoTestTest {
    pub unsafe fn test_body(&self) {
        self.run();
        check!(self.start(), c"Start()");
        self.join();
    }
}

pub static THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_local_storage_test_do_test_test_test_info() {
    *THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadLocalStorageTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DoTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    352,
                ))
                .0,
            ),
            get_type_id_thread_local_storage_test(),
            SuiteApiResolver::<ThreadLocalStorageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                352,
            ),
            SuiteApiResolver::<ThreadLocalStorageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                352,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadLocalStorageTestDoTestTest>(
                    TestFactoryImpl::<ThreadLocalStorageTestDoTestTest>::new_thread_local_storage_test_do_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadLocalStorageTestDoTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadLocalStorageTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_VTABLE));
        self.m().base_test.vptr = Ptr::new(rt::table!(THREAD_LOCAL_STORAGE_TEST_DO_TEST_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadLocalStorageTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadLocalStorageTestDoTestTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut ThreadLocalStorageTest).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
            test_body: |p0| unsafe { (*p0).test_body() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test) as isize),
        type_info: ptr::null(),
        slots: TestVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                    .cast::<ThreadLocalStorageTestDoTestTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                    .cast::<ThreadLocalStorageTestDoTestTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                        .cast::<rt::c_void>(),
                );
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ThreadLocalStorageTestDoTestTest, base.base_test))
                    .cast::<ThreadLocalStorageTestDoTestTest>()
                    .test_body()
            },
            setup: |p0| unsafe {
                let p_ = (*p0).setup();
                p_.raw()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetStackStartTest {
    pub base: Test,
}

rt::derives!(StackTestGetStackStartTest, base: Test);

impl StackTestGetStackStartTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_stack_slot(c"nullptr".p(), c"Stack::GetStackStart()".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut Stack::get_stack_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                    358,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_TEST_GET_STACK_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stack_test_get_stack_start_test_test_info() {
    *STACK_TEST_GET_STACK_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetStackStart".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    358,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                358,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStackTestGetStackStartTest>(
                    TestFactoryImpl::<StackTestGetStackStartTest>::new_stack_test_get_stack_start_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StackTestGetStackStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STACK_TEST_GET_STACK_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: StackTestGetStackStartTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestGetCurrentStackPositionTest {
    pub base: Test,
}

rt::derives!(StackTestGetCurrentStackPositionTest, base: Test);

impl StackTestGetCurrentStackPositionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_stack_slot(c"nullptr".p(), c"Stack::GetCurrentStackPosition()".p(), Ptr::to(&mut Ptr::null()), Ptr::to(&mut Stack::get_current_stack_position())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                    361,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stack_test_get_current_stack_position_test_test_info() {
    *STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StackTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCurrentStackPosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 360)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 360), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 360), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStackTestGetCurrentStackPositionTest>(TestFactoryImpl::<StackTestGetCurrentStackPositionTest>::new_stack_test_get_current_stack_position_test())).0).release().cast())
    };
}

impl StackTestGetCurrentStackPositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STACK_TEST_GET_CURRENT_STACK_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackTestGetCurrentStackPositionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackTestStackVariableInBoundsTest {
    pub base: Test,
}

rt::derives!(StackTestStackVariableInBoundsTest, base: Test);

impl StackTestStackVariableInBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut dummy = Ptr::<rt::c_void>::null();
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_void(c"static_cast<void*>(Stack::GetStackStart())".p(), c"Stack::GetCurrentStackPosition()".p(), Ptr::to(&mut Stack::get_stack_start().to_void_ptr()), Ptr::to(&mut Stack::get_current_stack_position())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            368,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_void(c"static_cast<void*>(Stack::GetStackStart())".p(), c"Stack::GetRealStackAddressForSlot(&dummy)".p(), Ptr::to(&mut Stack::get_stack_start().to_void_ptr()), Ptr::to(&mut Stack::get_real_stack_address_for_slot(StackSlot::new(dummy.p().cast())))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                        370,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_void(c"static_cast<void*>(Stack::GetCurrentStackPosition())".p(), c"Stack::GetRealStackAddressForSlot(&dummy)".p(), Ptr::to(&mut Stack::get_current_stack_position().to_void_ptr()), Ptr::to(&mut Stack::get_real_stack_address_for_slot(StackSlot::new(dummy.p().cast())))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                    372,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_stack_test_stack_variable_in_bounds_test_test_info() {
    *STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StackTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StackVariableInBounds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    365,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                365,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                365,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStackTestStackVariableInBoundsTest>(
                    TestFactoryImpl::<StackTestStackVariableInBoundsTest>::new_stack_test_stack_variable_in_bounds_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StackTestStackVariableInBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STACK_TEST_STACK_VARIABLE_IN_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: StackTestStackVariableInBoundsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataReadOnlyTestSetDataReadOnlyTest {
    pub base: Test,
}

rt::derives!(SetDataReadOnlyTestSetDataReadOnlyTest, base: Test);

impl SetDataReadOnlyTestSetDataReadOnlyTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        const { assert!(size_of::<TestData>() == MAX_PAGE_SIZE) };
        test_data.p().m().x = 25;
        test_data.p().m().y = 41;
        OS::set_data_read_only(test_data.p().cast(), size_of::<TestData>());
        check_eq!(25, test_data.x, c"25 == test_data.x");
        check_eq!(41, test_data.y, c"41 == test_data.y");
        assert_death_if_supported!(
            test_data.p().m().x = 1,
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"test_data.x = 1",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            393
        );
        assert_death_if_supported_2!(
            test_data.p().m().y = 0,
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"test_data.y = 0",
            c"../../test/unittests/base/platform/platform-unittest.cc",
            394
        );
    }
}

pub static SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_set_data_read_only_test_set_data_read_only_test_test_info() {
    *SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SetDataReadOnlyTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetDataReadOnly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/platform/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 378)).0), get_type_id_test(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 378), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/platform/platform-unittest.cc".p(), 378), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSetDataReadOnlyTestSetDataReadOnlyTest>(TestFactoryImpl::<SetDataReadOnlyTestSetDataReadOnlyTest>::new_set_data_read_only_test_set_data_read_only_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SET_DATA_READ_ONLY_TEST_SET_DATA_READ_ONLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SetDataReadOnlyTestSetDataReadOnlyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static SP_ADDR: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn get_stack_pointer_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
    *SP_ADDR.p().m() = rt::stack_pointer();
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    Ptr::to(&mut info.get_return_value())
        .set_local(Integer::new_from_unsigned(info.get_isolate(), *SP_ADDR.p() as u32));
}

pub unsafe fn get_stack_pointer_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
    get_stack_pointer_callback(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTestStackAlignmentTest {
    pub base: TestWithIsolate,
}

rt::derives!(PlatformTestStackAlignmentTest, base: TestWithIsolate);

impl PlatformTestStackAlignmentTest {
    pub unsafe fn test_body(&self) {
        let global_template = ObjectTemplate::make(self.isolate(), Local::new());
        global_template.set_isolate(
            self.isolate(),
            c"get_stack_pointer".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(get_stack_pointer_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        self.try_run_js(c"function foo() {  return get_stack_pointer();}".p());
        let global_object = context.global();
        let foo = Local::<Function>::cast(
            Ptr::to(
                &mut global_object
                    .get(self.isolate().get_current_context(), Local::from_local(self.new_string(c"foo".p()))),
            )
            .to_local_checked(),
        );
        let result = Ptr::to(&mut foo.call(
            self.isolate().get_current_context(),
            Local::from_local_object(global_object),
            0,
            Ptr::null(),
        ))
        .to_local_checked();
        check_eq!(0, rt::rem(Ptr::to(&mut result.uint32_value(self.isolate().get_current_context())).from_just_move(), OS::activation_frame_alignment() as u32), c"0u == result->Uint32Value(isolate()->GetCurrentContext()).FromJust() % base::OS::ActivationFrameAlignment()");
    }
}

pub static PLATFORM_TEST_STACK_ALIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_platform_test_stack_alignment_test_test_info() {
    *PLATFORM_TEST_STACK_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StackAlignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    413,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                413,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/platform/platform-unittest.cc".p(),
                413,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPlatformTestStackAlignmentTest>(
                    TestFactoryImpl::<PlatformTestStackAlignmentTest>::new_platform_test_stack_alignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PlatformTestStackAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PLATFORM_TEST_STACK_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: PlatformTestStackAlignmentTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
