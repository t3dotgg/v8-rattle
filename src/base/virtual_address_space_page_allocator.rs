// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space-page-allocator.cc, src/base/virtual-address-space-page-allocator.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission, PagePermissions, VirtualAddressSpace};
use crate::lib::unordered_map::{UnorderedMapUsizeUsize, eq};
use crate::lib::utility::pair;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorSharedMemory};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};

/// This class bridges a VirtualAddressSpace, the future memory management API,
/// to a PageAllocator, the current API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpacePageAllocator {
    pub base: PageAllocator,
    /// Client of this class must keep the VirtualAddressSpace alive during the
    /// lifetime of this instance.
    pub vas: Ptr<VirtualAddressSpace>,
    /// As the VirtualAddressSpace class doesn't support release_pages, this map is
    /// required to keep track of the original size of resized page allocations.
    /// See the release_pages implementation.
    pub resized_allocations: UnorderedMapUsizeUsize,
    /// Mutex guarding the above map.
    pub mutex: Mutex,
}

rt::derives!(VirtualAddressSpacePageAllocator, base: PageAllocator);

impl VirtualAddressSpacePageAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<VirtualAddressSpacePageAllocatorVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE));
        self.mutex.destroy();
        self.resized_allocations.destroy_2();
        PageAllocator::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate_page_size(&self) -> usize { self.vas.allocation_granularity() }

    #[inline]
    pub unsafe fn commit_page_size(&self) -> usize { self.vas.page_size() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_mmap_seed(&self, seed: isize) { self.vas.set_random_seed(seed); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_random_mmap_addr(&self) -> Ptr<rt::c_void> {
        Ptr::new(self.vas.random_page_address() as *mut rt::c_void)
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
    type_info: ptr::null(),
    slots: VirtualAddressSpacePageAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate_page_size: |p0| unsafe { (*p0).allocate_page_size() },
        commit_page_size: |p0| unsafe { (*p0).commit_page_size() },
        set_random_mmap_seed: |p0, p1| unsafe { (*p0).set_random_mmap_seed(p1) },
        get_random_mmap_addr: |p0| unsafe { (*p0).get_random_mmap_addr().raw() },
        allocate_pages: |p0, p1, p2, p3, p4| unsafe {
            (*p0).allocate_pages(Ptr::new(p1), p2, p3, PageAllocatorPermission::from_raw(p4)).raw()
        },
        allocate_pages_2: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut PageAllocator)
                .allocate_pages_usize(p1, p2, PageAllocatorPermission::from_raw(p3), p4)
                .raw()
        },
        resize_allocation_at: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut PageAllocator).resize_allocation_at(
                Ptr::new(p1),
                p2,
                p3,
                PageAllocatorPermission::from_raw(p4),
            )
        },
        free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(Ptr::new(p1), p2) },
        release_pages: |p0, p1, p2, p3| unsafe { (*p0).release_pages(Ptr::new(p1), p2, p3) },
        set_permissions: |p0, p1, p2, p3| unsafe {
            (*p0).set_permissions(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
        },
        recommit_pages: |p0, p1, p2, p3| unsafe {
            (*p0).recommit_pages(Ptr::new(p1), p2, PageAllocatorPermission::from_raw(p3))
        },
        discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(Ptr::new(p1), p2) },
        decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(Ptr::new(p1), p2) },
        seal_pages: |p0, p1, p2| unsafe { (*p0).seal_pages(Ptr::new(p1), p2) },
        reserve_for_shared_memory_mapping: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut PageAllocator).reserve_for_shared_memory_mapping(Ptr::new(p1), p2)
        },
        allocate_shared_pages: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut PageAllocator).allocate_shared_pages(p1, Ptr::new(p2))
        },
        can_allocate_shared_pages: |p0| unsafe { Ptr::new(p0 as *mut PageAllocator).can_allocate_shared_pages() },
    },
},));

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
    pub unsafe fn construct(&self, vas: Ptr<VirtualAddressSpace>) {
        *self.p().cast::<PageAllocator>().m() = PageAllocator::new();
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_PAGE_ALLOCATOR_VTABLE));
        self.m().vas = vas;
        self.m().resized_allocations = UnorderedMapUsizeUsize::new();
        self.mutex.construct();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages(
        &self,
        hint: Ptr<rt::c_void>,
        size: usize,
        alignment: usize,
        access: PageAllocatorPermission,
    ) -> Ptr<rt::c_void> {
        Ptr::new(self.vas.allocate_pages(
            hint.raw() as usize,
            size,
            alignment,
            convert_page_allocator_permission(access),
        ) as *mut rt::c_void)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_pages(&self, ptr: Ptr<rt::c_void>, mut size: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address = ptr.raw() as usize;
        // Was this allocation resized previously? If so, use the original size.
        let result = self.resized_allocations.find_mut_2(address.p());
        if !eq(result, self.resized_allocations.end_mut()) {
            size = result.second;
            self.resized_allocations.erase(result);
        }
        self.vas.free_pages(address, size);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn release_pages(&self, ptr: Ptr<rt::c_void>, size: usize, new_size: usize) -> bool {
        // The VirtualAddressSpace class doesn't support this method because it can't
        // be properly implemented on top of Windows placeholder mappings (they cannot
        // be partially freed or resized while being allocated). Instead, we emulate
        // this behaviour by decommitting the released pages, which in effect achieves
        // exactly what release_pages would normally do as well. However, we still need
        // to pass the original size to free_pages eventually, so we'll need to keep
        // track of that.
        rt::dcheck!(new_size <= size);
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Will fail if the allocation was resized previously, which is desired.
        let address = ptr.raw() as usize;
        self.resized_allocations.insert_move(Ptr::to(&mut pair::with_u1(address, size)));
        check!(
            self.vas.decommit_pages(address.wrapping_add(new_size), size.wrapping_sub(new_size)),
            c"vas_->DecommitPages(address + new_size, size - new_size)"
        );
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        self.vas.set_page_permissions(address.raw() as usize, size, convert_page_allocator_permission(access))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(
        &self,
        address: Ptr<rt::c_void>,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        self.vas.recommit_pages(address.raw() as usize, size, convert_page_allocator_permission(access))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.vas.dyn_discard_system_pages(address.raw() as usize, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn decommit_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool {
        self.vas.decommit_pages(address.raw() as usize, size)
    }

    pub unsafe fn seal_pages(&self, address: Ptr<rt::c_void>, size: usize) -> bool { false }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/virtual_address_space_page_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
