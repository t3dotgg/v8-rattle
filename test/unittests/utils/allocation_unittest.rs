// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/allocation-unittest.cc

use crate::imports::{sigemptyset, siglongjmp};
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_vtable,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_470f_c470f, make_unique_T_712, unique_ptr_482e, unique_ptr_5c4f, unique_ptr_7a6a, unique_ptr_cc62,
    unique_ptr_e3ec,
};
use crate::lib::__vector::vector::vector_Segment_ptr;
use crate::lib::setjmp::__jmp_buf_tag;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, page_freeing_mode, page_initialization_mode};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr, CmpLEImpl_usize_usize,
    CmpNEImpl_i32_usize, V8_Fatal,
};
use crate::src::base::macros::{AlignedAddress_void, Use};
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{
    AllocatePageSize, AllocatePages, FreePages, GetPlatformPageAllocator, SetPermissions_void_ptr, VirtualMemory,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone_segment::Segment;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_u8_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_AllocationTest, GetTypeId_MemoryAllocationPermissionsTest,
};
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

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
    pub base: WithDefaultPlatformMixin<Test>,
    pub old_action_: sigaction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTest_vtable {
    pub destroy: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub delete: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub SetUp: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub TearDown: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub TestBody: unsafe fn(*mut MemoryAllocationPermissionsTest),
    pub Setup: unsafe fn(*mut MemoryAllocationPermissionsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryAllocationPermissionsTest_VTABLE: rt::Const<(rt::VTable<MemoryAllocationPermissionsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryAllocationPermissionsTest_vtable {
            destroy: MemoryAllocationPermissionsTest::dtor,
            delete: |p0| unsafe {
                MemoryAllocationPermissionsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: MemoryAllocationPermissionsTest::SetUp,
            TearDown: MemoryAllocationPermissionsTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const MemoryAllocationPermissionsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn SignalHandler(signal: i32, info: *mut siginfo_t, p3: *mut rt::c_void) {
        // Since we use siglongjmp to "return" from the signal handler, we need to
        // restore pkey permissions with full access here. Normally we would only
        // give the signal handler read access.
        let kNeedsFullAccess = true;
        MemoryProtectionKey::SetDefaultPermissionsForAllKeysInSignalHandler(kNeedsFullAccess);
        siglongjmp(MemoryAllocationPermissionsTest_continuation_.p() as *mut __jmp_buf_tag, 1)
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::SignalHandler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        rt::sigaction(11i32, action as *const rt::c_void, &raw mut (*this).old_action_ as *mut rt::c_void);
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        // Be a good citizen and restore the old signal handler.
        rt::sigaction(11i32, &raw const (*this).old_action_ as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
    }
}

pub type MemoryAllocationPermissionsTest_MemoryAction = i32;
pub mod memory_allocation_permissions_test_memory_action {
    pub const kRead: i32 = 0;
    pub const kWrite: i32 = 1;
}

impl MemoryAllocationPermissionsTest {
    #[inline]
    pub unsafe fn ProbeMemory(
        this: *mut Self,
        buffer: *mut i32,
        action: MemoryAllocationPermissionsTest_MemoryAction,
        should_succeed: bool,
    ) {
        let save_sigs: i32 = 1;
        let mut is_done = false;
        rt::set_jump(MemoryAllocationPermissionsTest_continuation_.p() as *mut rt::c_void, save_sigs, || unsafe {
            match action {
                memory_allocation_permissions_test_memory_action::kRead => {
                    // static_cast to remove the reference and force a memory read.
                    {
                        let unused_tmp_array_for_use_macro: [Use; 1] =
                            [Use::new::<i32>(&mut rt::load_volatile(buffer))];
                    }
                }
                memory_allocation_permissions_test_memory_action::kWrite => {
                    rt::store_volatile(buffer, 0i32);
                }
                _ => {}
            }
            if should_succeed {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kSuccess,
                        c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                        98,
                        c"Succeeded".as_ptr(),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            } else {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                        100,
                        c"Failed".as_ptr(),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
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
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                    105,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        } else {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kSuccess,
                    c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                    107,
                    c"Succeeded".as_ptr(),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }

    #[inline]
    pub unsafe fn TestPermissions(
        this: *mut Self,
        permission: PageAllocator_Permission,
        can_read: bool,
        can_write: bool,
    ) {
        let page_allocator = GetPlatformPageAllocator();
        let page_size: usize =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator);
        let buffer =
            AllocatePages(page_allocator, page_size, page_size, permission, PageAllocator_AllocationHint::new())
                as *mut i32;
        Self::ProbeMemory(this, buffer, memory_allocation_permissions_test_memory_action::kRead, can_read);
        Self::ProbeMemory(this, buffer, memory_allocation_permissions_test_memory_action::kWrite, can_write);
        FreePages(page_allocator, buffer as *mut rt::c_void, page_size);
    }
}

pub static MemoryAllocationPermissionsTest_continuation_: rt::Global<[__jmp_buf_tag; 1]> = rt::Global::zeroed();

// TODO(almuthanna): This test was skipped because it causes a crash when it is
// ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTest_DoTest_Test {
    pub base: MemoryAllocationPermissionsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocationPermissionsTest_DoTest_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test),
    pub delete: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test),
    pub SetUp: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test),
    pub TearDown: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test),
    pub TestBody: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test),
    pub Setup: unsafe fn(*mut MemoryAllocationPermissionsTest_DoTest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryAllocationPermissionsTest_DoTest_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryAllocationPermissionsTest_DoTest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryAllocationPermissionsTest_DoTest_Test_vtable {
        destroy: MemoryAllocationPermissionsTest_DoTest_Test::dtor,
        delete: |p0| unsafe {
            MemoryAllocationPermissionsTest_DoTest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { MemoryAllocationPermissionsTest::SetUp(p0 as *mut MemoryAllocationPermissionsTest) },
        TearDown: |p0| unsafe { MemoryAllocationPermissionsTest::TearDown(p0 as *mut MemoryAllocationPermissionsTest) },
        TestBody: MemoryAllocationPermissionsTest_DoTest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryAllocationPermissionsTest_DoTest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MemoryAllocationPermissionsTest::ctor(this as *mut MemoryAllocationPermissionsTest);
        *(this as *mut *const rt::Table) =
            &raw const MemoryAllocationPermissionsTest_DoTest_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(almuthanna): This test was skipped because it causes a crash when it is
        // ran on Fuchsia. This issue should be solved later on
        // Ticket: https://crbug.com/1028617
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MemoryAllocationPermissionsTest::TestPermissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocator::kNoAccess,
            false,
            false,
        );
        MemoryAllocationPermissionsTest::TestPermissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocator::kRead,
            true,
            false,
        );
        MemoryAllocationPermissionsTest::TestPermissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocator::kReadWrite,
            true,
            true,
        );
        MemoryAllocationPermissionsTest::TestPermissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocator::kReadWriteExecute,
            true,
            true,
        );
        MemoryAllocationPermissionsTest::TestPermissions(
            this as *mut MemoryAllocationPermissionsTest,
            PageAllocator::kReadExecute,
            true,
            false,
        );
    }
}

pub static MemoryAllocationPermissionsTest_DoTest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryAllocationPermissionsTest_DoTest_Test_test_info_() {
    *MemoryAllocationPermissionsTest_DoTest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a6a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryAllocationPermissionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_MemoryAllocationPermissionsTest(),
            SuiteApiResolver::<MemoryAllocationPermissionsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<MemoryAllocationPermissionsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_7a6a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryAllocationPermissionsTest_DoTest_Test>>(
                    TestFactoryImpl::<MemoryAllocationPermissionsTest_DoTest_Test>::internal_new_d7f48(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryAllocationPermissionsTest_DoTest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MemoryAllocationPermissionsTest::dtor(this as *mut MemoryAllocationPermissionsTest);
    }
}

// Basic tests of allocation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_vtable {
    pub destroy: unsafe fn(*mut AllocationTest),
    pub delete: unsafe fn(*mut AllocationTest),
    pub SetUp: unsafe fn(*mut AllocationTest),
    pub TearDown: unsafe fn(*mut AllocationTest),
    pub TestBody: unsafe fn(*mut AllocationTest),
    pub Setup: unsafe fn(*mut AllocationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_VTABLE: rt::Const<(rt::VTable<AllocationTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTest_vtable {
        destroy: AllocationTest::dtor,
        delete: |p0| unsafe {
            AllocationTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const AllocationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_AllocateAndFree_Test {
    pub base: AllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_AllocateAndFree_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationTest_AllocateAndFree_Test),
    pub delete: unsafe fn(*mut AllocationTest_AllocateAndFree_Test),
    pub SetUp: unsafe fn(*mut AllocationTest_AllocateAndFree_Test),
    pub TearDown: unsafe fn(*mut AllocationTest_AllocateAndFree_Test),
    pub TestBody: unsafe fn(*mut AllocationTest_AllocateAndFree_Test),
    pub Setup: unsafe fn(*mut AllocationTest_AllocateAndFree_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_AllocateAndFree_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationTest_AllocateAndFree_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTest_AllocateAndFree_Test_vtable {
        destroy: AllocationTest_AllocateAndFree_Test::dtor,
        delete: |p0| unsafe {
            AllocationTest_AllocateAndFree_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationTest_AllocateAndFree_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationTest_AllocateAndFree_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AllocationTest::ctor(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const AllocationTest_AllocateAndFree_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_size = AllocatePageSize();
        let _cmp = CmpNEImpl_i32_usize(0, page_size);
        rt::check!(_cmp, V8_Fatal, c"0 != page_size");
        let page_allocator = GetPlatformPageAllocator();
        // A large allocation, aligned at native allocation granularity.
        let kAllocationSize = (1 * MB) as usize;
        let mem_addr = AllocatePages(
            page_allocator,
            kAllocationSize,
            page_size,
            PageAllocator::kReadWrite,
            PageAllocator_AllocationHint::new().WithAddress(((**(page_allocator
                as *const *const PageAllocator_vtable))
                .GetRandomMmapAddr)(page_allocator)),
        );
        rt::check!(!mem_addr.is_null(), V8_Fatal, c"(mem_addr) != nullptr");
        FreePages(page_allocator, mem_addr, kAllocationSize);
        // A large allocation, aligned significantly beyond native granularity.
        let kBigAlignment = (64 * MB) as usize;
        let aligned_mem_addr = AllocatePages(
            page_allocator,
            kAllocationSize,
            kBigAlignment,
            PageAllocator::kReadWrite,
            PageAllocator_AllocationHint::new().WithAddress(AlignedAddress_void(
                ((**(page_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(page_allocator),
                kBigAlignment,
            )),
        );
        rt::check!(!aligned_mem_addr.is_null(), V8_Fatal, c"(aligned_mem_addr) != nullptr");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(aligned_mem_addr, AlignedAddress_void(aligned_mem_addr, kBigAlignment));
        rt::check!(_cmp, V8_Fatal, c"aligned_mem_addr == AlignedAddress(aligned_mem_addr, kBigAlignment)");
        FreePages(page_allocator, aligned_mem_addr, kAllocationSize);
    }
}

pub static AllocationTest_AllocateAndFree_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationTest_AllocateAndFree_Test_test_info_() {
    *AllocationTest_AllocateAndFree_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_470f_c470f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateAndFree".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AllocationTest(),
            SuiteApiResolver::<AllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<AllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_470f_c470f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<AllocationTest_AllocateAndFree_Test>>(TestFactoryImpl::<
                        AllocationTest_AllocateAndFree_Test,
                    >::internal_new_06c5c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTest_AllocateAndFree_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTest::dtor(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_ReserveMemory_Test {
    pub base: AllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_ReserveMemory_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationTest_ReserveMemory_Test),
    pub delete: unsafe fn(*mut AllocationTest_ReserveMemory_Test),
    pub SetUp: unsafe fn(*mut AllocationTest_ReserveMemory_Test),
    pub TearDown: unsafe fn(*mut AllocationTest_ReserveMemory_Test),
    pub TestBody: unsafe fn(*mut AllocationTest_ReserveMemory_Test),
    pub Setup: unsafe fn(*mut AllocationTest_ReserveMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_ReserveMemory_Test_VTABLE: rt::Const<
    (rt::VTable<AllocationTest_ReserveMemory_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTest_ReserveMemory_Test_vtable {
        destroy: AllocationTest_ReserveMemory_Test::dtor,
        delete: |p0| unsafe {
            AllocationTest_ReserveMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationTest_ReserveMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationTest_ReserveMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AllocationTest::ctor(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const AllocationTest_ReserveMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_allocator = GetPlatformPageAllocator();
        let page_size = AllocatePageSize();
        let kAllocationSize = (1 * MB) as usize;
        let mem_addr = AllocatePages(
            page_allocator,
            kAllocationSize,
            page_size,
            PageAllocator::kReadWrite,
            PageAllocator_AllocationHint::new().WithAddress(((**(page_allocator
                as *const *const PageAllocator_vtable))
                .GetRandomMmapAddr)(page_allocator)),
        );
        let _cmp = CmpNEImpl_i32_usize(0, page_size);
        rt::check!(_cmp, V8_Fatal, c"0 != page_size");
        rt::check!(!mem_addr.is_null(), V8_Fatal, c"(mem_addr) != nullptr");
        let commit_size: usize =
            ((**(page_allocator as *const *const PageAllocator_vtable)).CommitPageSize)(page_allocator);
        rt::check!(SetPermissions_void_ptr(page_allocator, mem_addr, commit_size, PageAllocator::kReadWrite), V8_Fatal, c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kReadWrite)");
        // Check whether we can write to memory.
        let addr = mem_addr as *mut i32;
        *addr.offset((KB - 1) as isize) = 2;
        rt::check!(SetPermissions_void_ptr(page_allocator, mem_addr, commit_size, PageAllocator::kNoAccess), V8_Fatal, c"v8::internal::SetPermissions(page_allocator, mem_addr, commit_size, PageAllocator::Permission::kNoAccess)");
        FreePages(page_allocator, mem_addr, kAllocationSize);
    }
}

pub static AllocationTest_ReserveMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationTest_ReserveMemory_Test_test_info_() {
    *AllocationTest_ReserveMemory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReserveMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AllocationTest(),
            SuiteApiResolver::<AllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<AllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_cc62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationTest_ReserveMemory_Test>>(TestFactoryImpl::<
                    AllocationTest_ReserveMemory_Test,
                >::internal_new_3400b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTest_ReserveMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTest::dtor(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_ResizeMemory_Test {
    pub base: AllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_ResizeMemory_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationTest_ResizeMemory_Test),
    pub delete: unsafe fn(*mut AllocationTest_ResizeMemory_Test),
    pub SetUp: unsafe fn(*mut AllocationTest_ResizeMemory_Test),
    pub TearDown: unsafe fn(*mut AllocationTest_ResizeMemory_Test),
    pub TestBody: unsafe fn(*mut AllocationTest_ResizeMemory_Test),
    pub Setup: unsafe fn(*mut AllocationTest_ResizeMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_ResizeMemory_Test_VTABLE: rt::Const<(rt::VTable<AllocationTest_ResizeMemory_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationTest_ResizeMemory_Test_vtable {
            destroy: AllocationTest_ResizeMemory_Test::dtor,
            delete: |p0| unsafe {
                AllocationTest_ResizeMemory_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AllocationTest_ResizeMemory_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AllocationTest_ResizeMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AllocationTest::ctor(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const AllocationTest_ResizeMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_allocator = GetPlatformPageAllocator();
        let kReservationSize = (10 * NormalPage::kPageSize) as usize;
        let page_size = AllocatePageSize();
        rt::local!(reservation, VirtualMemory);
        VirtualMemory::ctor_PageAllocator_ptr(
            reservation,
            page_allocator,
            kReservationSize,
            PageAllocator_AllocationHint::new(),
            NormalPage::kPageSize as usize,
            PageAllocator::kReadWrite,
        );
        let _reservation = rt::guard(reservation);
        rt::local!(bpa, BoundedPageAllocator);
        BoundedPageAllocator::ctor(
            bpa,
            page_allocator,
            VirtualMemory::address(reservation),
            kReservationSize,
            NormalPage::kPageSize as usize,
            page_initialization_mode::kAllocatedPagesMustBeZeroInitialized,
            page_freeing_mode::kMakeInaccessible,
        );
        let _bpa = rt::guard(bpa);
        let allocate_at = BoundedPageAllocator::begin(bpa).wrapping_add((8 * NormalPage::kPageSize) as usize);
        rt::check!(
            BoundedPageAllocator::AllocatePagesAt(
                bpa,
                allocate_at,
                NormalPage::kPageSize as usize,
                PageAllocator::kReadWrite
            ),
            V8_Fatal,
            c"bpa.AllocatePagesAt(allocate_at, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        let mut allocation = VirtualMemory::new(bpa as *mut PageAllocator, allocate_at, NormalPage::kPageSize as usize);
        let _allocation = rt::guard(&raw mut allocation);
        let byte_address = allocate_at.wrapping_add(NormalPage::kPageSize as usize).wrapping_sub(page_size) as *mut u8;
        // Not enough space to resize the allocation to 3 pages.
        rt::check!(
            !VirtualMemory::Resize(
                &raw mut allocation,
                allocate_at,
                (3 * NormalPage::kPageSize) as usize,
                PageAllocator::kReadWrite
            ),
            V8_Fatal,
            c"!allocation.Resize(allocate_at, 3 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        // Just enough space to resize the allocation to 2 pages.
        rt::check!(
            VirtualMemory::Resize(
                &raw mut allocation,
                allocate_at,
                (2 * NormalPage::kPageSize) as usize,
                PageAllocator::kReadWrite
            ),
            V8_Fatal,
            c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)"
        );
        let _cmp = CmpEQImpl_u8_i32(*byte_address, 0);
        rt::check!(_cmp, V8_Fatal, c"*byte_address == 0");
        // Update byte in allocation. This byte should be cleared during the following
        // Release()/Resize() cycle.
        *byte_address = 42;
        // Shrink down to slightly below 1 page.
        rt::check!(
            VirtualMemory::Release(
                &raw mut allocation,
                allocate_at.wrapping_add(NormalPage::kPageSize as usize).wrapping_sub(page_size)
            ) != 0,
            V8_Fatal,
            c"allocation.Release(allocate_at + NormalPage::kPageSize - page_size)"
        );
        // Resize back to slightly below 2 pages.
        rt::check!(VirtualMemory::Resize(&raw mut allocation, allocate_at, ((2 * NormalPage::kPageSize) as usize).wrapping_sub(page_size), PageAllocator::kReadWrite), V8_Fatal, c"allocation.Resize(allocate_at, 2 * NormalPage::kPageSize - page_size, PageAllocator::Permission::kReadWrite)");
        // Growing the allocation back again should still result in zero-initialized
        // memory.
        let _cmp = CmpEQImpl_u8_i32(*byte_address, 0);
        rt::check!(_cmp, V8_Fatal, c"*byte_address == 0");
    }
}

pub static AllocationTest_ResizeMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationTest_ResizeMemory_Test_test_info_() {
    *AllocationTest_ResizeMemory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResizeMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AllocationTest(),
            SuiteApiResolver::<AllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver::<AllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                197,
            ),
            unique_ptr_e3ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationTest_ResizeMemory_Test>>(TestFactoryImpl::<
                    AllocationTest_ResizeMemory_Test,
                >::internal_new_e8cee(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTest_ResizeMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTest::dtor(this as *mut AllocationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_BoundedPageAllocatorInvalidSizes_Test {
    pub base: AllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_BoundedPageAllocatorInvalidSizes_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test),
    pub delete: unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test),
    pub SetUp: unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test),
    pub TearDown: unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test),
    pub TestBody: unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test),
    pub Setup:
        unsafe fn(*mut AllocationTest_BoundedPageAllocatorInvalidSizes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_BoundedPageAllocatorInvalidSizes_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationTest_BoundedPageAllocatorInvalidSizes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTest_BoundedPageAllocatorInvalidSizes_Test_vtable {
        destroy: AllocationTest_BoundedPageAllocatorInvalidSizes_Test::dtor,
        delete: |p0| unsafe {
            AllocationTest_BoundedPageAllocatorInvalidSizes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationTest_BoundedPageAllocatorInvalidSizes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationTest_BoundedPageAllocatorInvalidSizes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AllocationTest::ctor(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const AllocationTest_BoundedPageAllocatorInvalidSizes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let page_allocator = GetPlatformPageAllocator();
        let kReservationSize = (10 * NormalPage::kPageSize) as usize;
        rt::local!(reservation, VirtualMemory);
        VirtualMemory::ctor_PageAllocator_ptr(
            reservation,
            page_allocator,
            kReservationSize,
            PageAllocator_AllocationHint::new(),
            NormalPage::kPageSize as usize,
            PageAllocator::kReadWrite,
        );
        let _reservation = rt::guard(reservation);
        rt::local!(bpa, BoundedPageAllocator);
        BoundedPageAllocator::ctor(
            bpa,
            page_allocator,
            VirtualMemory::address(reservation),
            kReservationSize,
            NormalPage::kPageSize as usize,
            page_initialization_mode::kAllocatedPagesMustBeZeroInitialized,
            page_freeing_mode::kMakeInaccessible,
        );
        let _bpa = rt::guard(bpa);
        for invalid_size in
            rt::values_in(AllocationTest_BoundedPageAllocatorInvalidSizes_Test_TestBody_invalid_sizes.p())
        {
            rt::check!(BoundedPageAllocator::AllocatePages(bpa, std::ptr::null_mut::<rt::c_void>(), invalid_size, NormalPage::kPageSize as usize, PageAllocator::kReadWrite).is_null(), V8_Fatal, c"(bpa.AllocatePages(nullptr, invalid_size, NormalPage::kPageSize, PageAllocator::Permission::kReadWrite)) == nullptr");
            rt::check!(
                !BoundedPageAllocator::AllocatePagesAt(
                    bpa,
                    BoundedPageAllocator::begin(bpa),
                    invalid_size,
                    PageAllocator::kReadWrite
                ),
                V8_Fatal,
                c"!bpa.AllocatePagesAt(bpa.begin(), invalid_size, PageAllocator::Permission::kReadWrite)"
            );
            rt::check!(
                !BoundedPageAllocator::ReserveForSharedMemoryMapping(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size
                ),
                V8_Fatal,
                c"!bpa.ReserveForSharedMemoryMapping( reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            rt::check!(
                !BoundedPageAllocator::FreePages(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size
                ),
                V8_Fatal,
                c"!bpa.FreePages(reinterpret_cast<void*>(bpa.begin()), invalid_size)"
            );
            rt::check!(
                !BoundedPageAllocator::ReleasePages(
                    bpa,
                    BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                    invalid_size,
                    0
                ),
                V8_Fatal,
                c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), invalid_size, 0)"
            );
        }
        // ReleasePages with new_size >= size should fail gracefully.
        rt::check!(
            !BoundedPageAllocator::ReleasePages(
                bpa,
                BoundedPageAllocator::begin(bpa) as *mut rt::c_void,
                NormalPage::kPageSize as usize,
                NormalPage::kPageSize as usize
            ),
            V8_Fatal,
            c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, NormalPage::kPageSize)"
        );
        rt::check!(!BoundedPageAllocator::ReleasePages(bpa, BoundedPageAllocator::begin(bpa) as *mut rt::c_void, NormalPage::kPageSize as usize, (2 * NormalPage::kPageSize) as usize), V8_Fatal, c"!bpa.ReleasePages(reinterpret_cast<void*>(bpa.begin()), NormalPage::kPageSize, 2 * NormalPage::kPageSize)");
        // The allocator should remain fully functional and uncorrupted.
        let allocated = BoundedPageAllocator::AllocatePages(
            bpa,
            std::ptr::null_mut::<rt::c_void>(),
            NormalPage::kPageSize as usize,
            NormalPage::kPageSize as usize,
            PageAllocator::kReadWrite,
        );
        rt::check!(!allocated.is_null(), V8_Fatal, c"(allocated) != nullptr");
        rt::check!(
            BoundedPageAllocator::FreePages(bpa, allocated, NormalPage::kPageSize as usize),
            V8_Fatal,
            c"bpa.FreePages(allocated, NormalPage::kPageSize)"
        );
    }
}

pub static AllocationTest_BoundedPageAllocatorInvalidSizes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AllocationTest_BoundedPageAllocatorInvalidSizes_Test_test_info_() {
    *AllocationTest_BoundedPageAllocatorInvalidSizes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c4f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BoundedPageAllocatorInvalidSizes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AllocationTest(),
            SuiteApiResolver::<AllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<AllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                241,
            ),
            unique_ptr_5c4f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationTest_BoundedPageAllocatorInvalidSizes_Test>>(
                    TestFactoryImpl::<AllocationTest_BoundedPageAllocatorInvalidSizes_Test>::internal_new_66be6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTest_BoundedPageAllocatorInvalidSizes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTest::dtor(this as *mut AllocationTest); }
}

pub static AllocationTest_BoundedPageAllocatorInvalidSizes_Test_TestBody_invalid_sizes: rt::Const<[usize; 4]> =
    rt::Const::new([
        0,
        (10 * NormalPage::kPageSize) as usize + NormalPage::kPageSize as usize,
        usize::MAX,
        -(NormalPage::kPageSize as isize) as usize,
    ]);

/// We use |AllocateAtLeast| in the accounting allocator, so we check only that
/// we have _at least_ the expected amount of memory allocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_AccountingAllocatorCurrentAndMax_Test {
    pub base: AllocationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTest_AccountingAllocatorCurrentAndMax_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test),
    pub delete: unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test),
    pub SetUp: unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test),
    pub TearDown: unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test),
    pub TestBody: unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test),
    pub Setup:
        unsafe fn(*mut AllocationTest_AccountingAllocatorCurrentAndMax_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationTest_AccountingAllocatorCurrentAndMax_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationTest_AccountingAllocatorCurrentAndMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationTest_AccountingAllocatorCurrentAndMax_Test_vtable {
        destroy: AllocationTest_AccountingAllocatorCurrentAndMax_Test::dtor,
        delete: |p0| unsafe {
            AllocationTest_AccountingAllocatorCurrentAndMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationTest_AccountingAllocatorCurrentAndMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationTest_AccountingAllocatorCurrentAndMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AllocationTest::ctor(this as *mut AllocationTest);
        *(this as *mut *const rt::Table) =
            &raw const AllocationTest_AccountingAllocatorCurrentAndMax_Test_VTABLE.0.0.slots as *const rt::Table;
        // We use |AllocateAtLeast| in the accounting allocator, so we check only that
        // we have _at least_ the expected amount of memory allocated.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        let mut segments = vector_Segment_ptr::new();
        let _segments = rt::guard(&raw mut segments);
        let _cmp = CmpEQImpl_i32_usize(0, AccountingAllocator::GetCurrentMemoryUsage(allocator));
        rt::check!(_cmp, V8_Fatal, c"0 == allocator.GetCurrentMemoryUsage()");
        let _cmp = CmpEQImpl_i32_usize(0, AccountingAllocator::GetMaxMemoryUsage(allocator));
        rt::check!(_cmp, V8_Fatal, c"0 == allocator.GetMaxMemoryUsage()");
        let mut expected_current: usize = 0;
        let mut expected_max: usize = 0;
        for size in rt::values_in(AllocationTest_AccountingAllocatorCurrentAndMax_Test_TestBody_kAllocationSizes.p()) {
            vector_Segment_ptr::__Cr_push_back_T_780bf(
                &raw mut segments,
                AccountingAllocator::AllocateSegment(allocator, size),
            );
            rt::check!(
                !(*vector_Segment_ptr::back(&raw mut segments)).is_null(),
                V8_Fatal,
                c"(segments.back()) != nullptr"
            );
            let _cmp = CmpLEImpl_usize_usize(size, Segment::total_size(*vector_Segment_ptr::back(&raw mut segments)));
            rt::check!(_cmp, V8_Fatal, c"size <= segments.back()->total_size()");
            expected_current =
                expected_current.wrapping_add(Segment::total_size(*vector_Segment_ptr::back(&raw mut segments)));
            if expected_current > expected_max {
                expected_max = expected_current;
            }
            let _cmp = CmpEQImpl_usize_usize(expected_current, AccountingAllocator::GetCurrentMemoryUsage(allocator));
            rt::check!(_cmp, V8_Fatal, c"expected_current == allocator.GetCurrentMemoryUsage()");
            let _cmp = CmpEQImpl_usize_usize(expected_max, AccountingAllocator::GetMaxMemoryUsage(allocator));
            rt::check!(_cmp, V8_Fatal, c"expected_max == allocator.GetMaxMemoryUsage()");
        }
        for segment in rt::values(
            vector_Segment_ptr::begin(&raw mut segments).__i_,
            vector_Segment_ptr::end(&raw mut segments).__i_,
        ) {
            expected_current = expected_current.wrapping_sub(Segment::total_size(segment));
            AccountingAllocator::ReturnSegment(allocator, segment);
            let _cmp = CmpEQImpl_usize_usize(expected_current, AccountingAllocator::GetCurrentMemoryUsage(allocator));
            rt::check!(_cmp, V8_Fatal, c"expected_current == allocator.GetCurrentMemoryUsage()");
        }
        let _cmp = CmpEQImpl_usize_usize(expected_max, AccountingAllocator::GetMaxMemoryUsage(allocator));
        rt::check!(_cmp, V8_Fatal, c"expected_max == allocator.GetMaxMemoryUsage()");
        let _cmp = CmpEQImpl_i32_usize(0, AccountingAllocator::GetCurrentMemoryUsage(allocator));
        rt::check!(_cmp, V8_Fatal, c"0 == allocator.GetCurrentMemoryUsage()");
    }
}

pub static AllocationTest_AccountingAllocatorCurrentAndMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AllocationTest_AccountingAllocatorCurrentAndMax_Test_test_info_() {
    *AllocationTest_AccountingAllocatorCurrentAndMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_482e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccountingAllocatorCurrentAndMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_AllocationTest(),
            SuiteApiResolver::<AllocationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolver::<AllocationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/utils/allocation-unittest.cc".as_ptr(),
                292,
            ),
            unique_ptr_482e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationTest_AccountingAllocatorCurrentAndMax_Test>>(
                    TestFactoryImpl::<AllocationTest_AccountingAllocatorCurrentAndMax_Test>::internal_new_37638(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationTest_AccountingAllocatorCurrentAndMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationTest::dtor(this as *mut AllocationTest); }
}

pub static AllocationTest_AccountingAllocatorCurrentAndMax_Test_TestBody_kAllocationSizes: rt::Const<[usize; 3]> =
    rt::Const::new([51, 231, 27]);
