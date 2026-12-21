// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/virtual-address-space-unittest.cc

use std::ptr;
use crate::include::v8_platform::{PagePermissions, VirtualAddressSpace, is_subset};
use crate::lib::memory::{
    UniquePtrVirtualAddressSpaceTestTestEmulatedSubspaceTest,
    UniquePtrVirtualAddressSpaceTestTestPagePermissionSubsetsTest, UniquePtrVirtualAddressSpaceTestTestRootSpaceTest,
    UniquePtrVirtualAddressSpaceTestTestSubspaceNamingTest, UniquePtrVirtualAddressSpaceTestTestSubspaceTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_2};
use crate::lib::string::{string, strstr};
use crate::lib::vector::vector;
use crate::src::base::virtual_address_space;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::macros::is_aligned;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_linux::SignalSafeMapsParser;
use crate::src::base::virtual_address_space::{NULL_ADDRESS, NULL_ADDRESS_STATIC};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_ne_4, assert_true, expect_eq,
    expect_false, expect_ge_3, expect_lt, expect_ne_3, expect_true, expect_true_2, gtest_skip,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_RANDOM_SEED, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

pub const KB: usize = 1024;

pub const MB: usize = KB * 1024;

pub unsafe fn test_random_page_address_generation(space: Ptr<VirtualAddressSpace>) {
    space.set_random_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize);
    for _ in 0..10i32 {
        let addr = space.random_page_address();
        expect_ge_3!(
            addr.p(),
            Ptr::to(&mut space.base()),
            c"addr",
            c"space->base()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            24
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_usize(c"addr".p(), c"space->base() + space->size()".p(), addr.p(), Ptr::to(&mut space.base().wrapping_add(space.size()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".p(),
                    25,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub unsafe fn test_basic_page_allocation(space: Ptr<VirtualAddressSpace>) {
    // Allocation sizes in KB.
    rt::scoped!(vector<usize, allocator<usize>>, allocations = vector::<usize, allocator<usize>>::new());
    let alignment = space.allocation_granularity();
    let mut i: usize = 0;
    while i < rt::len(ALLOCATION_SIZES.p()) {
        'next: {
            let size = (*ALLOCATION_SIZES.p().cast::<usize>().add(i)).wrapping_mul(KB);
            if !is_aligned(size, space.allocation_granularity()) {
                break 'next;
            }
            let allocation =
                space.allocate_pages(VirtualAddressSpace::NO_HINT, size, alignment, PagePermissions::ReadWrite);
            assert_ne_4!(
                NULL_ADDRESS_STATIC.p(),
                allocation.p(),
                c"kNullAddress",
                c"allocation",
                c"../../test/unittests/base/virtual-address-space-unittest.cc",
                44
            );
            expect_ge_3!(
                allocation.p(),
                Ptr::to(&mut space.base()),
                c"allocation",
                c"space->base()",
                c"../../test/unittests/base/virtual-address-space-unittest.cc",
                45
            );
            expect_lt!(
                allocation.p(),
                Ptr::to(&mut space.base().wrapping_add(space.size())),
                c"allocation",
                c"space->base() + space->size()",
                c"../../test/unittests/base/virtual-address-space-unittest.cc",
                46
            );
            allocations.push_back_copy_usize_2(allocation);
            // Memory must be writable
            *Ptr::new(allocation as *mut usize).m() = size;
        }
        i += 1;
    }
    // Windows has an allocation granularity of 64KB and macOS could have 16KB, so
    // we won't necessarily have managed to obtain all allocations, but we
    // should've gotten all that are >= 64KB.
    expect_ge_3!(
        Ptr::to(&mut allocations.size()),
        Ptr::to(&mut 11),
        c"allocations.size()",
        c"11UL",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        57
    );
    for allocation in rt::values(allocations.begin_mut().__i, allocations.end_mut().__i) {
        // ... and readable
        let size = *Ptr::new(allocation as *mut usize);
        space.free_pages(allocation, size);
    }
}

/// Allocation sizes in KB.
pub static ALLOCATION_SIZES: rt::Const<[usize; 21]> =
    rt::Const::new([4, 8, 12, 16, 32, 64, 128, 256, 512, 768, 1024, 768, 512, 256, 128, 64, 32, 16, 12, 8, 4]);

pub unsafe fn test_page_allocation_alignment(space: Ptr<VirtualAddressSpace>) {
    // In multiples of the allocation_granularity.
    let size = space.allocation_granularity();
    let mut i: usize = 0;
    while i < rt::len(TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS.p()) {
        let alignment = (*TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS.p().cast::<usize>().add(i))
            .wrapping_mul(space.allocation_granularity());
        let allocation =
            space.allocate_pages(VirtualAddressSpace::NO_HINT, size, alignment, PagePermissions::ReadWrite);
        assert_ne_4!(
            NULL_ADDRESS_STATIC.p(),
            allocation.p(),
            c"kNullAddress",
            c"allocation",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            77
        );
        expect_true!(
            is_aligned(allocation, alignment),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsAligned(allocation, alignment)",
            78
        );
        expect_ge_3!(
            allocation.p(),
            Ptr::to(&mut space.base()),
            c"allocation",
            c"space->base()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            79
        );
        expect_lt!(
            allocation.p(),
            Ptr::to(&mut space.base().wrapping_add(space.size())),
            c"allocation",
            c"space->base() + space->size()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            80
        );
        space.free_pages(allocation, size);
        i += 1;
    }
}

/// In multiples of the allocation_granularity.
pub static TEST_PAGE_ALLOCATION_ALIGNMENT_ALIGNMENTS: rt::Const<[usize; 7]> = rt::Const::new([1, 2, 4, 8, 16, 32, 64]);

pub unsafe fn test_parent_space_cannot_allocate_in_child_space(
    parent: Ptr<VirtualAddressSpace>,
    child: Ptr<VirtualAddressSpace>,
) {
    child.set_random_seed(*FLAGS_GTEST_RANDOM_SEED.p() as isize);
    let chunksize = parent.allocation_granularity();
    let alignment = chunksize;
    let start = child.base();
    let end = start.wrapping_add(child.size());
    for _ in 0..10i32 {
        let hint = child.random_page_address();
        let allocation = parent.allocate_pages(hint, chunksize, alignment, PagePermissions::NoAccess);
        assert_ne_4!(
            NULL_ADDRESS_STATIC.p(),
            allocation.p(),
            c"kNullAddress",
            c"allocation",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            99
        );
        expect_true!(
            allocation < start || allocation >= end,
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"allocation < start || allocation >= end",
            100
        );
        parent.free_pages(allocation, chunksize);
    }
}

pub unsafe fn test_shared_page_allocation(space: Ptr<VirtualAddressSpace>) {
    let size: usize = 2usize.wrapping_mul(space.allocation_granularity());
    let handle = OS::create_shared_memory_handle_for_testing(size);
    if !handle.base.has_value() {
        return;
    }
    let mapping1 = space.allocate_shared_pages(
        VirtualAddressSpace::NO_HINT,
        size,
        PagePermissions::ReadWrite,
        *handle.deref_mut_2(),
        0,
    );
    assert_ne_4!(
        NULL_ADDRESS_STATIC.p(),
        mapping1.p(),
        c"kNullAddress",
        c"mapping1",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        116
    );
    let mapping2 = space.allocate_shared_pages(
        VirtualAddressSpace::NO_HINT,
        size,
        PagePermissions::ReadWrite,
        *handle.deref_mut_2(),
        0,
    );
    assert_ne_4!(
        NULL_ADDRESS_STATIC.p(),
        mapping2.p(),
        c"kNullAddress",
        c"mapping2",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        120
    );
    assert_ne_4!(
        mapping1.p(),
        mapping2.p(),
        c"mapping1",
        c"mapping2",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        121
    );
    let value: i32 = 0x42;
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::new(mapping2 as *mut i32),
        i32,
        i32,
        c"0",
        c"*reinterpret_cast<int*>(mapping2)",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        124
    );
    *Ptr::new(mapping1 as *mut i32).m() = value;
    expect_eq!(
        value.p(),
        Ptr::new(mapping2 as *mut i32),
        i32,
        i32,
        c"value",
        c"*reinterpret_cast<int*>(mapping2)",
        c"../../test/unittests/base/virtual-address-space-unittest.cc",
        126
    );
    space.free_shared_pages(mapping1, size);
    space.free_shared_pages(mapping2, size);
    OS::destroy_shared_memory_handle(*handle.deref_mut_2());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    pub base: Test,
}

rt::derives!(VirtualAddressSpaceTestTestPagePermissionSubsetsTest, base: Test);

impl VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    pub unsafe fn test_body(&self) {
        let no_access = PagePermissions::NoAccess;
        let read = PagePermissions::Read;
        let read_write = PagePermissions::ReadWrite;
        let read_write_execute = PagePermissions::ReadWriteExecute;
        let read_execute = PagePermissions::ReadExecute;
        expect_true!(
            is_subset(no_access, no_access),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kNoAccess, kNoAccess)",
            141
        );
        expect_false!(
            is_subset(read, no_access),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kRead, kNoAccess)",
            142
        );
        expect_false!(
            is_subset(read_write, no_access),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWrite, kNoAccess)",
            143
        );
        expect_false!(
            is_subset(read_write_execute, no_access),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWriteExecute, kNoAccess)",
            144
        );
        expect_false!(
            is_subset(read_execute, no_access),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadExecute, kNoAccess)",
            145
        );
        expect_true!(
            is_subset(no_access, read),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kNoAccess, kRead)",
            147
        );
        expect_true!(
            is_subset(read, read),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kRead, kRead)",
            148
        );
        expect_false!(
            is_subset(read_write, read),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWrite, kRead)",
            149
        );
        expect_false!(
            is_subset(read_write_execute, read),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWriteExecute, kRead)",
            150
        );
        expect_false!(
            is_subset(read_execute, read),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadExecute, kRead)",
            151
        );
        expect_true!(
            is_subset(no_access, read_write),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kNoAccess, kReadWrite)",
            153
        );
        expect_true!(
            is_subset(read, read_write),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kRead, kReadWrite)",
            154
        );
        expect_true!(
            is_subset(read_write, read_write),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWrite, kReadWrite)",
            155
        );
        expect_false!(
            is_subset(read_write_execute, read_write),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWriteExecute, kReadWrite)",
            156
        );
        expect_false!(
            is_subset(read_execute, read_write),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadExecute, kReadWrite)",
            157
        );
        expect_true!(
            is_subset(no_access, read_write_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kNoAccess, kReadWriteExecute)",
            159
        );
        expect_true!(
            is_subset(read, read_write_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kRead, kReadWriteExecute)",
            160
        );
        expect_true!(
            is_subset(read_write, read_write_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWrite, kReadWriteExecute)",
            161
        );
        expect_true!(
            is_subset(read_write_execute, read_write_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWriteExecute, kReadWriteExecute)",
            162
        );
        expect_true!(
            is_subset(read_execute, read_write_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadExecute, kReadWriteExecute)",
            163
        );
        expect_true!(
            is_subset(no_access, read_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kNoAccess, kReadExecute)",
            165
        );
        expect_true!(
            is_subset(read, read_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kRead, kReadExecute)",
            166
        );
        expect_false!(
            is_subset(read_write, read_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWrite, kReadExecute)",
            167
        );
        expect_false!(
            is_subset(read_write_execute, read_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadWriteExecute, kReadExecute)",
            168
        );
        expect_true_2!(
            is_subset(read_execute, read_execute),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsSubset(kReadExecute, kReadExecute)",
            169
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VirtualAddressSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestPagePermissionSubsets".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 134)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 134), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 134), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVirtualAddressSpaceTestTestPagePermissionSubsetsTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestPagePermissionSubsetsTest>::new_virtual_address_space_test_test_page_permission_subsets_test())).0).release().cast())
    };
}

impl VirtualAddressSpaceTestTestPagePermissionSubsetsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_PAGE_PERMISSION_SUBSETS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VirtualAddressSpaceTestTestPagePermissionSubsetsTestVtable {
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
pub struct VirtualAddressSpaceTestTestRootSpaceTest {
    pub base: Test,
}

rt::derives!(VirtualAddressSpaceTestTestRootSpaceTest, base: Test);

impl VirtualAddressSpaceTestTestRootSpaceTest {
    pub unsafe fn test_body(&self) {
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        test_random_page_address_generation(rootspace.base.base.p());
        test_basic_page_allocation(rootspace.base.base.p());
        test_page_allocation_alignment(rootspace.base.base.p());
        test_shared_page_allocation(rootspace.base.base.p());
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_root_space_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VirtualAddressSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestRootSpace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 172)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 172), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 172), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVirtualAddressSpaceTestTestRootSpaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestRootSpaceTest>::new_virtual_address_space_test_test_root_space_test())).0).release().cast())
    };
}

impl VirtualAddressSpaceTestTestRootSpaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_ROOT_SPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VirtualAddressSpaceTestTestRootSpaceTestVtable {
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
pub struct VirtualAddressSpaceTestTestSubspaceTest {
    pub base: Test,
}

rt::derives!(VirtualAddressSpaceTestTestSubspaceTest, base: Test);

impl VirtualAddressSpaceTestTestSubspaceTest {
    pub unsafe fn test_body(&self) {
        let subspace_size: usize = 32 * MB;
        let sub_subspace_size: usize = 16 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        if !rootspace.can_allocate_subspaces() {
            return;
        }
        let subspace_alignment = rootspace.allocation_granularity();
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = rootspace.allocate_subspace(VirtualAddressSpace::NO_HINT, subspace_size, subspace_alignment, PagePermissions::ReadWrite, optional_2::from_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        assert_true!(subspace, c"subspace", 192);
        expect_ne_3!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut subspace.base()),
            c"kNullAddress",
            c"subspace->base()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            193
        );
        expect_eq!(
            subspace_size.p(),
            Ptr::to(&mut subspace.size()),
            usize,
            usize,
            c"kSubspaceSize",
            c"subspace->size()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut PagePermissions::ReadWrite),
            Ptr::to(&mut subspace.max_page_permissions()),
            PagePermissions,
            PagePermissions,
            c"PagePermissions::kReadWrite",
            c"subspace->max_page_permissions()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            195
        );
        test_random_page_address_generation(subspace.get());
        test_basic_page_allocation(subspace.get());
        test_page_allocation_alignment(subspace.get());
        test_parent_space_cannot_allocate_in_child_space(rootspace.base.base.p(), subspace.get());
        test_shared_page_allocation(subspace.get());
        // Test sub-subspaces
        if !subspace.can_allocate_subspaces() {
            return;
        }
        let subsubspace_alignment = subspace.allocation_granularity();
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subsubspace = subspace.allocate_subspace(VirtualAddressSpace::NO_HINT, sub_subspace_size, subsubspace_alignment, PagePermissions::ReadWrite, optional_2::from_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        assert_true!(subsubspace, c"subsubspace", 209);
        expect_ne_3!(
            NULL_ADDRESS_STATIC.p(),
            Ptr::to(&mut subsubspace.base()),
            c"kNullAddress",
            c"subsubspace->base()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            210
        );
        expect_eq!(
            sub_subspace_size.p(),
            Ptr::to(&mut subsubspace.size()),
            usize,
            usize,
            c"kSubSubspaceSize",
            c"subsubspace->size()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            211
        );
        expect_eq!(
            Ptr::to(&mut PagePermissions::ReadWrite),
            Ptr::to(&mut subsubspace.max_page_permissions()),
            PagePermissions,
            PagePermissions,
            c"PagePermissions::kReadWrite",
            c"subsubspace->max_page_permissions()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            212
        );
        test_random_page_address_generation(subsubspace.get());
        test_basic_page_allocation(subsubspace.get());
        test_page_allocation_alignment(subsubspace.get());
        test_parent_space_cannot_allocate_in_child_space(subspace.get(), subsubspace.get());
        test_shared_page_allocation(subsubspace.get());
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_subspace_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VirtualAddressSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestSubspace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 181), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVirtualAddressSpaceTestTestSubspaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestSubspaceTest>::new_virtual_address_space_test_test_subspace_test())).0).release().cast())
    };
}

impl VirtualAddressSpaceTestTestSubspaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VirtualAddressSpaceTestTestSubspaceTestVtable {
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
pub struct VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    pub base: Test,
}

rt::derives!(VirtualAddressSpaceTestTestEmulatedSubspaceTest, base: Test);

impl VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    pub unsafe fn test_body(&self) {
        let subspace_size: usize = 32 * MB;
        // Size chosen so page allocation tests will obtain pages in both the mapped
        // and the unmapped region.
        let subspace_mapped_size: usize = 1 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        let subspace_alignment = rootspace.allocation_granularity();
        assert_true!(
            is_aligned(subspace_mapped_size, rootspace.allocation_granularity()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"IsAligned(kSubspaceMappedSize, rootspace.allocation_granularity())",
            231
        );
        let mut reservation = NULL_ADDRESS;
        for _ in 0..10i32 {
            // Reserve the full size first at a random address, then free it again to
            // ensure that there's enough free space behind the final reservation.
            let mut hint = rootspace.random_page_address();
            reservation = rootspace.allocate_pages(
                hint,
                subspace_size,
                rootspace.allocation_granularity(),
                PagePermissions::NoAccess,
            );
            assert_ne_4!(
                NULL_ADDRESS_STATIC.p(),
                reservation.p(),
                c"kNullAddress",
                c"reservation",
                c"../../test/unittests/base/virtual-address-space-unittest.cc",
                240
            );
            hint = reservation;
            rootspace.free_pages(reservation, subspace_size);
            reservation =
                rootspace.allocate_pages(hint, subspace_mapped_size, subspace_alignment, PagePermissions::NoAccess);
            if reservation == hint {
                break;
            } else {
                rootspace.free_pages(reservation, subspace_mapped_size);
                reservation = NULL_ADDRESS;
            }
        }
        assert_ne_4!(
            NULL_ADDRESS_STATIC.p(),
            reservation.p(),
            c"kNullAddress",
            c"reservation",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            253
        );
        rt::object!(
            subspace = EmulatedVirtualAddressSubspace::construct(
                rootspace.base.base.p(),
                reservation,
                subspace_mapped_size,
                subspace_size
            )
        );
        expect_eq!(
            reservation.p(),
            Ptr::to(&mut subspace.base()),
            usize,
            usize,
            c"reservation",
            c"subspace.base()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            257
        );
        expect_eq!(
            subspace_size.p(),
            Ptr::to(&mut subspace.size()),
            usize,
            usize,
            c"kSubspaceSize",
            c"subspace.size()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            258
        );
        expect_eq!(
            Ptr::to(&mut rootspace.max_page_permissions()),
            Ptr::to(&mut subspace.max_page_permissions()),
            PagePermissions,
            PagePermissions,
            c"rootspace.max_page_permissions()",
            c"subspace.max_page_permissions()",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            259
        );
        test_random_page_address_generation(subspace.cast());
        test_basic_page_allocation(subspace.cast());
        test_page_allocation_alignment(subspace.cast());
        // An emulated subspace does *not* guarantee that the parent space cannot
        // allocate pages in it, so no test_parent_space_cannot_allocate_in_child_space.
        test_shared_page_allocation(subspace.cast());
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_emulated_subspace_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VirtualAddressSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestEmulatedSubspace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 221)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 221), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 221), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVirtualAddressSpaceTestTestEmulatedSubspaceTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestEmulatedSubspaceTest>::new_virtual_address_space_test_test_emulated_subspace_test())).0).release().cast())
    };
}

impl VirtualAddressSpaceTestTestEmulatedSubspaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_EMULATED_SUBSPACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VirtualAddressSpaceTestTestEmulatedSubspaceTestVtable {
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

/// Test uses SignalSafeMapsParser, which is only available on Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTestTestSubspaceNamingTest {
    pub base: Test,
}

rt::derives!(VirtualAddressSpaceTestTestSubspaceNamingTest, base: Test);

impl VirtualAddressSpaceTestTestSubspaceNamingTest {
    pub unsafe fn test_body(&self) {
        let subspace_size: usize = 32 * MB;
        rt::local!(rootspace = virtual_address_space::VirtualAddressSpace::construct());
        if !rootspace.can_allocate_subspaces() {
            gtest_skip!(c"../../test/unittests/base/virtual-address-space-unittest.cc", 275);
        }
        let subspace_alignment = rootspace.allocation_granularity();
        rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = rootspace.allocate_subspace(VirtualAddressSpace::NO_HINT, subspace_size, subspace_alignment, PagePermissions::ReadWrite, optional_2::from_nullopt_t(NULLOPT), PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
        assert_true!(subspace, c"subspace", 281);
        rt::scoped!(string, name = string::with_value(c"v8-test-subspace".p(), rt::zeroed!(allocator<i8>)));
        if !subspace.dyn_set_name(name.p()) {
            {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<36>(Ptr::new(rt::literal(b"Memory region naming not supported.\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".p(),
                        285,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let page_size = subspace.page_size();
        let has_name = |addr: usize, expected_name: Ptr<string>| -> bool {
            rt::object!(parser = SignalSafeMapsParser::construct(-1, true));
            expect_true!(
                parser.is_valid(),
                c"../../test/unittests/base/virtual-address-space-unittest.cc",
                c"parser.IsValid()",
                292
            );
            loop {
                let entry = parser.next();
                if !entry.to_bool_3() {
                    break;
                }
                if addr >= entry.arrow_mut_memory_region().start && addr < entry.arrow_mut_memory_region().end {
                    return !strstr(entry.arrow_mut_memory_region().pathname.p().cast(), expected_name.c_str())
                        .is_null();
                }
            }
            false
        };
        expect_true!(
            has_name(subspace.base(), name.p()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"has_name(subspace->base(), kName)",
            301
        );
        expect_true!(
            has_name(subspace.base().wrapping_add(subspace.size()).wrapping_sub(1), name.p()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"has_name(subspace->base() + subspace->size() - 1, kName)",
            302
        );
        // Allocate a page and check that it has the correct name.
        let page =
            subspace.allocate_pages(VirtualAddressSpace::NO_HINT, page_size, page_size, PagePermissions::ReadWrite);
        assert_ne_4!(
            NULL_ADDRESS_STATIC.p(),
            page.p(),
            c"kNullAddress",
            c"page",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            308
        );
        expect_true!(
            has_name(page, name.p()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"has_name(page, kName)",
            309
        );
        // Free the page and check that the address range still has the correct name.
        subspace.free_pages(page, page_size);
        expect_true!(
            has_name(page, name.p()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"has_name(page, kName)",
            313
        );
        // Reallocate the same page and check that it still has the correct name.
        let reallocated_page = subspace.allocate_pages(page, page_size, page_size, PagePermissions::ReadWrite);
        assert_eq!(
            reallocated_page.p(),
            page.p(),
            usize,
            usize,
            c"reallocated_page",
            c"page",
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            318
        );
        expect_true_2!(
            has_name(reallocated_page, name.p()),
            c"../../test/unittests/base/virtual-address-space-unittest.cc",
            c"has_name(reallocated_page, kName)",
            319
        );
    }
}

pub static VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_virtual_address_space_test_test_subspace_naming_test_test_info() {
    *VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"VirtualAddressSpaceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestSubspaceNaming".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 271), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/virtual-address-space-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrVirtualAddressSpaceTestTestSubspaceNamingTest>(TestFactoryImpl::<VirtualAddressSpaceTestTestSubspaceNamingTest>::new_virtual_address_space_test_test_subspace_naming_test())).0).release().cast())
    };
}

impl VirtualAddressSpaceTestTestSubspaceNamingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_TEST_TEST_SUBSPACE_NAMING_TEST_VTABLE));
        // Test uses SignalSafeMapsParser, which is only available on Linux.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: VirtualAddressSpaceTestTestSubspaceNamingTestVtable {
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
