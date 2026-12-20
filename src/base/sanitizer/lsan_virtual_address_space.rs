// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-virtual-address-space.cc, src/base/sanitizer/lsan-virtual-address-space.h

use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpace_vtable};
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;

impl LsanVirtualAddressSpace {
    pub unsafe fn ctor(this: *mut Self, mut vas: unique_ptr_VirtualAddressSpace) {
        let _vas = rt::guard(&raw mut vas);
        *(this as *mut VirtualAddressSpace) = VirtualAddressSpace::new(
            VirtualAddressSpace::page_size(vas.op_arrow()),
            VirtualAddressSpace::allocation_granularity(vas.op_arrow()),
            VirtualAddressSpace::base(vas.op_arrow()),
            VirtualAddressSpace::size(vas.op_arrow()),
            VirtualAddressSpace::max_page_permissions(vas.op_arrow()),
        );
        (*this).base.vptr = &raw const LsanVirtualAddressSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).vas_ = unique_ptr_VirtualAddressSpace::new(&raw mut vas);
    }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        let this_1 = (*this).vas_.op_arrow();
        let result: usize = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            this_1,
            hint,
            size,
            alignment,
            permissions,
        );
        result
    }

    pub unsafe fn FreePages(this: *mut Self, address: usize, size: usize) {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).FreePages)(this_1, address, size);
    }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        let this_1 = (*this).vas_.op_arrow();
        let result: usize = ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocateSharedPages)(
            this_1,
            hint,
            size,
            permissions,
            rt::same_bytes(handle),
            offset,
        );
        result
    }

    pub unsafe fn FreeSharedPages(this: *mut Self, address: usize, size: usize) {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).FreeSharedPages)(this_1, address, size);
    }

    pub unsafe fn AllocateSubspace(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: __Cr_optional_15d95<i32>,
        handle: __Cr_optional_15d95<SharedMemoryHandle>,
    ) -> unique_ptr_VirtualAddressSpace {
        let this_1 = (*this).vas_.op_arrow();
        let mut subspace: unique_ptr_VirtualAddressSpace = ((**(this_1 as *const *const VirtualAddressSpace_vtable))
            .AllocateSubspace)(
            this_1,
            hint,
            size,
            alignment,
            max_page_permissions,
            rt::same_bytes(key),
            rt::same_bytes(handle),
        );
        let _subspace = rt::guard(&raw mut subspace);
        core::mem::forget(_subspace);
        subspace
    }
}

/// This is a v8::VirtualAddressSpace implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER is
/// defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpace {
    pub base: VirtualAddressSpace,
    pub vas_: unique_ptr_VirtualAddressSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpace_vtable {
    pub destroy: unsafe fn(*mut LsanVirtualAddressSpace),
    pub delete: unsafe fn(*mut LsanVirtualAddressSpace),
    pub SetRandomSeed: unsafe fn(*mut LsanVirtualAddressSpace, isize),
    pub RandomPageAddress: unsafe fn(*mut LsanVirtualAddressSpace) -> usize,
    pub AllocatePages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub AllocateSharedPages:
        unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut LsanVirtualAddressSpace) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut LsanVirtualAddressSpace) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut LsanVirtualAddressSpace,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut LsanVirtualAddressSpace, *const basic_string<i8>) -> bool,
}

pub static LsanVirtualAddressSpace_VTABLE: rt::Const<(rt::VTable<LsanVirtualAddressSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LsanVirtualAddressSpace_vtable {
            destroy: LsanVirtualAddressSpace::dtor,
            delete: |p0| unsafe {
                LsanVirtualAddressSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: LsanVirtualAddressSpace::SetRandomSeed,
            RandomPageAddress: LsanVirtualAddressSpace::RandomPageAddress,
            AllocatePages: LsanVirtualAddressSpace::AllocatePages,
            FreePages: LsanVirtualAddressSpace::FreePages,
            SetPagePermissions: LsanVirtualAddressSpace::SetPagePermissions,
            AllocateGuardRegion: LsanVirtualAddressSpace::AllocateGuardRegion,
            FreeGuardRegion: LsanVirtualAddressSpace::FreeGuardRegion,
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| unsafe {
                LsanVirtualAddressSpace::AllocateSharedPages(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            FreeSharedPages: LsanVirtualAddressSpace::FreeSharedPages,
            ActiveMemoryProtectionKey: LsanVirtualAddressSpace::ActiveMemoryProtectionKey,
            CanAllocateSubspaces: LsanVirtualAddressSpace::CanAllocateSubspaces,
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                LsanVirtualAddressSpace::AllocateSubspace(p0, p1, p2, p3, p4, rt::same_bytes(p5), rt::same_bytes(p6))
            },
            RecommitPages: LsanVirtualAddressSpace::RecommitPages,
            DiscardSystemPages: LsanVirtualAddressSpace::DiscardSystemPages,
            DecommitPages: LsanVirtualAddressSpace::DecommitPages,
            SetName: |p0, p1| unsafe { VirtualAddressSpace::SetName(p0 as *mut VirtualAddressSpace, p1) },
        },
    },));

impl LsanVirtualAddressSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_VirtualAddressSpace::__Cr_dtor_1d2df(&raw mut (*this).vas_);
        VirtualAddressSpace::dtor(this as *mut VirtualAddressSpace);
    }

    #[inline]
    pub unsafe fn SetRandomSeed(this: *mut Self, seed: isize) {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetRandomSeed)(this_1, seed);
    }

    #[inline]
    pub unsafe fn RandomPageAddress(this: *mut Self) -> usize {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).RandomPageAddress)(this_1)
    }

    #[inline]
    pub unsafe fn SetPagePermissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
            this_1,
            address,
            size,
            permissions,
        )
    }

    #[inline]
    pub unsafe fn RecommitPages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).RecommitPages)(this_1, address, size, permissions)
    }

    #[inline]
    pub unsafe fn AllocateGuardRegion(this: *mut Self, address: usize, size: usize) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).AllocateGuardRegion)(this_1, address, size)
    }

    #[inline]
    pub unsafe fn FreeGuardRegion(this: *mut Self, address: usize, size: usize) {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).FreeGuardRegion)(this_1, address, size);
    }

    #[inline]
    pub unsafe fn CanAllocateSubspaces(this: *mut Self) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).CanAllocateSubspaces)(this_1)
    }

    #[inline]
    pub unsafe fn ActiveMemoryProtectionKey(this: *mut Self) -> __Cr_optional_15d95<i32> {
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }

    #[inline]
    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).DiscardSystemPages)(this_1, address, size)
    }

    #[inline]
    pub unsafe fn DecommitPages(this: *mut Self, address: usize, size: usize) -> bool {
        let this_1 = (*this).vas_.op_arrow();
        ((**(this_1 as *const *const VirtualAddressSpace_vtable)).DecommitPages)(this_1, address, size)
    }
}
