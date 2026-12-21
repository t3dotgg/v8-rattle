// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/sanitizer/lsan-virtual-address-space.cc, src/base/sanitizer/lsan-virtual-address-space.h
// What libv8.so has in another form than src/base/sanitizer/lsan_virtual_address_space.rs, or alone.

use super::*;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

impl LsanVirtualAddressSpace {
    #[inline]
    pub unsafe fn set_random_seed(&self, seed: isize) {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_random_seed)(object.raw(), seed);
    }

    #[inline]
    pub unsafe fn random_page_address(&self) -> usize {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).random_page_address)(object.raw())
    }

    #[inline]
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            object.raw(),
            address,
            size,
            permissions as i32,
        )
    }

    #[inline]
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).recommit_pages)(
            object.raw(),
            address,
            size,
            permissions as i32,
        )
    }

    #[inline]
    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_guard_region)(object.raw(), address, size)
    }

    #[inline]
    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_guard_region)(object.raw(), address, size);
    }

    #[inline]
    pub unsafe fn can_allocate_subspaces(&self) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).can_allocate_subspaces)(object.raw())
    }

    #[inline]
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).discard_system_pages)(object.raw(), address, size)
    }

    #[inline]
    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).decommit_pages)(object.raw(), address, size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LsanVirtualAddressSpaceVtable {
    pub destroy: unsafe extern "C" fn(*mut LsanVirtualAddressSpace),
    pub delete: unsafe extern "C" fn(*mut LsanVirtualAddressSpace),
    pub set_random_seed: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut LsanVirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, usize, i32, usize, usize) -> u64,
    pub recommit_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut LsanVirtualAddressSpace, *const string) -> bool,
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_destroy(p0: *mut LsanVirtualAddressSpace) { (*p0).destroy() }

unsafe extern "C" fn lsan_virtual_address_space_vtable_delete(p0: *mut LsanVirtualAddressSpace) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_random_seed(p0: *mut LsanVirtualAddressSpace, p1: isize) {
    (*p0).set_random_seed(p1)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_random_page_address(p0: *mut LsanVirtualAddressSpace) -> usize {
    (*p0).random_page_address()
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    (*p0).allocate_pages(p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_pages(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_page_permissions(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    (*p0).set_page_permissions(p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_guard_region(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).allocate_guard_region(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_guard_region(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_guard_region(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_shared_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    (*p0).allocate_shared_pages(p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_free_shared_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    (*p0).free_shared_pages(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_active_memory_protection_key(
    p0: *mut LsanVirtualAddressSpace,
) -> usize {
    rt::same_bytes((*p0).active_memory_protection_key())
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_can_allocate_subspaces(
    p0: *mut LsanVirtualAddressSpace,
) -> bool {
    (*p0).can_allocate_subspaces()
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_allocate_subspace(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> u64 {
    rt::same_bytes((*p0).allocate_subspace(
        p1,
        p2,
        p3,
        PagePermissions::from_raw(p4),
        rt::same_bytes(p5),
        rt::same_bytes(p6),
    ))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_recommit_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    (*p0).recommit_pages(p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_discard_system_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).discard_system_pages(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_decommit_pages(
    p0: *mut LsanVirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    (*p0).decommit_pages(p1, p2)
}

unsafe extern "C" fn lsan_virtual_address_space_vtable_set_name(
    p0: *mut LsanVirtualAddressSpace,
    p1: *const string,
) -> bool {
    Ptr::new(p0 as *mut VirtualAddressSpace).set_name(Ptr::new(p1))
}

pub static LSAN_VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<LsanVirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LsanVirtualAddressSpaceVtable {
            destroy: lsan_virtual_address_space_vtable_destroy,
            delete: lsan_virtual_address_space_vtable_delete,
            set_random_seed: lsan_virtual_address_space_vtable_set_random_seed,
            random_page_address: lsan_virtual_address_space_vtable_random_page_address,
            allocate_pages: lsan_virtual_address_space_vtable_allocate_pages,
            free_pages: lsan_virtual_address_space_vtable_free_pages,
            set_page_permissions: lsan_virtual_address_space_vtable_set_page_permissions,
            allocate_guard_region: lsan_virtual_address_space_vtable_allocate_guard_region,
            free_guard_region: lsan_virtual_address_space_vtable_free_guard_region,
            allocate_shared_pages: lsan_virtual_address_space_vtable_allocate_shared_pages,
            free_shared_pages: lsan_virtual_address_space_vtable_free_shared_pages,
            active_memory_protection_key: lsan_virtual_address_space_vtable_active_memory_protection_key,
            can_allocate_subspaces: lsan_virtual_address_space_vtable_can_allocate_subspaces,
            allocate_subspace: lsan_virtual_address_space_vtable_allocate_subspace,
            recommit_pages: lsan_virtual_address_space_vtable_recommit_pages,
            discard_system_pages: lsan_virtual_address_space_vtable_discard_system_pages,
            decommit_pages: lsan_virtual_address_space_vtable_decommit_pages,
            set_name: lsan_virtual_address_space_vtable_set_name,
        },
    },));

impl LsanVirtualAddressSpace {
    pub unsafe fn allocate_pages(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        let object = self.vas.arrow();
        let result: usize = ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            object.raw(),
            hint,
            size,
            alignment,
            permissions as i32,
        );
        result
    }

    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(object.raw(), address, size);
    }

    pub unsafe fn allocate_shared_pages(
        &self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        let object = self.vas.arrow();
        let result: usize = ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_shared_pages)(
            object.raw(),
            hint,
            size,
            permissions as i32,
            rt::same_bytes(handle),
            offset,
        );
        result
    }

    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        let object = self.vas.arrow();
        ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_shared_pages)(object.raw(), address, size);
    }

    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> {
        let object = self.vas.arrow();
        let mut subspace: unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>> =
            rt::same_bytes(((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_subspace)(
                object.raw(),
                hint,
                size,
                alignment,
                max_page_permissions as i32,
                rt::same_bytes(key),
                rt::same_bytes(handle),
            ));
        let _subspace = rt::guard(subspace.p());
        core::mem::forget(_subspace);
        subspace
    }
}
