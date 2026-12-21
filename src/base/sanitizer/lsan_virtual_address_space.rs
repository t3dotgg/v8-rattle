// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-virtual-address-space.cc, src/base/sanitizer/lsan-virtual-address-space.h

use std::ptr;
use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, optional_2};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

/// This is a v8::VirtualAddressSpace implementation that decorates provided page
/// allocator object with leak sanitizer notifications when LEAK_SANITIZER is
/// defined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpace {
    pub base: VirtualAddressSpace,
    pub vas: unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>,
}

rt::derives!(LsanVirtualAddressSpace, base: VirtualAddressSpace);

impl LsanVirtualAddressSpace {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.vas.destroy::<(), (), (), ()>();
        VirtualAddressSpace::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_random_seed(&self, seed: isize) { self.vas.set_random_seed(seed); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn random_page_address(&self) -> usize { self.vas.random_page_address() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.vas.set_page_permissions(address, size, permissions)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.vas.recommit_pages(address, size, permissions)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        self.vas.allocate_guard_region(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free_guard_region(&self, address: usize, size: usize) { self.vas.free_guard_region(address, size); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn can_allocate_subspaces(&self) -> bool { self.vas.can_allocate_subspaces() }

    #[inline]
    pub unsafe fn active_memory_protection_key(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        self.vas.dyn_discard_system_pages(address, size)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool { self.vas.decommit_pages(address, size) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpaceVtable {
    pub destroy: unsafe fn(*mut LsanVirtualAddressSpace),
    pub delete: unsafe fn(*mut LsanVirtualAddressSpace),
    pub set_random_seed: unsafe fn(*mut LsanVirtualAddressSpace, isize),
    pub random_page_address: unsafe fn(*mut LsanVirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut LsanVirtualAddressSpace) -> optional_2<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut LsanVirtualAddressSpace) -> bool,
    pub allocate_subspace: unsafe fn(
        *mut LsanVirtualAddressSpace,
        usize,
        usize,
        usize,
        i32,
        usize,
        usize,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut LsanVirtualAddressSpace, *const string) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<LsanVirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LsanVirtualAddressSpaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_random_seed: |p0, p1| unsafe { (*p0).set_random_seed(p1) },
            random_page_address: |p0| unsafe { (*p0).random_page_address() },
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                (*p0).allocate_pages(p1, p2, p3, PagePermissions::from_raw(p4))
            },
            free_pages: |p0, p1, p2| unsafe { (*p0).free_pages(p1, p2) },
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                (*p0).set_page_permissions(p1, p2, PagePermissions::from_raw(p3))
            },
            allocate_guard_region: |p0, p1, p2| unsafe { (*p0).allocate_guard_region(p1, p2) },
            free_guard_region: |p0, p1, p2| unsafe { (*p0).free_guard_region(p1, p2) },
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).allocate_shared_pages(p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
            },
            free_shared_pages: |p0, p1, p2| unsafe { (*p0).free_shared_pages(p1, p2) },
            active_memory_protection_key: |p0| unsafe { (*p0).active_memory_protection_key() },
            can_allocate_subspaces: |p0| unsafe { (*p0).can_allocate_subspaces() },
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                (*p0).allocate_subspace(
                    p1,
                    p2,
                    p3,
                    PagePermissions::from_raw(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            recommit_pages: |p0, p1, p2, p3| unsafe { (*p0).recommit_pages(p1, p2, PagePermissions::from_raw(p3)) },
            discard_system_pages: |p0, p1, p2| unsafe { (*p0).discard_system_pages(p1, p2) },
            decommit_pages: |p0, p1, p2| unsafe { (*p0).decommit_pages(p1, p2) },
            set_name: |p0, p1| unsafe { Ptr::new(p0 as *mut VirtualAddressSpace).set_name(Ptr::new(p1)) },
        },
    },));

impl LsanVirtualAddressSpace {
    pub unsafe fn construct(&self, mut vas: unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>) {
        let _vas = rt::guard(vas.p());
        *self.p().cast::<VirtualAddressSpace>().m() = VirtualAddressSpace::new(
            vas.page_size(),
            vas.allocation_granularity(),
            vas.base(),
            vas.size(),
            vas.max_page_permissions(),
        );
        self.m().vptr = Ptr::new(rt::table!(LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE));
        self.m().vas = unique_ptr::new_move(vas.p());
        // DCHECK_NOT_NULL(vas);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_pages(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        let result = self.vas.allocate_pages(hint, size, alignment, permissions);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_pages(&self, address: usize, size: usize) { self.vas.free_pages(address, size); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_shared_pages(
        &self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        let result = self.vas.allocate_shared_pages(hint, size, permissions, handle, offset);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) { self.vas.free_shared_pages(address, size); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
        let mut subspace = self.vas.allocate_subspace(hint, size, alignment, max_page_permissions, key, handle);
        let _subspace = rt::guard(subspace.p());
        core::mem::forget(_subspace);
        subspace
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/base/sanitizer/lsan_virtual_address_space.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
