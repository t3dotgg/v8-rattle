// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/allocation-unittest.cc

use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorVtable,
};
use crate::lib::memory::{
    UniquePtrAllocationTestAccountingAllocatorCurrentAndMaxTest, UniquePtrAllocationTestAllocateAndFreeTest,
    UniquePtrAllocationTestBoundedPageAllocatorInvalidSizesTest, UniquePtrAllocationTestReserveMemoryTest,
    UniquePtrAllocationTestResizeMemoryTest, UniquePtrMemoryAllocationPermissionsTestDoTestTest, allocator,
    make_unique,
};
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorSegment;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::logging::{
    check, check_4, check_eq_3, check_le, check_not_null, check_null, cmp_eq_impl_i32_usize, cmp_eq_impl_void,
    cmp_ne_impl_i32_usize, v8_fatal,
};
use crate::src::base::macros::{Use, aligned_address, use_};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{
    VirtualMemory, allocate_page_size, allocate_pages, free_pages, get_platform_page_allocator, set_permissions_void,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_segment::Segment;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_allocation_test, get_type_id_memory_allocation_permissions_test,
};
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// TODO(eholk): Add a windows version of permissions tests.

// These tests make sure the routines to allocate memory do so with the correct
// permissions.
//
// Unfortunately, there is no API to find the protection of a memory address,
// so instead we test permissions by installing a signal handler, probing a
// memory location and recovering from the fault.
//
// We don't test the execution permission because to do so we'd have to
// dynamically generate code and test if we can execute it.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub old_action: sigaction,
}

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const MEMORY_ALLOCATION_PERMISSIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    Read,
    Write,
}

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: *mut siginfo_t, p3: *mut rt::c_void) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let needs_full_access = true;
        MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(needs_full_access);
        siglongjmp(MEMORY_ALLOCATION_PERMISSIONS_TEST_CONTINUATION.p() as *mut __jmp_buf_tag, 1)
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::signal_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action as *const rt::c_void, &raw mut (*this).old_action as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        // Be a good citizen and restore the old signal handler.
        rt::sigaction(11i32, &raw const (*this).old_action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn probe_memory(this: *mut Self, buffer: *mut i32, action: MemoryAction, should_succeed: bool) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        rt::set_jump(MEMORY_ALLOCATION_PERMISSIONS_TEST_CONTINUATION.p() as *mut rt::c_void, save_sigs, || unsafe {
            match action {
                MemoryAction::Read => {
                    // static_cast to remove the reference and force a memory read.
                    use_!(Use::new::<i32>(&mut rt::load_volatile(buffer)));
                }
                MemoryAction::Write => {
                    rt::store_volatile(buffer, 0i32);
                }
            }
            if should_succeed {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::Success,
                        c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                        98,
                        c"Succeeded".as_ptr(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            } else {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                        100,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                is_done = true;
                return;
            }
            is_done = true;
            return;
        });
        if is_done {
            return;
        }
        if should_succeed {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                    105,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Success,
                    c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                    107,
                    c"Succeeded".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }

    #[inline]
    pub unsafe fn test_permissions(
        this: *mut Self,
        permission: PageAllocatorPermission,
        can_read: bool,
        can_write: bool,
    ) {
        let page_allocator = get_platform_page_allocator();
        let page_size: usize =
            ((**(page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(page_allocator);
        let buffer =
            allocate_pages(page_allocator, page_size, page_size, permission, PageAllocatorAllocationHint::new())
                as *mut i32;
        Self::probe_memory(this, buffer, MemoryAction::Read, can_read);
        Self::probe_memory(this, buffer, MemoryAction::Write, can_write);
        free_pages(page_allocator, buffer as *mut rt::c_void, page_size);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTestVtable {
    pub destroy: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub delete: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub set_up: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub tear_down: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub test_body: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub setup: unsafe fn(*mut MemoryAllocationPermissionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_ALLOCATION_PERMISSIONS_TEST_VTABLE: rt::Const<(rt::VTable<MemoryAllocationPermissionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryAllocationPermissionsTestVtable {
            destroy: MemoryAllocationPermissionsTest::destroy,
            delete: |p0| unsafe {
                MemoryAllocationPermissionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: MemoryAllocationPermissionsTest::set_up,
            tear_down: MemoryAllocationPermissionsTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static MEMORY_ALLOCATION_PERMISSIONS_TEST_CONTINUATION: rt::Global<[__jmp_buf_tag; 1]> = rt::Global::zeroed();

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTestDoTestTest {
    pub base: MemoryAllocationPermissionsTest,
}

impl MemoryAllocationPermissionsTestDoTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        MemoryAllocationPermissionsTest::test_permissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocatorPermission::NoAccess,
            false,
            false,
        );
        MemoryAllocationPermissionsTest::test_permissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocatorPermission::Read,
            true,
            false,
        );
        MemoryAllocationPermissionsTest::test_permissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocatorPermission::ReadWrite,
            true,
            true,
        );
        MemoryAllocationPermissionsTest::test_permissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocatorPermission::ReadWriteExecute,
            true,
            true,
        );
        MemoryAllocationPermissionsTest::test_permissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocatorPermission::ReadExecute,
            true,
            false,
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMemoryAllocationPermissionsTestDoTestTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"MemoryAllocationPermissionsTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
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
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_memory_allocation_permissions_test(),
            SuiteApiResolver::<MemoryAllocationPermissionsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<MemoryAllocationPermissionsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrMemoryAllocationPermissionsTestDoTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MemoryAllocationPermissionsTestDoTestTest>>(TestFactoryImplVtable::<MemoryAllocationPermissionsTestDoTestTest>::new_memory_allocation_permissions_test_do_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryAllocationPermissionsTestDoTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemoryAllocationPermissionsTest::construct(this as *mut MemoryAllocationPermissionsTest);
        *(this as *mut *const rt::Table) =
            &raw const MEMORY_ALLOCATION_PERMISSIONS_TEST_DO_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MemoryAllocationPermissionsTest::destroy(this as *mut MemoryAllocationPermissionsTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTestDoTestTestVtable {
    pub destroy: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest),
    pub delete: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest),
    pub set_up: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest),
    pub tear_down: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest),
    pub test_body: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest),
    pub setup: unsafe fn(*mut MemoryAllocationPermissionsTestDoTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_ALLOCATION_PERMISSIONS_TEST_DO_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryAllocationPermissionsTestDoTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryAllocationPermissionsTestDoTestTestVtable {
        destroy: MemoryAllocationPermissionsTestDoTestTest::destroy,
        delete: |p0| unsafe {
            MemoryAllocationPermissionsTestDoTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { MemoryAllocationPermissionsTest::set_up(p0 as *mut MemoryAllocationPermissionsTest) },
        tear_down: |p0| unsafe {
            MemoryAllocationPermissionsTest::tear_down(p0 as *mut MemoryAllocationPermissionsTest)
        },
        test_body: MemoryAllocationPermissionsTestDoTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Basic tests of allocation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl AllocationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestVtable {
    pub destroy: unsafe fn(*mut AllocationTest),
    pub delete: unsafe fn(*mut AllocationTest),
    pub set_up: unsafe fn(*mut AllocationTest),
    pub tear_down: unsafe fn(*mut AllocationTest),
    pub test_body: unsafe fn(*mut AllocationTest),
    pub setup: unsafe fn(*mut AllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_VTABLE: rt::Const<(rt::VTable<AllocationTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTestVtable {
        destroy: AllocationTest::destroy,
        delete: |p0| unsafe {
            AllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAllocateAndFreeTest {
    pub base: AllocationTest,
}

impl AllocationTestAllocateAndFreeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_size = allocate_page_size();
        let _cmp = cmp_ne_impl_i32_usize(0, page_size);
        rt::check!(_cmp, v8_fatal, c"0 != page_size");
        let page_allocator = get_platform_page_allocator();
        // A large allocation, aligned at native allocation granularity.
        let allocation_size = (1 * MB) as usize;
        let mem_addr = allocate_pages(
            page_allocator,
            allocation_size,
            page_size,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(((**(page_allocator
                as *const *const PageAllocatorVtable))
                .get_random_mmap_addr)(page_allocator)),
        );
        check_not_null!(mem_addr, c"(mem_addr) != nullptr");
        free_pages(page_allocator, mem_addr, allocation_size);
        // A large allocation, aligned significantly beyond native granularity.
        let big_alignment = (64 * MB) as usize;
        let aligned_mem_addr = allocate_pages(
            page_allocator,
            allocation_size,
            big_alignment,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(aligned_address(
                ((**(page_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)(page_allocator),
                big_alignment,
            )),
        );
        check_not_null!(aligned_mem_addr, c"(aligned_mem_addr) != nullptr");
        let _cmp = cmp_eq_impl_void(aligned_mem_addr, aligned_address(aligned_mem_addr, big_alignment));
        rt::check!(_cmp, v8_fatal, c"aligned_mem_addr == AlignedAddress(aligned_mem_addr, kBigAlignment)");
        free_pages(page_allocator, aligned_mem_addr, allocation_size);
    }
}

pub static ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_allocate_and_free_test_test_info() {
    *ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationTestAllocateAndFreeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateAndFree".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrAllocationTestAllocateAndFreeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationTestAllocateAndFreeTest>>(TestFactoryImplVtable::<AllocationTestAllocateAndFreeTest>::new_allocation_test_allocate_and_free_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTestAllocateAndFreeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AllocationTest::construct(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTest::destroy(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAllocateAndFreeTestVtable {
    pub destroy: unsafe fn(*mut AllocationTestAllocateAndFreeTest),
    pub delete: unsafe fn(*mut AllocationTestAllocateAndFreeTest),
    pub set_up: unsafe fn(*mut AllocationTestAllocateAndFreeTest),
    pub tear_down: unsafe fn(*mut AllocationTestAllocateAndFreeTest),
    pub test_body: unsafe fn(*mut AllocationTestAllocateAndFreeTest),
    pub setup: unsafe fn(*mut AllocationTestAllocateAndFreeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationTestAllocateAndFreeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTestAllocateAndFreeTestVtable {
        destroy: AllocationTestAllocateAndFreeTest::destroy,
        delete: |p0| unsafe {
            AllocationTestAllocateAndFreeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationTestAllocateAndFreeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestReserveMemoryTest {
    pub base: AllocationTest,
}

impl AllocationTestReserveMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_allocator = get_platform_page_allocator();
        let page_size = allocate_page_size();
        let allocation_size = (1 * MB) as usize;
        let mem_addr = allocate_pages(
            page_allocator,
            allocation_size,
            page_size,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(((**(page_allocator
                as *const *const PageAllocatorVtable))
                .get_random_mmap_addr)(page_allocator)),
        );
        let _cmp = cmp_ne_impl_i32_usize(0, page_size);
        rt::check!(_cmp, v8_fatal, c"0 != page_size");
        check_not_null!(mem_addr, c"(mem_addr) != nullptr");
        let commit_size: usize =
            ((**(page_allocator as *const *const PageAllocatorVtable)).commit_page_size)(page_allocator);
        check!(set_permissions_void(page_allocator, mem_addr, commit_size, PageAllocatorPermission::ReadWrite), c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kReadWrite)");
        // Check whether we can write to memory.
        let addr = mem_addr as *mut i32;
        *addr.offset((KB - 1) as isize) = 2;
        check!(set_permissions_void(page_allocator, mem_addr, commit_size, PageAllocatorPermission::NoAccess), c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kNoAccess)");
        free_pages(page_allocator, mem_addr, allocation_size);
    }
}

pub static ALLOCATION_TEST_RESERVE_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_reserve_memory_test_test_info() {
    *ALLOCATION_TEST_RESERVE_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationTestReserveMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReserveMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                175,
            ),
            UniquePtrAllocationTestReserveMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationTestReserveMemoryTest>>(
                    TestFactoryImplVtable::<AllocationTestReserveMemoryTest>::new_allocation_test_reserve_memory_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTestReserveMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AllocationTest::construct(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const ALLOCATION_TEST_RESERVE_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTest::destroy(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestReserveMemoryTestVtable {
    pub destroy: unsafe fn(*mut AllocationTestReserveMemoryTest),
    pub delete: unsafe fn(*mut AllocationTestReserveMemoryTest),
    pub set_up: unsafe fn(*mut AllocationTestReserveMemoryTest),
    pub tear_down: unsafe fn(*mut AllocationTestReserveMemoryTest),
    pub test_body: unsafe fn(*mut AllocationTestReserveMemoryTest),
    pub setup: unsafe fn(*mut AllocationTestReserveMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_RESERVE_MEMORY_TEST_VTABLE: rt::Const<(rt::VTable<AllocationTestReserveMemoryTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationTestReserveMemoryTestVtable {
            destroy: AllocationTestReserveMemoryTest::destroy,
            delete: |p0| unsafe {
                AllocationTestReserveMemoryTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AllocationTestReserveMemoryTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestResizeMemoryTest {
    pub base: AllocationTest,
}

impl AllocationTestResizeMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_allocator = get_platform_page_allocator();
        let reservation_size = (10 * NormalPage::PAGE_SIZE) as usize;
        let page_size = allocate_page_size();
        rt::object!(
            reservation = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                reservation_size,
                PageAllocatorAllocationHint::new(),
                NormalPage::PAGE_SIZE as usize,
                PageAllocatorPermission::ReadWrite
            )
        );
        rt::object!(
            bpa = BoundedPageAllocator::construct(
                page_allocator,
                VirtualMemory::address(reservation),
                reservation_size,
                NormalPage::PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible
            )
        );
        let allocate_at = BoundedPageAllocator::begin(bpa).wrapping_add((8 * NormalPage::PAGE_SIZE) as usize);
        check!(
            BoundedPageAllocator::allocate_pages_at(
                bpa,
                allocate_at,
                NormalPage::PAGE_SIZE as usize,
                PageAllocatorPermission::ReadWrite
            ),
            c"bpa.AllocatePagesAt(allocate_at, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        rt::scoped!(
            VirtualMemory,
            allocation = VirtualMemory::new(bpa as *mut PageAllocator, allocate_at, NormalPage::PAGE_SIZE as usize)
        );
        let byte_address = allocate_at.wrapping_add(NormalPage::PAGE_SIZE as usize).wrapping_sub(page_size) as *mut u8;
        // Not enough space to resize the allocation to 3 pages.
        check!(
            !VirtualMemory::resize(
                &raw mut allocation,
                allocate_at,
                (3 * NormalPage::PAGE_SIZE) as usize,
                PageAllocatorPermission::ReadWrite
            ),
            c"!allocation.Resize(allocate_at, 3 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        // Just enough space to resize the allocation to 2 pages.
        check!(
            VirtualMemory::resize(
                &raw mut allocation,
                allocate_at,
                (2 * NormalPage::PAGE_SIZE) as usize,
                PageAllocatorPermission::ReadWrite
            ),
            c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        let _cmp = cmp_eq_impl_u8_3(*byte_address, 0);
        rt::check!(_cmp, v8_fatal, c"*byte_address == 0");
        // Update byte in allocation. This byte should be cleared during the following
        // Release()/Resize() cycle.
        *byte_address = 42;
        // Shrink down to slightly below 1 page.
        check_4!(
            VirtualMemory::release(
                &raw mut allocation,
                allocate_at.wrapping_add(NormalPage::PAGE_SIZE as usize).wrapping_sub(page_size)
            ),
            c"allocation.Release(allocate_at + NormalPage::kPageSize - page_size)"
        );
        // Resize back to slightly below 2 pages.
        check!(VirtualMemory::resize(&raw mut allocation, allocate_at, ((2 * NormalPage::PAGE_SIZE) as usize).wrapping_sub(page_size), PageAllocatorPermission::ReadWrite), c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize - page_size, PageAllocator::Permission::kReadWrite)");
        // Growing the allocation back again should still result in zero-initialized
        // memory.
        let _cmp = cmp_eq_impl_u8_3(*byte_address, 0);
        rt::check!(_cmp, v8_fatal, c"*byte_address == 0");
    }
}

pub static ALLOCATION_TEST_RESIZE_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_resize_memory_test_test_info() {
    *ALLOCATION_TEST_RESIZE_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationTestResizeMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ResizeMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                197,
            ),
            UniquePtrAllocationTestResizeMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationTestResizeMemoryTest>>(
                    TestFactoryImplVtable::<AllocationTestResizeMemoryTest>::new_allocation_test_resize_memory_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTestResizeMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AllocationTest::construct(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const ALLOCATION_TEST_RESIZE_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTest::destroy(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestResizeMemoryTestVtable {
    pub destroy: unsafe fn(*mut AllocationTestResizeMemoryTest),
    pub delete: unsafe fn(*mut AllocationTestResizeMemoryTest),
    pub set_up: unsafe fn(*mut AllocationTestResizeMemoryTest),
    pub tear_down: unsafe fn(*mut AllocationTestResizeMemoryTest),
    pub test_body: unsafe fn(*mut AllocationTestResizeMemoryTest),
    pub setup: unsafe fn(*mut AllocationTestResizeMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_RESIZE_MEMORY_TEST_VTABLE: rt::Const<(rt::VTable<AllocationTestResizeMemoryTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationTestResizeMemoryTestVtable {
            destroy: AllocationTestResizeMemoryTest::destroy,
            delete: |p0| unsafe {
                AllocationTestResizeMemoryTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AllocationTestResizeMemoryTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestBoundedPageAllocatorInvalidSizesTest {
    pub base: AllocationTest,
}

impl AllocationTestBoundedPageAllocatorInvalidSizesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let page_allocator = get_platform_page_allocator();
        let reservation_size = (10 * NormalPage::PAGE_SIZE) as usize;
        rt::object!(
            reservation = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                reservation_size,
                PageAllocatorAllocationHint::new(),
                NormalPage::PAGE_SIZE as usize,
                PageAllocatorPermission::ReadWrite
            )
        );
        rt::object!(
            bpa = BoundedPageAllocator::construct(
                page_allocator,
                VirtualMemory::address(reservation),
                reservation_size,
                NormalPage::PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible
            )
        );
        for invalid_size in rt::values_in(INVALID_SIZES.p()) {
            check_null!(BoundedPageAllocator::allocate_pages(bpa, std::ptr::null_mut::<rt::c_void>(), invalid_size, NormalPage::PAGE_SIZE as usize, PageAllocatorPermission::ReadWrite), c"(bpa.AllocatePages(nullptr, invalid_size, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)) == nullptr");
            check!(
                !BoundedPageAllocator::allocate_pages_at(
                    bpa,
                    BoundedPageAllocator::begin(bpa),
                    invalid_size,
                    PageAllocatorPermission::ReadWrite
                ),
                c"!bpa.AllocatePagesAt(bpa.begin(), invalid_size, PageAllocator::Permission::kReadWrite)"
            );
            check!(
                !BoundedPageAllocator::reserve_for_shared_memory_mapping(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size
                ),
                c"!bpa.ReserveForSharedMemoryMapping( reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            check!(
                !BoundedPageAllocator::free_pages(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size
                ),
                c"!bpa.FreePages(reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            check!(
                !BoundedPageAllocator::release_pages(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size,
                    0
                ),
                c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), invalid_size, 0)"
            );
        }
        // release_pages with new_size >= size should fail gracefully.
        check!(
            !BoundedPageAllocator::release_pages(
                bpa,
                BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                NormalPage::PAGE_SIZE as usize,
                NormalPage::PAGE_SIZE as usize
            ),
            c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, NormalPage::kPageSize)"
        );
        check!(!BoundedPageAllocator::release_pages(bpa, BoundedPageAllocator::begin(bpa) as *mut rt::c_void, NormalPage::PAGE_SIZE as usize, (2 * NormalPage::PAGE_SIZE) as usize), c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, 2 * NormalPage::kPageSize)");
        // The allocator should remain fully functional and uncorrupted.
        let allocated = BoundedPageAllocator::allocate_pages(
            bpa,
            std::ptr::null_mut::<rt::c_void>(),
            NormalPage::PAGE_SIZE as usize,
            NormalPage::PAGE_SIZE as usize,
            PageAllocatorPermission::ReadWrite,
        );
        check_not_null!(allocated, c"(allocated) != nullptr");
        check!(
            BoundedPageAllocator::free_pages(bpa, allocated, NormalPage::PAGE_SIZE as usize),
            c"bpa.FreePages(allocated, NormalPage::kPageSize)"
        );
    }
}

pub static ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_allocation_test_bounded_page_allocator_invalid_sizes_test_test_info() {
    *ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationTestBoundedPageAllocatorInvalidSizesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BoundedPageAllocatorInvalidSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                241,
            ),
            UniquePtrAllocationTestBoundedPageAllocatorInvalidSizesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationTestBoundedPageAllocatorInvalidSizesTest>>(TestFactoryImplVtable::<AllocationTestBoundedPageAllocatorInvalidSizesTest>::new_allocation_test_bounded_page_allocator_invalid_sizes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static INVALID_SIZES: rt::Const<[usize; 4]> = rt::Const::new([
    0,
    (10 * NormalPage::PAGE_SIZE) as usize + NormalPage::PAGE_SIZE as usize,
    usize::MAX,
    -(NormalPage::PAGE_SIZE as isize) as usize,
]);

impl AllocationTestBoundedPageAllocatorInvalidSizesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AllocationTest::construct(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTest::destroy(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestBoundedPageAllocatorInvalidSizesTestVtable {
    pub destroy: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest),
    pub delete: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest),
    pub set_up: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest),
    pub tear_down: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest),
    pub test_body: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest),
    pub setup: unsafe fn(*mut AllocationTestBoundedPageAllocatorInvalidSizesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationTestBoundedPageAllocatorInvalidSizesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTestBoundedPageAllocatorInvalidSizesTestVtable {
        destroy: AllocationTestBoundedPageAllocatorInvalidSizesTest::destroy,
        delete: |p0| unsafe {
            AllocationTestBoundedPageAllocatorInvalidSizesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationTestBoundedPageAllocatorInvalidSizesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// We use |allocate_at_least| in the accounting allocator, so we check only that
/// we have _at least the expected amount of memory allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAccountingAllocatorCurrentAndMaxTest {
    pub base: AllocationTest,
}

impl AllocationTestAccountingAllocatorCurrentAndMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::scoped!(VectorSegment, segments = VectorSegment::new());
        let _cmp = cmp_eq_impl_i32_usize(0, AccountingAllocator::get_current_memory_usage(allocator));
        rt::check!(_cmp, v8_fatal, c"0 == allocator.GetCurrentMemoryUsage()");
        let _cmp = cmp_eq_impl_i32_usize(0, AccountingAllocator::get_max_memory_usage(allocator));
        rt::check!(_cmp, v8_fatal, c"0 == allocator.GetMaxMemoryUsage()");
        let mut expected_current: usize = 0;
        let mut expected_max: usize = 0;
        for size in rt::values_in(ALLOCATION_SIZES.p()) {
            VectorSegment::push_back_move_move(
                &raw mut segments,
                AccountingAllocator::allocate_segment(allocator, size),
            );
            check_not_null!(*VectorSegment::back(&raw mut segments), c"(segments.back()) != nullptr");
            check_le!(
                size,
                Segment::total_size(*VectorSegment::back(&raw mut segments)),
                c"size <= segments.back()->total_size()"
            );
            expected_current =
                expected_current.wrapping_add(Segment::total_size(*VectorSegment::back(&raw mut segments)));
            if expected_current > expected_max {
                expected_max = expected_current;
            }
            check_eq_3!(
                expected_current,
                AccountingAllocator::get_current_memory_usage(allocator),
                c"expected_current == allocator.GetCurrentMemoryUsage()"
            );
            check_eq_3!(
                expected_max,
                AccountingAllocator::get_max_memory_usage(allocator),
                c"expected_max == allocator.GetMaxMemoryUsage()"
            );
        }
        for segment in
            rt::values(VectorSegment::begin(&raw mut segments).__i, VectorSegment::end(&raw mut segments).__i)
        {
            expected_current = expected_current.wrapping_sub(Segment::total_size(segment));
            AccountingAllocator::return_segment(allocator, segment);
            check_eq_3!(
                expected_current,
                AccountingAllocator::get_current_memory_usage(allocator),
                c"expected_current == allocator.GetCurrentMemoryUsage()"
            );
        }
        check_eq_3!(
            expected_max,
            AccountingAllocator::get_max_memory_usage(allocator),
            c"expected_max == allocator.GetMaxMemoryUsage()"
        );
        let _cmp = cmp_eq_impl_i32_usize(0, AccountingAllocator::get_current_memory_usage(allocator));
        rt::check!(_cmp, v8_fatal, c"0 == allocator.GetCurrentMemoryUsage()");
    }
}

pub static ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_allocation_test_accounting_allocator_current_and_max_test_test_info() {
    *ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAllocationTestAccountingAllocatorCurrentAndMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AccountingAllocatorCurrentAndMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                292,
            ),
            UniquePtrAllocationTestAccountingAllocatorCurrentAndMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AllocationTestAccountingAllocatorCurrentAndMaxTest>>(TestFactoryImplVtable::<AllocationTestAccountingAllocatorCurrentAndMaxTest>::new_allocation_test_accounting_allocator_current_and_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static ALLOCATION_SIZES: rt::Const<[usize; 3]> = rt::Const::new([51, 231, 27]);

impl AllocationTestAccountingAllocatorCurrentAndMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AllocationTest::construct(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
        // We use |allocate_at_least| in the accounting allocator, so we check only that
        // we have _at least the expected amount of memory allocated.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AllocationTest::destroy(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAccountingAllocatorCurrentAndMaxTestVtable {
    pub destroy: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest),
    pub delete: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest),
    pub set_up: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest),
    pub tear_down: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest),
    pub test_body: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest),
    pub setup: unsafe fn(*mut AllocationTestAccountingAllocatorCurrentAndMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<AllocationTestAccountingAllocatorCurrentAndMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTestAccountingAllocatorCurrentAndMaxTestVtable {
        destroy: AllocationTestAccountingAllocatorCurrentAndMaxTest::destroy,
        delete: |p0| unsafe {
            AllocationTestAccountingAllocatorCurrentAndMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AllocationTestAccountingAllocatorCurrentAndMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
