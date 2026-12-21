// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/allocation-unittest.cc

use std::ptr;
use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::memory::{
    UniquePtrAllocationTestAccountingAllocatorCurrentAndMaxTest, UniquePtrAllocationTestAllocateAndFreeTest,
    UniquePtrAllocationTestBoundedPageAllocatorInvalidSizesTest, UniquePtrAllocationTestReserveMemoryTest,
    UniquePtrAllocationTestResizeMemoryTest, UniquePtrMemoryAllocationPermissionsTestDoTestTest, allocator,
    make_unique,
};
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::logging::{
    check, check_4, check_eq, check_eq_2, check_le, check_not_null, check_null, cmp_ne_impl_i32_usize, v8_fatal,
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
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, fail,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    pub base: TestWithPlatform,
    pub old_action: sigaction,
}

rt::derives!(MemoryAllocationPermissionsTest, base: TestWithPlatform);

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(MEMORY_ALLOCATION_PERMISSIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAction {
    Read,
    Write,
}

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: Ptr<siginfo_t>, p3: Ptr<rt::c_void>) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let needs_full_access = true;
        MemoryProtectionKey::set_default_permissions_for_all_keys_in_signal_handler(needs_full_access);
        siglongjmp(MEMORY_ALLOCATION_PERMISSIONS_TEST_CONTINUATION.p().raw() as *mut __jmp_buf_tag, 1)
    }

    pub unsafe fn signal_handler_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
        Self::signal_handler(p0, Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        rt::local!(action, sigaction);
        *action.__sigaction_handler.sa_sigaction().m() =
            rt::c_callback(Some(Self::signal_handler_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(action.sa_mask.p().raw());
        action.m().sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action.raw() as *mut rt::c_void, self.old_action.p().raw() as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        // Be a good citizen and restore the old signal handler.
        rt::sigaction(11i32, self.old_action.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn probe_memory(&self, buffer: Ptr<i32>, action: MemoryAction, should_succeed: bool) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        rt::set_jump(
            MEMORY_ALLOCATION_PERMISSIONS_TEST_CONTINUATION.p().raw() as *mut rt::c_void,
            save_sigs,
            || unsafe {
                match action {
                    MemoryAction::Read => {
                        // static_cast to remove the reference and force a memory read.
                        use_!(Use::new::<i32>(Ptr::to(&mut rt::load_volatile(buffer))));
                    }
                    MemoryAction::Write => {
                        rt::store_volatile(buffer, 0i32);
                    }
                }
                if should_succeed {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::Success,
                            c"../../test/unittests/utils/allocation-unittest.cc".p(),
                            98,
                            c"Succeeded".p()
                        )
                    );
                    t_2.assign(t);
                } else {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                                100,
                                c"Failed".p()
                            )
                        );
                        t_2.assign(t);
                    }
                    is_done = true;
                    return;
                }
                is_done = true;
                return;
            },
        );
        if is_done {
            return;
        }
        if should_succeed {
            fail!(c"../../test/unittests/utils/allocation-unittest.cc", 105);
        } else {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::Success,
                    c"../../test/unittests/utils/allocation-unittest.cc".p(),
                    107,
                    c"Succeeded".p()
                )
            );
            t_2.assign(t);
        }
    }

    #[inline]
    pub unsafe fn test_permissions(&self, permission: PageAllocatorPermission, can_read: bool, can_write: bool) {
        let page_allocator = get_platform_page_allocator();
        let page_size = page_allocator.allocate_page_size();
        let buffer =
            allocate_pages(page_allocator, page_size, page_size, permission, PageAllocatorAllocationHint::new())
                .cast::<i32>();
        self.probe_memory(buffer, MemoryAction::Read, can_read);
        self.probe_memory(buffer, MemoryAction::Write, can_write);
        free_pages(page_allocator, buffer.cast(), page_size);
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
        type_info: ptr::null(),
        slots: MemoryAllocationPermissionsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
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

rt::derives!(MemoryAllocationPermissionsTestDoTestTest, base: MemoryAllocationPermissionsTest);

impl MemoryAllocationPermissionsTestDoTestTest {
    pub unsafe fn test_body(&self) {
        self.test_permissions(PageAllocatorPermission::NoAccess, false, false);
        self.test_permissions(PageAllocatorPermission::Read, true, false);
        self.test_permissions(PageAllocatorPermission::ReadWrite, true, true);
        self.test_permissions(PageAllocatorPermission::ReadWriteExecute, true, true);
        self.test_permissions(PageAllocatorPermission::ReadExecute, true, false);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryAllocationPermissionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_memory_allocation_permissions_test(), SuiteApiResolver::<MemoryAllocationPermissionsTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 132), SuiteApiResolver::<MemoryAllocationPermissionsTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryAllocationPermissionsTestDoTestTest>(TestFactoryImpl::<MemoryAllocationPermissionsTestDoTestTest>::new_memory_allocation_permissions_test_do_test_test())).0).release().cast())
    };
}

impl MemoryAllocationPermissionsTestDoTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryAllocationPermissionsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_ALLOCATION_PERMISSIONS_TEST_DO_TEST_TEST_VTABLE));
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemoryAllocationPermissionsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemoryAllocationPermissionsTestDoTestTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut MemoryAllocationPermissionsTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut MemoryAllocationPermissionsTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// Basic tests of allocation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest {
    pub base: TestWithPlatform,
}

rt::derives!(AllocationTest, base: TestWithPlatform);

impl AllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALLOCATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: AllocationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAllocateAndFreeTest {
    pub base: AllocationTest,
}

rt::derives!(AllocationTestAllocateAndFreeTest, base: AllocationTest);

impl AllocationTestAllocateAndFreeTest {
    pub unsafe fn test_body(&self) {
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
            PageAllocatorAllocationHint::new().with_address(page_allocator.get_random_mmap_addr()),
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
            PageAllocatorAllocationHint::new()
                .with_address(aligned_address(page_allocator.get_random_mmap_addr(), big_alignment)),
        );
        check_not_null!(aligned_mem_addr, c"(aligned_mem_addr) != nullptr");
        check_eq!(
            aligned_mem_addr,
            aligned_address(aligned_mem_addr, big_alignment),
            c"aligned_mem_addr == AlignedAddress(aligned_mem_addr, kBigAlignment)"
        );
        free_pages(page_allocator, aligned_mem_addr, allocation_size);
    }
}

pub static ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_allocate_and_free_test_test_info() {
    *ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AllocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AllocateAndFree".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/allocation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    147,
                ))
                .0,
            ),
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                147,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                147,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAllocationTestAllocateAndFreeTest>(
                    TestFactoryImpl::<AllocationTestAllocateAndFreeTest>::new_allocation_test_allocate_and_free_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AllocationTestAllocateAndFreeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALLOCATION_TEST_ALLOCATE_AND_FREE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AllocationTestAllocateAndFreeTestVtable {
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
pub struct AllocationTestReserveMemoryTest {
    pub base: AllocationTest,
}

rt::derives!(AllocationTestReserveMemoryTest, base: AllocationTest);

impl AllocationTestReserveMemoryTest {
    pub unsafe fn test_body(&self) {
        let page_allocator = get_platform_page_allocator();
        let page_size = allocate_page_size();
        let allocation_size = (1 * MB) as usize;
        let mem_addr = allocate_pages(
            page_allocator,
            allocation_size,
            page_size,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(page_allocator.get_random_mmap_addr()),
        );
        let _cmp = cmp_ne_impl_i32_usize(0, page_size);
        rt::check!(_cmp, v8_fatal, c"0 != page_size");
        check_not_null!(mem_addr, c"(mem_addr) != nullptr");
        let commit_size = page_allocator.commit_page_size();
        check!(set_permissions_void(page_allocator, mem_addr, commit_size, PageAllocatorPermission::ReadWrite), c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kReadWrite)");
        // Check whether we can write to memory.
        let addr = mem_addr.cast::<i32>();
        *addr.offset((KB - 1) as isize).m() = 2;
        check!(set_permissions_void(page_allocator, mem_addr, commit_size, PageAllocatorPermission::NoAccess), c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kNoAccess)");
        free_pages(page_allocator, mem_addr, allocation_size);
    }
}

pub static ALLOCATION_TEST_RESERVE_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_reserve_memory_test_test_info() {
    *ALLOCATION_TEST_RESERVE_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AllocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReserveMemory".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/allocation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    175,
                ))
                .0,
            ),
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                175,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                175,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAllocationTestReserveMemoryTest>(
                    TestFactoryImpl::<AllocationTestReserveMemoryTest>::new_allocation_test_reserve_memory_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AllocationTestReserveMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALLOCATION_TEST_RESERVE_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: AllocationTestReserveMemoryTestVtable {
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
pub struct AllocationTestResizeMemoryTest {
    pub base: AllocationTest,
}

rt::derives!(AllocationTestResizeMemoryTest, base: AllocationTest);

impl AllocationTestResizeMemoryTest {
    pub unsafe fn test_body(&self) {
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
                reservation.address(),
                reservation_size,
                NormalPage::PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible
            )
        );
        let allocate_at = bpa.begin().wrapping_add((8 * NormalPage::PAGE_SIZE) as usize);
        check!(
            bpa.allocate_pages_at(allocate_at, NormalPage::PAGE_SIZE as usize, PageAllocatorPermission::ReadWrite),
            c"bpa.AllocatePagesAt(allocate_at, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        rt::scoped!(
            VirtualMemory,
            allocation = VirtualMemory::new(bpa.cast(), allocate_at, NormalPage::PAGE_SIZE as usize)
        );
        let byte_address =
            Ptr::new(allocate_at.wrapping_add(NormalPage::PAGE_SIZE as usize).wrapping_sub(page_size) as *mut u8);
        // Not enough space to resize the allocation to 3 pages.
        check!(
            !allocation.resize(allocate_at, (3 * NormalPage::PAGE_SIZE) as usize, PageAllocatorPermission::ReadWrite),
            c"!allocation.Resize(allocate_at, 3 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        // Just enough space to resize the allocation to 2 pages.
        check!(
            allocation.resize(allocate_at, (2 * NormalPage::PAGE_SIZE) as usize, PageAllocatorPermission::ReadWrite),
            c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        let _cmp = cmp_eq_impl_u8_3(*byte_address, 0);
        rt::check!(_cmp, v8_fatal, c"*byte_address == 0");
        // Update byte in allocation. This byte should be cleared during the following
        // Release()/Resize() cycle.
        *byte_address.m() = 42;
        // Shrink down to slightly below 1 page.
        check_4!(
            allocation.release(allocate_at.wrapping_add(NormalPage::PAGE_SIZE as usize).wrapping_sub(page_size)),
            c"allocation.Release(allocate_at + NormalPage::kPageSize - page_size)"
        );
        // Resize back to slightly below 2 pages.
        check!(allocation.resize(allocate_at, ((2 * NormalPage::PAGE_SIZE) as usize).wrapping_sub(page_size), PageAllocatorPermission::ReadWrite), c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize - page_size, PageAllocator::Permission::kReadWrite)");
        // Growing the allocation back again should still result in zero-initialized
        // memory.
        let _cmp = cmp_eq_impl_u8_3(*byte_address, 0);
        rt::check!(_cmp, v8_fatal, c"*byte_address == 0");
    }
}

pub static ALLOCATION_TEST_RESIZE_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_allocation_test_resize_memory_test_test_info() {
    *ALLOCATION_TEST_RESIZE_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AllocationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ResizeMemory".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/allocation-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    197,
                ))
                .0,
            ),
            get_type_id_allocation_test(),
            SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                197,
            ),
            SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/allocation-unittest.cc".p(),
                197,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAllocationTestResizeMemoryTest>(
                    TestFactoryImpl::<AllocationTestResizeMemoryTest>::new_allocation_test_resize_memory_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AllocationTestResizeMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ALLOCATION_TEST_RESIZE_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: AllocationTestResizeMemoryTestVtable {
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
pub struct AllocationTestBoundedPageAllocatorInvalidSizesTest {
    pub base: AllocationTest,
}

rt::derives!(AllocationTestBoundedPageAllocatorInvalidSizesTest, base: AllocationTest);

impl AllocationTestBoundedPageAllocatorInvalidSizesTest {
    pub unsafe fn test_body(&self) {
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
                reservation.address(),
                reservation_size,
                NormalPage::PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesMustBeZeroInitialized,
                PageFreeingMode::MakeInaccessible
            )
        );
        for invalid_size in rt::values_in(INVALID_SIZES.p()) {
            check_null!(bpa.allocate_pages(Ptr::null(), invalid_size, NormalPage::PAGE_SIZE as usize, PageAllocatorPermission::ReadWrite), c"(bpa.AllocatePages(nullptr, invalid_size, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)) == nullptr");
            check!(
                !bpa.allocate_pages_at(bpa.begin(), invalid_size, PageAllocatorPermission::ReadWrite),
                c"!bpa.AllocatePagesAt(bpa.begin(), invalid_size, PageAllocator::Permission::kReadWrite)"
            );
            check!(
                !bpa.reserve_for_shared_memory_mapping(Ptr::new(bpa.begin() as *mut rt::c_void), invalid_size),
                c"!bpa.ReserveForSharedMemoryMapping( reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            check!(
                !bpa.free_pages(Ptr::new(bpa.begin() as *mut rt::c_void), invalid_size),
                c"!bpa.FreePages(reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            check!(
                !bpa.release_pages(Ptr::new(bpa.begin() as *mut rt::c_void), invalid_size, 0),
                c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), invalid_size, 0)"
            );
        }
        // release_pages with new_size >= size should fail gracefully.
        check!(
            !bpa.release_pages(
                Ptr::new(bpa.begin() as *mut rt::c_void),
                NormalPage::PAGE_SIZE as usize,
                NormalPage::PAGE_SIZE as usize
            ),
            c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, NormalPage::kPageSize)"
        );
        check!(!bpa.release_pages(Ptr::new(bpa.begin() as *mut rt::c_void), NormalPage::PAGE_SIZE as usize, (2 * NormalPage::PAGE_SIZE) as usize), c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, 2 * NormalPage::kPageSize)");
        // The allocator should remain fully functional and uncorrupted.
        let allocated = bpa.allocate_pages(
            Ptr::null(),
            NormalPage::PAGE_SIZE as usize,
            NormalPage::PAGE_SIZE as usize,
            PageAllocatorPermission::ReadWrite,
        );
        check_not_null!(allocated, c"(allocated) != nullptr");
        check!(
            bpa.free_pages(allocated, NormalPage::PAGE_SIZE as usize),
            c"bpa.FreePages(allocated, NormalPage::kPageSize)"
        );
    }
}

pub static ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_allocation_test_bounded_page_allocator_invalid_sizes_test_test_info() {
    *ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"BoundedPageAllocatorInvalidSizes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 241)).0), get_type_id_allocation_test(), SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 241), SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 241), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAllocationTestBoundedPageAllocatorInvalidSizesTest>(TestFactoryImpl::<AllocationTestBoundedPageAllocatorInvalidSizesTest>::new_allocation_test_bounded_page_allocator_invalid_sizes_test())).0).release().cast())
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
    pub unsafe fn construct(&self) {
        AllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ALLOCATION_TEST_BOUNDED_PAGE_ALLOCATOR_INVALID_SIZES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AllocationTestBoundedPageAllocatorInvalidSizesTestVtable {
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

/// We use |AllocateAtLeast| in the accounting allocator, so we check only that
/// we have _at least the expected amount of memory allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTestAccountingAllocatorCurrentAndMaxTest {
    pub base: AllocationTest,
}

rt::derives!(AllocationTestAccountingAllocatorCurrentAndMaxTest, base: AllocationTest);

impl AllocationTestAccountingAllocatorCurrentAndMaxTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::scoped!(
            vector<Ptr<Segment>, allocator<Ptr<Segment>>>,
            segments = vector::<Ptr<Segment>, allocator<Ptr<Segment>>>::new()
        );
        check_eq_2!(0, allocator.get_current_memory_usage(), c"0 == allocator.GetCurrentMemoryUsage()");
        check_eq_2!(0, allocator.get_max_memory_usage(), c"0 == allocator.GetMaxMemoryUsage()");
        let mut expected_current: usize = 0;
        let mut expected_max: usize = 0;
        for size in rt::values_in(ALLOCATION_SIZES.p()) {
            segments.push_back_move(allocator.allocate_segment(size));
            check_not_null!(*segments.back_mut(), c"(segments.back()) != nullptr");
            check_le!(size, (*segments.back_mut()).total_size(), c"size <= segments.back()->total_size()");
            expected_current = expected_current.wrapping_add((*segments.back_mut()).total_size());
            if expected_current > expected_max {
                expected_max = expected_current;
            }
            check_eq!(
                expected_current,
                allocator.get_current_memory_usage(),
                c"expected_current == allocator.GetCurrentMemoryUsage()"
            );
            check_eq!(expected_max, allocator.get_max_memory_usage(), c"expected_max == allocator.GetMaxMemoryUsage()");
        }
        for segment in rt::values(segments.begin_mut().__i, segments.end_mut().__i) {
            expected_current = expected_current.wrapping_sub(segment.total_size());
            allocator.return_segment(segment);
            check_eq!(
                expected_current,
                allocator.get_current_memory_usage(),
                c"expected_current == allocator.GetCurrentMemoryUsage()"
            );
        }
        check_eq!(expected_max, allocator.get_max_memory_usage(), c"expected_max == allocator.GetMaxMemoryUsage()");
        check_eq_2!(0, allocator.get_current_memory_usage(), c"0 == allocator.GetCurrentMemoryUsage()");
    }
}

pub static ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_allocation_test_accounting_allocator_current_and_max_test_test_info() {
    *ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AllocationTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccountingAllocatorCurrentAndMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/allocation-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 292)).0), get_type_id_allocation_test(), SuiteApiResolver::<AllocationTest>::get_set_up_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 292), SuiteApiResolver::<AllocationTest>::get_tear_down_case_or_suite(c"../../test/unittests/utils/allocation-unittest.cc".p(), 292), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAllocationTestAccountingAllocatorCurrentAndMaxTest>(TestFactoryImpl::<AllocationTestAccountingAllocatorCurrentAndMaxTest>::new_allocation_test_accounting_allocator_current_and_max_test())).0).release().cast())
    };
}

pub static ALLOCATION_SIZES: rt::Const<[usize; 3]> = rt::Const::new([51, 231, 27]);

impl AllocationTestAccountingAllocatorCurrentAndMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        AllocationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ALLOCATION_TEST_ACCOUNTING_ALLOCATOR_CURRENT_AND_MAX_TEST_VTABLE));
        // We use |AllocateAtLeast| in the accounting allocator, so we check only that
        // we have _at least the expected amount of memory allocated.
    }

    #[inline]
    pub unsafe fn destroy(&self) { AllocationTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: AllocationTestAccountingAllocatorCurrentAndMaxTestVtable {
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
