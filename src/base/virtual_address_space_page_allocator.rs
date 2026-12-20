// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space-page-allocator.cc, src/base/virtual-address-space-page-allocator.h

use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PagePermissions, VirtualAddressSpace,
};
use crate::lib::unordered_map::{UnorderedMapUsizeUsize, eq};
use crate::lib::utility::pair;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocatorSharedMemory;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{Delete, default_delete, unique_ptr};

/// This class bridges a VirtualAddressSpace, the future memory management API,
/// to a PageAllocator, the current API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocator {
    pub base: PageAllocator,
    /// Client of this class must keep the VirtualAddressSpace alive during the
    /// lifetime of this instance.
    pub vas: *mut VirtualAddressSpace,
    /// As the VirtualAddressSpace class doesn't support release_pages, this map is
    /// required to keep track of the original size of resized page allocations.
    /// See the release_pages implementation.
    pub resized_allocations: UnorderedMapUsizeUsize,
    /// Mutex guarding the above map.
    pub mutex: Mutex,
}

impl VirtualAddressSpacePageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const VirtualAddressSpacePageAllocatorVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE);
        Mutex::destroy(&raw mut (*this).mutex);
        UnorderedMapUsizeUsize::destroy(&raw mut (*this).resized_allocations);
        PageAllocator::destroy(this as *mut PageAllocator);
    }

    #[inline]
    pub unsafe fn allocate_page_size(this: *mut Self) -> usize {
        VirtualAddressSpace::allocation_granularity((*this).vas)
    }

    #[inline]
    pub unsafe fn commit_page_size(this: *mut Self) -> usize { VirtualAddressSpace::page_size((*this).vas) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_mmap_seed(this: *mut Self, seed: isize) {
        VirtualAddressSpace::set_random_seed((*this).vas, seed);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_random_mmap_addr(this: *mut Self) -> *mut rt::c_void {
        VirtualAddressSpace::random_page_address((*this).vas) as *mut rt::c_void
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocatorVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpacePageAllocator),
    pub delete: unsafe fn(*mut VirtualAddressSpacePageAllocator),
    pub allocate_page_size: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub commit_page_size: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> usize,
    pub set_random_mmap_seed: unsafe fn(*mut VirtualAddressSpacePageAllocator, isize),
    pub get_random_mmap_addr: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> *mut rt::c_void,
    pub allocate_pages:
        unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize, u32) -> *mut rt::c_void,
    pub allocate_pages_2: unsafe fn(
        *mut VirtualAddressSpacePageAllocator,
        usize,
        usize,
        u32,
        PageAllocatorAllocationHint,
    ) -> *mut rt::c_void,
    pub resize_allocation_at:
        unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize, u32) -> bool,
    pub free_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub release_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, usize) -> bool,
    pub set_permissions: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub recommit_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize, u32) -> bool,
    pub discard_system_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub seal_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub reserve_for_shared_memory_mapping:
        unsafe fn(*mut VirtualAddressSpacePageAllocator, *mut rt::c_void, usize) -> bool,
    pub allocate_shared_pages:
        unsafe fn(
            *mut VirtualAddressSpacePageAllocator,
            usize,
            *const rt::c_void,
        ) -> unique_ptr<PageAllocatorSharedMemory, default_delete<PageAllocatorSharedMemory>>,
    pub can_allocate_shared_pages: unsafe fn(*mut VirtualAddressSpacePageAllocator) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpacePageAllocatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpacePageAllocatorVtable {
        destroy: VirtualAddressSpacePageAllocator::destroy,
        delete: |p0| unsafe {
            VirtualAddressSpacePageAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate_page_size: VirtualAddressSpacePageAllocator::allocate_page_size,
        commit_page_size: VirtualAddressSpacePageAllocator::commit_page_size,
        set_random_mmap_seed: VirtualAddressSpacePageAllocator::set_random_mmap_seed,
        get_random_mmap_addr: VirtualAddressSpacePageAllocator::get_random_mmap_addr,
        allocate_pages: |p0, p1, p2, p3, p4| unsafe {
            VirtualAddressSpacePageAllocator::allocate_pages(p0, p1, p2, p3, PageAllocatorPermission::from_raw(p4))
        },
        allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
            PageAllocator::allocate_pages_usize(
                p0 as *mut PageAllocator,
                p1,
                p2,
                PageAllocatorPermission::from_raw(p3),
                p4,
            )
        },
        resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
            PageAllocator::resize_allocation_at(
                p0 as *mut PageAllocator,
                p1,
                p2,
                p3,
                PageAllocatorPermission::from_raw(p4),
            )
        },
        free_pages: VirtualAddressSpacePageAllocator::free_pages,
        release_pages: VirtualAddressSpacePageAllocator::release_pages,
        set_permissions: |p0, p1, p2, p3| unsafe {
            VirtualAddressSpacePageAllocator::set_permissions(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
        },
        recommit_pages: |p0, p1, p2, p3| unsafe {
            VirtualAddressSpacePageAllocator::recommit_pages(p0, p1, p2, PageAllocatorPermission::from_raw(p3))
        },
        discard_system_pages: VirtualAddressSpacePageAllocator::discard_system_pages,
        decommit_pages: VirtualAddressSpacePageAllocator::decommit_pages,
        seal_pages: VirtualAddressSpacePageAllocator::seal_pages,
        reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
            PageAllocator::reserve_for_shared_memory_mapping(p0 as *mut PageAllocator, p1, p2)
        },
        allocate_shared_pages: |p0, p1, p2| unsafe {
            PageAllocator::allocate_shared_pages(p0 as *mut PageAllocator, p1, p2)
        },
        can_allocate_shared_pages: |p0| unsafe { PageAllocator::can_allocate_shared_pages(p0 as *mut PageAllocator) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(VirtualAddressSpacePageAllocator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn convert_page_allocator_permission(permission: PageAllocatorPermission) -> PagePermissions {
    match permission {
        PageAllocatorPermission::NoAccess => PagePermissions::NoAccess,
        PageAllocatorPermission::Read => PagePermissions::Read,
        PageAllocatorPermission::ReadWrite => PagePermissions::ReadWrite,
        PageAllocatorPermission::ReadWriteExecute => PagePermissions::ReadWriteExecute,
        PageAllocatorPermission::ReadExecute => PagePermissions::ReadExecute,
        PageAllocatorPermission::NoAccessWillJitLater => unreachable!(),
    }
}

impl VirtualAddressSpacePageAllocator {
    pub unsafe fn construct(this: *mut Self, vas: *mut VirtualAddressSpace) {
        *(this as *mut PageAllocator) = PageAllocator::new();
        (*this).base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE);
        (*this).vas = vas;
        (*this).resized_allocations = UnorderedMapUsizeUsize::new();
        Mutex::construct(&raw mut (*this).mutex);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: *mut rt::c_void,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> *mut rt::c_void {
        VirtualAddressSpace::allocate_pages(
            (*this).vas,
            hint as usize,
            size,
            alignment,
            convert_page_allocator_permission(access),
        ) as *mut rt::c_void
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_pages(this: *mut Self, ptr: *mut rt::c_void, mut size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address = ptr as usize;
        // Was this allocation resized previously? If so, use the original size.
        let result = UnorderedMapUsizeUsize::find_mut(&raw mut (*this).resized_allocations, &raw const address);
        if !eq::<usize, usize>(result, UnorderedMapUsizeUsize::end_mut(&raw mut (*this).resized_allocations)) {
            size = (*result.arrow()).second;
            UnorderedMapUsizeUsize::erase(&raw mut (*this).resized_allocations, result);
        }
        VirtualAddressSpace::free_pages((*this).vas, address, size);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_pages(this: *mut Self, ptr: *mut rt::c_void, size: usize, new_size: usize) -> bool {
        // The VirtualAddressSpace class doesn't support this method because it can't
        // be properly implemented on top of Windows placeholder mappings (they cannot
        // be partially freed or resized while being allocated). Instead, we emulate
        // this behaviour by decommitting the released pages, which in effect achieves
        // exactly what release_pages would normally do as well. However, we still need
        // to pass the original size to free_pages eventually, so we'll need to keep
        // track of that.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Will fail if the allocation was resized previously, which is desired.
        let address = ptr as usize;
        UnorderedMapUsizeUsize::insert_move::<pair<usize, usize>>(
            &raw mut (*this).resized_allocations,
            &mut pair::<usize, usize>::with_u1(address, size),
        );
        check!(
            VirtualAddressSpace::decommit_pages(
                (*this).vas,
                address.wrapping_add(new_size),
                size.wrapping_sub(new_size)
            ),
            c"vas_->DecommitPages(address + new_size, size - new_size)"
        );
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        VirtualAddressSpace::set_page_permissions(
            (*this).vas,
            address as usize,
            size,
            convert_page_allocator_permission(access),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: *mut rt::c_void,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        VirtualAddressSpace::recommit_pages(
            (*this).vas,
            address as usize,
            size,
            convert_page_allocator_permission(access),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        VirtualAddressSpace::dyn_discard_system_pages((*this).vas, address as usize, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool {
        VirtualAddressSpace::decommit_pages((*this).vas, address as usize, size)
    }

    pub unsafe fn seal_pages(this: *mut Self, address: *mut rt::c_void, size: usize) -> bool { false }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/virtual_address_space_page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
