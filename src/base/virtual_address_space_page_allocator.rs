// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space-page-allocator.cc, src/base/virtual-address-space-page-allocator.h

use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PagePermissions, VirtualAddressSpace,
    VirtualAddressSpace_vtable, page_permissions,
};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_SharedMemory_2ba76;
use crate::lib::__utility::pair::pair;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_usize_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

pub unsafe fn ConvertPageAllocatorPermission(permission: PageAllocator_Permission) -> PagePermissions {
    match permission {
        PageAllocator::kNoAccess => return page_permissions::kNoAccess,
        PageAllocator::kRead => return page_permissions::kRead,
        PageAllocator::kReadWrite => return page_permissions::kReadWrite,
        PageAllocator::kReadWriteExecute => return page_permissions::kReadWriteExecute,
        PageAllocator::kReadExecute => return page_permissions::kReadExecute,
        PageAllocator::kNoAccessWillJitLater => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl VirtualAddressSpacePageAllocator {
    pub unsafe fn ctor(this: *mut Self, vas: *mut VirtualAddressSpace) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = &raw const VirtualAddressSpacePageAllocator_VTABLE.0.0.slots as *const rt::Table;
        (*this).vas_ = vas;
        (*this).resized_allocations_ = unordered_map_usize_usize::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocator_Permission,
    ) -> *mut rt::c_void {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            (*this).vas_,
            hint as usize,
            size,
            alignment,
            ConvertPageAllocatorPermission(access),
        ) as *mut rt::c_void
    }

    pub unsafe fn FreePages(this: *mut Self, ptr: *mut rt::c_void, mut size: usize) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let address = ptr as usize;
        // Was this allocation resized previously? If so, use the original size.
        let result = unordered_map_usize_usize::__Cr_find_usize_ref_ddded(
            &raw mut (*this).resized_allocations_,
            &raw const address,
        );
        if !__Cr_op_eq_T_T_95895::<usize, usize>(
            result,
            unordered_map_usize_usize::end(&raw mut (*this).resized_allocations_),
        ) {
            size = (*result.op_arrow()).second;
            unordered_map_usize_usize::__Cr_erase_T_d10a5(&raw mut (*this).resized_allocations_, result);
        }
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).FreePages)((*this).vas_, address, size);
        true
    }

    pub unsafe fn ReleasePages(this: *mut Self, ptr: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        // The VirtualAddressSpace class doesn't support this method because it can't
        // be properly implemented on top of Windows placeholder mappings (they cannot
        // be partially freed or resized while being allocated). Instead, we emulate
        // this behaviour by decommitting the released pages, which in effect achieves
        // exactly what ReleasePages would normally do as well. However, we still need
        // to pass the original size to FreePages eventually, so we'll need to keep
        // track of that.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Will fail if the allocation was resized previously, which is desired.
        let address = ptr as usize;
        unordered_map_usize_usize::__Cr_insert_T_c5501(
            &raw mut (*this).resized_allocations_,
            &mut pair::<usize, usize>::__Cr_new_T_T_155_a811d(address, size),
        );
        rt::check!(
            ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).DecommitPages)(
                (*this).vas_,
                address.wrapping_add(new_size),
                size.wrapping_sub(new_size)
            ),
            V8_Fatal,
            c"vas_->DecommitPages(address + new_size, size - new_size)"
        );
        true
    }

    pub unsafe fn SetPermissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetPagePermissions)(
            (*this).vas_,
            address as usize,
            size,
            ConvertPageAllocatorPermission(access),
        )
    }

    pub unsafe fn RecommitPages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocator_Permission,
    ) -> bool {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).RecommitPages)(
            (*this).vas_,
            address as usize,
            size,
            ConvertPageAllocatorPermission(access),
        )
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).DiscardSystemPages)(
            (*this).vas_,
            address as usize,
            size,
        )
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).DecommitPages)(
            (*this).vas_,
            address as usize,
            size,
        )
    }

    pub unsafe fn SealPages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool { false }
}

/// This class bridges a VirtualAddressSpace, the future memory management API,
/// to a PageAllocator, the current API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocator {
    pub base: PageAllocator,
    /// Client of this class must keep the VirtualAddressSpace alive during the
    /// lifetime of this instance.
    pub vas_: *mut VirtualAddressSpace,
    /// As the VirtualAddressSpace class doesn't support ReleasePages, this map is
    /// required to keep track of the original size of resized page allocations.
    /// See the ReleasePages implementation.
    pub resized_allocations_: unordered_map_usize_usize,
    /// Mutex guarding the above map.
    pub mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocator_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpacePageAllocator),
    pub delete: unsafe fn(*mut VirtualAddressSpacePageAllocator),
    pub AllocatePageSize: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub CommitPageSize: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub SetRandomMmapSeed: unsafe fn(*mut VirtualAddressSpacePageAllocator, isize),
    pub GetRandomMmapAddr: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> *mut rt::c_void,
    pub AllocatePages: unsafe fn(
        *mut VirtualAddressSpacePageAllocator,
        *mut rt::c_void,
        usize,
        usize,
        PageAllocator_Permission,
    ) -> *mut rt::c_void,
    pub AllocatePages_2: unsafe fn(
        *mut VirtualAddressSpacePageAllocator,
        usize,
        usize,
        PageAllocator_Permission,
        PageAllocator_AllocationHint,
    ) -> *mut rt::c_void,
    pub ResizeAllocationAt: unsafe fn(
        *mut VirtualAddressSpacePageAllocator,
        *mut rt::c_void,
        usize,
        usize,
        PageAllocator_Permission,
    ) -> bool,
    pub FreePages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReleasePages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub SetPermissions:
        unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub RecommitPages:
        unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, PageAllocator_Permission) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub SealPages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub ReserveForSharedMemoryMapping: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub AllocateSharedPages: unsafe fn(
        *mut VirtualAddressSpacePageAllocator,
        usize,
        *const rt::c_void,
    ) -> __Cr_unique_ptr_SharedMemory_2ba76,
    pub CanAllocateSharedPages: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> bool,
}

pub static VirtualAddressSpacePageAllocator_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpacePageAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpacePageAllocator_vtable {
            destroy: VirtualAddressSpacePageAllocator::dtor,
            delete: |p0| unsafe {
                VirtualAddressSpacePageAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatePageSize: VirtualAddressSpacePageAllocator::AllocatePageSize,
            CommitPageSize: VirtualAddressSpacePageAllocator::CommitPageSize,
            SetRandomMmapSeed: VirtualAddressSpacePageAllocator::SetRandomMmapSeed,
            GetRandomMmapAddr: VirtualAddressSpacePageAllocator::GetRandomMmapAddr,
            AllocatePages: VirtualAddressSpacePageAllocator::AllocatePages,
            AllocatePages_2: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::AllocatePages(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            ResizeAllocationAt: |p0, p1, p2, p3, p4| unsafe {
                PageAllocator::ResizeAllocationAt(p0 as *mut PageAllocator, p1, p2, p3, p4)
            },
            FreePages: VirtualAddressSpacePageAllocator::FreePages,
            ReleasePages: VirtualAddressSpacePageAllocator::ReleasePages,
            SetPermissions: VirtualAddressSpacePageAllocator::SetPermissions,
            RecommitPages: VirtualAddressSpacePageAllocator::RecommitPages,
            DiscardSystemPages: VirtualAddressSpacePageAllocator::DiscardSystemPages,
            DecommitPages: VirtualAddressSpacePageAllocator::DecommitPages,
            SealPages: VirtualAddressSpacePageAllocator::SealPages,
            ReserveForSharedMemoryMapping: |p0, p1, p2| unsafe {
                PageAllocator::ReserveForSharedMemoryMapping(p0 as *mut PageAllocator, p1, p2)
            },
            AllocateSharedPages: |p0, p1, p2| unsafe {
                PageAllocator::AllocateSharedPages(p0 as *mut PageAllocator, p1, p2)
            },
            CanAllocateSharedPages: |p0| unsafe { PageAllocator::CanAllocateSharedPages(p0 as *mut PageAllocator) },
        },
    },));

impl VirtualAddressSpacePageAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const VirtualAddressSpacePageAllocator_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).mutex_);
        unordered_map_usize_usize::__Cr_dtor_0fbf7(&raw mut (*this).resized_allocations_);
        PageAllocator::dtor(this as *mut PageAllocator);
    }

    #[inline]
    pub unsafe fn AllocatePageSize(this: *mut Self) -> usize {
        VirtualAddressSpace::allocation_granularity((*this).vas_)
    }

    #[inline]
    pub unsafe fn CommitPageSize(this: *mut Self) -> usize { VirtualAddressSpace::page_size((*this).vas_) }

    #[inline]
    pub unsafe fn SetRandomMmapSeed(this: *mut Self, seed: isize) {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).SetRandomSeed)((*this).vas_, seed);
    }

    #[inline]
    pub unsafe fn GetRandomMmapAddr(this: *mut Self) -> *mut rt::c_void {
        ((**((*this).vas_ as *const *const VirtualAddressSpace_vtable)).RandomPageAddress)((*this).vas_)
            as *mut rt::c_void
    }
}
