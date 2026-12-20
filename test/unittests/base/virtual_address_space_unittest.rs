// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/virtual-address-space-unittest.cc

use crate::include::v8_platform::{PagePermissions, VirtualAddressSpace, is_subset};
use crate::lib::memory::{
    UniquePtrVirtualAddressSpaceTestTestEmulatedSubspaceTest,
    UniquePtrVirtualAddressSpaceTestTestPagePermissionSubsetsTest, UniquePtrVirtualAddressSpaceTestTestRootSpaceTest,
    UniquePtrVirtualAddressSpaceTestTestSubspaceNamingTest, UniquePtrVirtualAddressSpaceTestTestSubspaceTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional};
use crate::lib::string::{string, strstr};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::virtual_address_space;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::macros::is_aligned;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::base::virtual_address_space::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_usize, cmp_helper_lt_usize_usize, cmp_helper_ne_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

pub const KB: usize = 1024;

pub const MB: usize = KB * 1024;

pub unsafe fn test_random_page_address_generation(space: *mut VirtualAddressSpace) {
    VirtualAddressSpace::set_random_seed(space, *FLAGS_GTEST_RANDOM_SEED.p() as isize);
    for _ in 0..10i32 {
        let addr = VirtualAddressSpace::random_page_address(space);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"addr".as_ptr(),
                c"space->base()".as_ptr(),
                &raw const addr,
                &VirtualAddressSpace::base(space),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"addr".as_ptr(),
                c"space->base() + space->size()".as_ptr(),
                &raw const addr,
                &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_basic_page_allocation(space: *mut VirtualAddressSpace) {
    // Allocation sizes in KB.
    rt::scoped!(vector<usize, allocator<usize>>, allocations = vector::<usize, allocator<usize>>::new());
    let alignment = VirtualAddressSpace::allocation_granularity(space);
    let mut i: usize = 0;
    while i < rt::len(ALLOCATION_SIZES.p()) {
        'next: {
            let size = (*(ALLOCATION_SIZES.p() as *const usize).add(i)).wrapping_mul(KB);
            if !is_aligned(size, VirtualAddressSpace::allocation_granularity(space)) {
                break 'next;
            }
            let allocation = VirtualAddressSpace::allocate_pages(
                space,
                VirtualAddressSpace::NO_HINT,
                size,
                alignment,
                PagePermissions::ReadWrite,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"allocation".as_ptr(),
                    NULL_ADDRESS_STATIC.p(),
                    &raw const allocation,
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
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_usize_usize(
                    &raw mut gtest_ar,
                    c"allocation".as_ptr(),
                    c"space->base()".as_ptr(),
                    &raw const allocation,
                    &VirtualAddressSpace::base(space),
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
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_usize_usize(
                    &raw mut gtest_ar,
                    c"allocation".as_ptr(),
                    c"space->base() + space->size()".as_ptr(),
                    &raw const allocation,
                    &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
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
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut allocations, allocation);
            // Memory must be writable
            *(allocation as *mut usize) = size;
        }
        i += 1;
    }
    // Windows has an allocation granularity of 64KB and macOS could have 16KB, so
    // we won't necessarily have managed to obtain all allocations, but we
    // should've gotten all that are >= 64KB.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ge_usize_usize(
            &raw mut gtest_ar,
            c"allocations.size()".as_ptr(),
            c"11UL".as_ptr(),
            &vector::<usize, allocator<usize>>::size(&raw const allocations),
            &11,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    57,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for allocation in rt::values(
        vector::<usize, allocator<usize>>::begin_mut(&raw mut allocations).__i,
        vector::<usize, allocator<usize>>::end_mut(&raw mut allocations).__i,
    ) {
        // ... and readable
        let size = *(allocation as *mut usize);
        VirtualAddressSpace::free_pages(space, allocation, size);
    }
}

/// Allocation sizes in KB.
pub static ALLOCATION_SIZES: rt::Const<[usize; 21]> =
    rt::Const::new([4, 8, 12, 16, 32, 64, 128, 256, 512, 768, 1024, 768, 512, 256, 128, 64, 32, 16, 12, 8, 4]);

pub unsafe fn test_page_allocation_alignment(space: *mut VirtualAddressSpace) {
    // In multiples of the allocation_granularity.
    let size = VirtualAddressSpace::allocation_granularity(space);
    let mut i: usize = 0;
    while i < rt::len(TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS.p()) {
        let alignment = (*(TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS.p() as *const usize).add(i))
            .wrapping_mul(VirtualAddressSpace::allocation_granularity(space));
        let allocation = VirtualAddressSpace::allocate_pages(
            space,
            VirtualAddressSpace::NO_HINT,
            size,
            alignment,
            PagePermissions::ReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"allocation".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const allocation,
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        77,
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
                    assertion_result: AssertionResult::from_bool(is_aligned(allocation, alignment)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        78,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsAligned(allocation, alignment)".as_ptr(),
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
            cmp_helper_ge_usize_usize(
                &raw mut gtest_ar,
                c"allocation".as_ptr(),
                c"space->base()".as_ptr(),
                &raw const allocation,
                &VirtualAddressSpace::base(space),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_usize(
                &raw mut gtest_ar,
                c"allocation".as_ptr(),
                c"space->base() + space->size()".as_ptr(),
                &raw const allocation,
                &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        VirtualAddressSpace::free_pages(space, allocation, size);
        i += 1;
    }
}

/// In multiples of the allocation_granularity.
pub static TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS: rt::Const<[usize; 7]> = rt::Const::new([1, 2, 4, 8, 16, 32, 64]);

pub unsafe fn test_parent_space_cannot_allocate_in_child_space(
    parent: *mut VirtualAddressSpace,
    child: *mut VirtualAddressSpace,
) {
    VirtualAddressSpace::set_random_seed(child, *FLAGS_GTEST_RANDOM_SEED.p() as isize);
    let chunksize = VirtualAddressSpace::allocation_granularity(parent);
    let alignment = chunksize;
    let start = VirtualAddressSpace::base(child);
    let end = start.wrapping_add(VirtualAddressSpace::size(child));
    for _ in 0..10i32 {
        let hint = VirtualAddressSpace::random_page_address(child);
        let allocation =
            VirtualAddressSpace::allocate_pages(parent, hint, chunksize, alignment, PagePermissions::NoAccess);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"allocation".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const allocation,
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        99,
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
                    assertion_result: AssertionResult::from_bool(allocation < start || allocation >= end),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        100,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"allocation < start || allocation >= end".as_ptr(),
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
        VirtualAddressSpace::free_pages(parent, allocation, chunksize);
    }
}

pub unsafe fn test_shared_page_allocation(space: *mut VirtualAddressSpace) {
    let size: usize = 2usize.wrapping_mul(VirtualAddressSpace::allocation_granularity(space));
    let mut handle = OS::create_shared_memory_handle_for_testing(size);
    if !handle.base.base.base.base.base.has_value() {
        return;
    }
    let mapping1 = VirtualAddressSpace::allocate_shared_pages(
        space,
        VirtualAddressSpace::NO_HINT,
        size,
        PagePermissions::ReadWrite,
        *PlatformSharedMemoryHandle::deref_mut(&raw mut handle),
        0,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_usize(
            &raw mut gtest_ar,
            c"kNullAddress".as_ptr(),
            c"mapping1".as_ptr(),
            NULL_ADDRESS_STATIC.p(),
            &raw const mapping1,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    116,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let mapping2 = VirtualAddressSpace::allocate_shared_pages(
        space,
        VirtualAddressSpace::NO_HINT,
        size,
        PagePermissions::ReadWrite,
        *PlatformSharedMemoryHandle::deref_mut(&raw mut handle),
        0,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_usize(
            &raw mut gtest_ar,
            c"kNullAddress".as_ptr(),
            c"mapping2".as_ptr(),
            NULL_ADDRESS_STATIC.p(),
            &raw const mapping2,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    120,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_usize(
            &raw mut gtest_ar,
            c"mapping1".as_ptr(),
            c"mapping2".as_ptr(),
            &raw const mapping1,
            &raw const mapping2,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    121,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
    let value: i32 = 0x42;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, i32>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"*reinterpret_cast<int*>(mapping2)".as_ptr(),
            &0,
            mapping2 as *mut i32,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    124,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    *(mapping1 as *mut i32) = value;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, i32>(
            &raw mut gtest_ar,
            c"value".as_ptr(),
            c"*reinterpret_cast<int*>(mapping2)".as_ptr(),
            &raw const value,
            mapping2 as *mut i32,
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
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    126,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    VirtualAddressSpace::free_shared_pages(space, mapping1, size);
    VirtualAddressSpace::free_shared_pages(space, mapping2, size);
    OS::destroy_shared_memory_handle(*PlatformSharedMemoryHandle::deref_mut(&raw mut handle));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    pub base: Test,
}

impl VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let no_access = PagePermissions::NoAccess;
        let read = PagePermissions::Read;
        let read_write = PagePermissions::ReadWrite;
        let read_write_execute = PagePermissions::ReadWriteExecute;
        let read_execute = PagePermissions::ReadExecute;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(no_access, no_access)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kNoAccess)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read, no_access)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        142,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kNoAccess)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_write, no_access)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        143,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kNoAccess)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_write_execute, no_access)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        144,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kNoAccess)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_execute, no_access)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        145,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kNoAccess)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(no_access, read)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        147,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kRead)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read, read)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        148,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kRead)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write, read)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        149,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kRead)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_write_execute, read)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        150,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kRead)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_execute, read)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        151,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kRead)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(no_access, read_write)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        153,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadWrite)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read, read_write)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        154,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadWrite)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write, read_write)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        155,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadWrite)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write_execute, read_write)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        156,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadWrite)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_execute, read_write)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        157,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadWrite)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(no_access, read_write_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        159,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadWriteExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read, read_write_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        160,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadWriteExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write, read_write_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        161,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadWriteExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write_execute, read_write_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        162,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadWriteExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_execute, read_write_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        163,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadWriteExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(no_access, read_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        165,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read, read_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        166,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadExecute)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(is_subset(read_write, read_execute)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        167,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadExecute)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_write_execute, read_execute)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        168,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadExecute)".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subset(read_execute, read_execute)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        169,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadExecute)".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"TestPagePermissionSubsets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                134,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                134,
            ),
            UniquePtrVirtualAddressSpaceTestTestPagePermissionSubsetsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<VirtualAddressSpaceTestTestPagePermissionSubsetsTest>,
                    UniquePtrVirtualAddressSpaceTestTestPagePermissionSubsetsTest,
                >(TestFactoryImpl::<
                    VirtualAddressSpaceTestTestPagePermissionSubsetsTest,
                >::new_virtual_address_space_test_test_page_permission_subsets_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_PAGE_PERMISSION_SUBSETS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestPagePermissionSubsetsTestVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest),
    pub set_up: unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest),
    pub tear_down: unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest),
    pub test_body: unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest),
    pub setup:
        unsafe fn(*mut VirtualAddressSpaceTestTestPagePermissionSubsetsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_PAGE_PERMISSION_SUBSETS_TEST_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTestTestPagePermissionSubsetsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTestTestPagePermissionSubsetsTestVtable {
        destroy: VirtualAddressSpaceTestTestPagePermissionSubsetsTest::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpaceTestTestPagePermissionSubsetsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VirtualAddressSpaceTestTestPagePermissionSubsetsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestRootSpaceTest {
    pub base: Test,
}

impl VirtualAddressSpaceTestTestRootSpaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        test_random_page_address_generation(&raw mut (*rootspace).base.base);
        test_basic_page_allocation(&raw mut (*rootspace).base.base);
        test_page_allocation_alignment(&raw mut (*rootspace).base.base);
        test_shared_page_allocation(&raw mut (*rootspace).base.base);
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_root_space_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestRootSpace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 172)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 172), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 172), UniquePtrVirtualAddressSpaceTestTestRootSpaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<VirtualAddressSpaceTestTestRootSpaceTest>, UniquePtrVirtualAddressSpaceTestTestRootSpaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestRootSpaceTest>::new_virtual_address_space_test_test_root_space_test())).0) as *mut TestFactoryBase)
    };
}

impl VirtualAddressSpaceTestTestRootSpaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestRootSpaceTestVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest),
    pub set_up: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest),
    pub tear_down: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest),
    pub test_body: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest),
    pub setup: unsafe fn(*mut VirtualAddressSpaceTestTestRootSpaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTestTestRootSpaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTestTestRootSpaceTestVtable {
        destroy: VirtualAddressSpaceTestTestRootSpaceTest::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpaceTestTestRootSpaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VirtualAddressSpaceTestTestRootSpaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestSubspaceTest {
    pub base: Test,
}

impl VirtualAddressSpaceTestTestSubspaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let subspace_size: usize = 32 * MB;
        let sub_subspace_size: usize = 16 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        if !virtual_address_space::VirtualAddressSpace::can_allocate_subspaces(rootspace) {
            return;
        }
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = virtual_address_space::VirtualAddressSpace::allocate_subspace(rootspace, VirtualAddressSpace::NO_HINT, subspace_size, subspace_alignment, PagePermissions::ReadWrite, optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_unique_ptr_ref::<VirtualAddressSpace>(subspace),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        192,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subspace".as_ptr(),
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
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"subspace->base()".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &VirtualAddressSpace::base(subspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        193,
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
                c"kSubspaceSize".as_ptr(),
                c"subspace->size()".as_ptr(),
                &raw const subspace_size,
                &VirtualAddressSpace::size(subspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        194,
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
                c"PagePermissions::kReadWrite".as_ptr(),
                c"subspace->max_page_permissions()".as_ptr(),
                &PagePermissions::ReadWrite,
                &VirtualAddressSpace::max_page_permissions(subspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        test_random_page_address_generation(subspace.get());
        test_basic_page_allocation(subspace.get());
        test_page_allocation_alignment(subspace.get());
        test_parent_space_cannot_allocate_in_child_space(&raw mut (*rootspace).base.base, subspace.get());
        test_shared_page_allocation(subspace.get());
        // Test sub-subspaces
        if !VirtualAddressSpace::can_allocate_subspaces(subspace.arrow()) {
            return;
        }
        let subsubspace_alignment = VirtualAddressSpace::allocation_granularity(subspace.arrow());
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subsubspace = VirtualAddressSpace::allocate_subspace(subspace.arrow(), VirtualAddressSpace::NO_HINT, sub_subspace_size, subsubspace_alignment, PagePermissions::ReadWrite, optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_unique_ptr_ref::<VirtualAddressSpace>(subsubspace),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subsubspace".as_ptr(),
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
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"subsubspace->base()".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &VirtualAddressSpace::base(subsubspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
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
                c"kSubSubspaceSize".as_ptr(),
                c"subsubspace->size()".as_ptr(),
                &raw const sub_subspace_size,
                &VirtualAddressSpace::size(subsubspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        211,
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
                c"PagePermissions::kReadWrite".as_ptr(),
                c"subsubspace->max_page_permissions()".as_ptr(),
                &PagePermissions::ReadWrite,
                &VirtualAddressSpace::max_page_permissions(subsubspace.arrow()),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        test_random_page_address_generation(subsubspace.get());
        test_basic_page_allocation(subsubspace.get());
        test_page_allocation_alignment(subsubspace.get());
        test_parent_space_cannot_allocate_in_child_space(subspace.get(), subsubspace.get());
        test_shared_page_allocation(subsubspace.get());
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_subspace_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestSubspace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 181)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 181), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 181), UniquePtrVirtualAddressSpaceTestTestSubspaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<VirtualAddressSpaceTestTestSubspaceTest>, UniquePtrVirtualAddressSpaceTestTestSubspaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestSubspaceTest>::new_virtual_address_space_test_test_subspace_test())).0) as *mut TestFactoryBase)
    };
}

impl VirtualAddressSpaceTestTestSubspaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestSubspaceTestVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest),
    pub set_up: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest),
    pub tear_down: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest),
    pub test_body: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest),
    pub setup: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTestTestSubspaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTestTestSubspaceTestVtable {
        destroy: VirtualAddressSpaceTestTestSubspaceTest::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpaceTestTestSubspaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VirtualAddressSpaceTestTestSubspaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    pub base: Test,
}

impl VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let subspace_size: usize = 32 * MB;
        // Size chosen so page allocation tests will obtain pages in both the mapped
        // and the unmapped region.
        let subspace_mapped_size: usize = 1 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_aligned(
                        subspace_mapped_size,
                        VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        231,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsAligned(kSubspaceMappedSize, rootspace.allocation_granularity())".as_ptr(),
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
        let mut reservation = NULL_ADDRESS;
        for _ in 0..10i32 {
            // Reserve the full size first at a random address, then free it again to
            // ensure that there's enough free space behind the final reservation.
            let mut hint = virtual_address_space::VirtualAddressSpace::random_page_address(rootspace);
            reservation = virtual_address_space::VirtualAddressSpace::allocate_pages(
                rootspace,
                hint,
                subspace_size,
                VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base),
                PagePermissions::NoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_usize(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"reservation".as_ptr(),
                    NULL_ADDRESS_STATIC.p(),
                    &raw const reservation,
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
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            hint = reservation;
            virtual_address_space::VirtualAddressSpace::free_pages(rootspace, reservation, subspace_size);
            reservation = virtual_address_space::VirtualAddressSpace::allocate_pages(
                rootspace,
                hint,
                subspace_mapped_size,
                subspace_alignment,
                PagePermissions::NoAccess,
            );
            if reservation == hint {
                break;
            } else {
                virtual_address_space::VirtualAddressSpace::free_pages(rootspace, reservation, subspace_mapped_size);
                reservation = NULL_ADDRESS;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"reservation".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const reservation,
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::object!(
            subspace = EmulatedVirtualAddressSubspace::construct(
                &raw mut (*rootspace).base.base,
                reservation,
                subspace_mapped_size,
                subspace_size
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"reservation".as_ptr(),
                c"subspace.base()".as_ptr(),
                &raw const reservation,
                &VirtualAddressSpace::base(subspace as *const VirtualAddressSpace),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        257,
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
                c"kSubspaceSize".as_ptr(),
                c"subspace.size()".as_ptr(),
                &raw const subspace_size,
                &VirtualAddressSpace::size(subspace as *const VirtualAddressSpace),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        258,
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
                c"rootspace.max_page_permissions()".as_ptr(),
                c"subspace.max_page_permissions()".as_ptr(),
                &VirtualAddressSpace::max_page_permissions(&raw const (*rootspace).base.base),
                &VirtualAddressSpace::max_page_permissions(subspace as *const VirtualAddressSpace),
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        test_random_page_address_generation(subspace as *mut VirtualAddressSpace);
        test_basic_page_allocation(subspace as *mut VirtualAddressSpace);
        test_page_allocation_alignment(subspace as *mut VirtualAddressSpace);
        // An emulated subspace does *not* guarantee that the parent space cannot
        // allocate pages in it, so no test_parent_space_cannot_allocate_in_child_space.
        test_shared_page_allocation(subspace as *mut VirtualAddressSpace);
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_emulated_subspace_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestEmulatedSubspace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 221)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 221), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 221), UniquePtrVirtualAddressSpaceTestTestEmulatedSubspaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<VirtualAddressSpaceTestTestEmulatedSubspaceTest>, UniquePtrVirtualAddressSpaceTestTestEmulatedSubspaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestEmulatedSubspaceTest>::new_virtual_address_space_test_test_emulated_subspace_test())).0) as *mut TestFactoryBase)
    };
}

impl VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestEmulatedSubspaceTestVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest),
    pub set_up: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest),
    pub tear_down: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest),
    pub test_body: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest),
    pub setup: unsafe fn(*mut VirtualAddressSpaceTestTestEmulatedSubspaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTestTestEmulatedSubspaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTestTestEmulatedSubspaceTestVtable {
        destroy: VirtualAddressSpaceTestTestEmulatedSubspaceTest::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpaceTestTestEmulatedSubspaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VirtualAddressSpaceTestTestEmulatedSubspaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test uses SignalSafeMapsParser, which is only available on Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestSubspaceNamingTest {
    pub base: Test,
}

impl VirtualAddressSpaceTestTestSubspaceNamingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let subspace_size: usize = 32 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        if !virtual_address_space::VirtualAddressSpace::can_allocate_subspaces(rootspace) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    275,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = virtual_address_space::VirtualAddressSpace::allocate_subspace(rootspace, VirtualAddressSpace::NO_HINT, subspace_size, subspace_alignment, PagePermissions::ReadWrite, optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_unique_ptr_ref::<VirtualAddressSpace>(subspace),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        281,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subspace".as_ptr(),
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
        rt::scoped!(string, name = string::with_s(c"v8-test-subspace".as_ptr(), rt::zeroed!(allocator<i8>)));
        if !VirtualAddressSpace::dyn_set_name(subspace.arrow(), &raw const name) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<36>(t.live(), rt::literal(b"Memory region naming not supported.\0"))
                    as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    285,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let page_size = VirtualAddressSpace::page_size(subspace.arrow());
        let has_name = |addr: usize, expected_name: *const string| -> bool {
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                            292,
                            string::to_string_view({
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
                }
            }
            loop {
                let mut entry = SignalSafeMapsParser::next(parser);
                if !optional::<MemoryRegion>::to_bool_3(&raw const entry) {
                    break;
                }
                if addr >= (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).start
                    && addr < (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).end
                {
                    return !strstr(
                        &raw mut (*optional::<MemoryRegion>::arrow_mut_memory_region(&raw mut entry)).pathname
                            as *mut i8,
                        string::c_str(expected_name),
                    )
                    .is_null();
                }
            }
            false
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_name(
                        VirtualAddressSpace::base(subspace.arrow()),
                        &raw const name
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        301,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(subspace->base(), kName)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(has_name(
                        VirtualAddressSpace::base(subspace.arrow())
                            .wrapping_add(VirtualAddressSpace::size(subspace.arrow()))
                            .wrapping_sub(1),
                        &raw const name
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        302,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(subspace->base() + subspace->size() - 1, kName)".as_ptr(),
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
        // Allocate a page and check that it has the correct name.
        let page = VirtualAddressSpace::allocate_pages(
            subspace.arrow(),
            VirtualAddressSpace::NO_HINT,
            page_size,
            page_size,
            PagePermissions::ReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_usize(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"page".as_ptr(),
                NULL_ADDRESS_STATIC.p(),
                &raw const page,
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        308,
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
                    assertion_result: AssertionResult::from_bool(has_name(page, &raw const name)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        309,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(page, kName)".as_ptr(),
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
        // Free the page and check that the address range still has the correct name.
        VirtualAddressSpace::free_pages(subspace.arrow(), page, page_size);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(has_name(page, &raw const name)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        313,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(page, kName)".as_ptr(),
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
        // Reallocate the same page and check that it still has the correct name.
        let reallocated_page = VirtualAddressSpace::allocate_pages(
            subspace.arrow(),
            page,
            page_size,
            page_size,
            PagePermissions::ReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"reallocated_page".as_ptr(),
                c"page".as_ptr(),
                &raw const reallocated_page,
                &raw const page,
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
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        318,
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
                    assertion_result: AssertionResult::from_bool(has_name(reallocated_page, &raw const name)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/virtual-address-space-unittest.cc"),
                        319,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(reallocated_page, kName)".as_ptr(),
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

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_subspace_naming_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestSubspaceNaming".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 271)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 271), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(), 271), UniquePtrVirtualAddressSpaceTestTestSubspaceNamingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<VirtualAddressSpaceTestTestSubspaceNamingTest>, UniquePtrVirtualAddressSpaceTestTestSubspaceNamingTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestSubspaceNamingTest>::new_virtual_address_space_test_test_subspace_naming_test())).0) as *mut TestFactoryBase)
    };
}

impl VirtualAddressSpaceTestTestSubspaceNamingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_VTABLE);
        // Test uses SignalSafeMapsParser, which is only available on Linux.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestSubspaceNamingTestVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest),
    pub set_up: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest),
    pub tear_down: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest),
    pub test_body: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest),
    pub setup: unsafe fn(*mut VirtualAddressSpaceTestTestSubspaceNamingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTestTestSubspaceNamingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTestTestSubspaceNamingTestVtable {
        destroy: VirtualAddressSpaceTestTestSubspaceNamingTest::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpaceTestTestSubspaceNamingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VirtualAddressSpaceTestTestSubspaceNamingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
