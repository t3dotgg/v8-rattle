// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space.cc, src/base/virtual-address-space.h
// What libv8.so has in another form than src/base/virtual_address_space.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut VirtualAddressSpaceBase),
    pub delete: unsafe extern "C" fn(*mut VirtualAddressSpaceBase),
    pub set_random_seed: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, isize),
    pub random_page_address: unsafe extern "C" fn(*mut VirtualAddressSpaceBase) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut VirtualAddressSpaceBase) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut VirtualAddressSpaceBase) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut VirtualAddressSpaceBase, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSpaceBase, *mut VirtualAddressSubspace),
}

unsafe extern "C" fn virtual_address_space_base_vtable_destroy(p0: *mut VirtualAddressSpaceBase) {
    VirtualAddressSpaceBase::destroy(p0)
}

unsafe extern "C" fn virtual_address_space_base_vtable_delete(p0: *mut VirtualAddressSpaceBase) {
    VirtualAddressSpaceBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn virtual_address_space_base_vtable_set_random_seed(p0: *mut VirtualAddressSpaceBase, p1: isize) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_random_page_address(p0: *mut VirtualAddressSpaceBase) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_allocate_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_free_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_set_page_permissions(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_allocate_guard_region(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_free_guard_region(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_free_shared_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_active_memory_protection_key(
    p0: *mut VirtualAddressSpaceBase,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_can_allocate_subspaces(
    p0: *mut VirtualAddressSpaceBase,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_allocate_subspace(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_recommit_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_discard_system_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) -> bool {
    v8_platform::VirtualAddressSpace::discard_system_pages(p0 as *mut v8_platform::VirtualAddressSpace, p1, p2)
}

unsafe extern "C" fn virtual_address_space_base_vtable_decommit_pages(
    p0: *mut VirtualAddressSpaceBase,
    p1: usize,
    p2: usize,
) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn virtual_address_space_base_vtable_set_name(
    p0: *mut VirtualAddressSpaceBase,
    p1: *const string,
) -> bool {
    v8_platform::VirtualAddressSpace::set_name(p0 as *mut v8_platform::VirtualAddressSpace, p1)
}

pub static VIRTUAL_ADDRESS_SPACE_BASE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpaceBaseVtable {
            destroy: virtual_address_space_base_vtable_destroy,
            delete: virtual_address_space_base_vtable_delete,
            set_random_seed: virtual_address_space_base_vtable_set_random_seed,
            random_page_address: virtual_address_space_base_vtable_random_page_address,
            allocate_pages: virtual_address_space_base_vtable_allocate_pages,
            free_pages: virtual_address_space_base_vtable_free_pages,
            set_page_permissions: virtual_address_space_base_vtable_set_page_permissions,
            allocate_guard_region: virtual_address_space_base_vtable_allocate_guard_region,
            free_guard_region: virtual_address_space_base_vtable_free_guard_region,
            allocate_shared_pages: virtual_address_space_base_vtable_allocate_shared_pages,
            free_shared_pages: virtual_address_space_base_vtable_free_shared_pages,
            active_memory_protection_key: virtual_address_space_base_vtable_active_memory_protection_key,
            can_allocate_subspaces: virtual_address_space_base_vtable_can_allocate_subspaces,
            allocate_subspace: virtual_address_space_base_vtable_allocate_subspace,
            recommit_pages: virtual_address_space_base_vtable_recommit_pages,
            discard_system_pages: virtual_address_space_base_vtable_discard_system_pages,
            decommit_pages: virtual_address_space_base_vtable_decommit_pages,
            set_name: virtual_address_space_base_vtable_set_name,
            free_subspace: |p0, p1| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceVtable {
    pub destroy: unsafe extern "C" fn(*mut VirtualAddressSpace),
    pub delete: unsafe extern "C" fn(*mut VirtualAddressSpace),
    pub set_random_seed: unsafe extern "C" fn(*mut VirtualAddressSpace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut VirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut VirtualAddressSpace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut VirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut VirtualAddressSpace, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSpace, *mut VirtualAddressSubspace),
}

unsafe extern "C" fn virtual_address_space_vtable_destroy(p0: *mut VirtualAddressSpace) {
    VirtualAddressSpace::destroy(p0)
}

unsafe extern "C" fn virtual_address_space_vtable_delete(p0: *mut VirtualAddressSpace) {
    VirtualAddressSpace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn virtual_address_space_vtable_set_random_seed(p0: *mut VirtualAddressSpace, p1: isize) {
    VirtualAddressSpace::set_random_seed(p0, p1)
}

unsafe extern "C" fn virtual_address_space_vtable_random_page_address(p0: *mut VirtualAddressSpace) -> usize {
    VirtualAddressSpace::random_page_address(p0)
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    VirtualAddressSpace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn virtual_address_space_vtable_free_pages(p0: *mut VirtualAddressSpace, p1: usize, p2: usize) {
    VirtualAddressSpace::free_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_set_page_permissions(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    VirtualAddressSpace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_guard_region(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSpace::allocate_guard_region(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_free_guard_region(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    VirtualAddressSpace::free_guard_region(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    VirtualAddressSpace::allocate_shared_pages(p0, p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
}

unsafe extern "C" fn virtual_address_space_vtable_free_shared_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) {
    VirtualAddressSpace::free_shared_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_active_memory_protection_key(p0: *mut VirtualAddressSpace) -> usize {
    rt::same_bytes(VirtualAddressSpace::active_memory_protection_key(p0))
}

unsafe extern "C" fn virtual_address_space_vtable_can_allocate_subspaces(p0: *mut VirtualAddressSpace) -> bool {
    VirtualAddressSpace::can_allocate_subspaces(p0)
}

unsafe extern "C" fn virtual_address_space_vtable_allocate_subspace(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::same_bytes(VirtualAddressSpace::allocate_subspace(
        p0,
        p1,
        p2,
        p3,
        PagePermissions::from_raw(p4),
        rt::same_bytes(p5),
        rt::same_bytes(p6),
    ))
}

unsafe extern "C" fn virtual_address_space_vtable_recommit_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    VirtualAddressSpace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn virtual_address_space_vtable_discard_system_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSpace::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_decommit_pages(
    p0: *mut VirtualAddressSpace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSpace::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_space_vtable_set_name(p0: *mut VirtualAddressSpace, p1: *const string) -> bool {
    VirtualAddressSpace::set_name(p0, p1)
}

pub static VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpaceVtable {
            destroy: virtual_address_space_vtable_destroy,
            delete: virtual_address_space_vtable_delete,
            set_random_seed: virtual_address_space_vtable_set_random_seed,
            random_page_address: virtual_address_space_vtable_random_page_address,
            allocate_pages: virtual_address_space_vtable_allocate_pages,
            free_pages: virtual_address_space_vtable_free_pages,
            set_page_permissions: virtual_address_space_vtable_set_page_permissions,
            allocate_guard_region: virtual_address_space_vtable_allocate_guard_region,
            free_guard_region: virtual_address_space_vtable_free_guard_region,
            allocate_shared_pages: virtual_address_space_vtable_allocate_shared_pages,
            free_shared_pages: virtual_address_space_vtable_free_shared_pages,
            active_memory_protection_key: virtual_address_space_vtable_active_memory_protection_key,
            can_allocate_subspaces: virtual_address_space_vtable_can_allocate_subspaces,
            allocate_subspace: virtual_address_space_vtable_allocate_subspace,
            recommit_pages: virtual_address_space_vtable_recommit_pages,
            discard_system_pages: virtual_address_space_vtable_discard_system_pages,
            decommit_pages: virtual_address_space_vtable_decommit_pages,
            set_name: virtual_address_space_vtable_set_name,
            free_subspace: VirtualAddressSpace::free_subspace,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSubspaceVtable {
    pub destroy: unsafe extern "C" fn(*mut VirtualAddressSubspace),
    pub delete: unsafe extern "C" fn(*mut VirtualAddressSubspace),
    pub set_random_seed: unsafe extern "C" fn(*mut VirtualAddressSubspace, isize),
    pub random_page_address: unsafe extern "C" fn(*mut VirtualAddressSubspace) -> usize,
    pub allocate_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize),
    pub set_page_permissions: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub free_guard_region: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize),
    pub allocate_shared_pages:
        unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize),
    pub active_memory_protection_key: unsafe extern "C" fn(*mut VirtualAddressSubspace) -> usize,
    pub can_allocate_subspaces: unsafe extern "C" fn(*mut VirtualAddressSubspace) -> bool,
    pub allocate_subspace:
        unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize, usize, i32, usize, usize) -> usize,
    pub recommit_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe extern "C" fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe extern "C" fn(*mut VirtualAddressSubspace, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSubspace, *mut VirtualAddressSubspace),
}

unsafe extern "C" fn virtual_address_subspace_vtable_destroy(p0: *mut VirtualAddressSubspace) {
    VirtualAddressSubspace::destroy(p0)
}

unsafe extern "C" fn virtual_address_subspace_vtable_delete(p0: *mut VirtualAddressSubspace) {
    VirtualAddressSubspace::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn virtual_address_subspace_vtable_set_random_seed(p0: *mut VirtualAddressSubspace, p1: isize) {
    VirtualAddressSubspace::set_random_seed(p0, p1)
}

unsafe extern "C" fn virtual_address_subspace_vtable_random_page_address(p0: *mut VirtualAddressSubspace) -> usize {
    VirtualAddressSubspace::random_page_address(p0)
}

unsafe extern "C" fn virtual_address_subspace_vtable_allocate_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
) -> usize {
    VirtualAddressSubspace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
}

unsafe extern "C" fn virtual_address_subspace_vtable_free_pages(p0: *mut VirtualAddressSubspace, p1: usize, p2: usize) {
    VirtualAddressSubspace::free_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_set_page_permissions(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    VirtualAddressSubspace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn virtual_address_subspace_vtable_allocate_guard_region(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSubspace::allocate_guard_region(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_free_guard_region(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    VirtualAddressSubspace::free_guard_region(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_allocate_shared_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
    p4: u32,
    p5: usize,
) -> usize {
    VirtualAddressSubspace::allocate_shared_pages(p0, p1, p2, PagePermissions::from_raw(p3), rt::same_bytes(p4), p5)
}

unsafe extern "C" fn virtual_address_subspace_vtable_free_shared_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
) {
    VirtualAddressSubspace::free_shared_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_active_memory_protection_key(
    p0: *mut VirtualAddressSubspace,
) -> usize {
    rt::same_bytes(VirtualAddressSubspace::active_memory_protection_key(p0))
}

unsafe extern "C" fn virtual_address_subspace_vtable_can_allocate_subspaces(p0: *mut VirtualAddressSubspace) -> bool {
    VirtualAddressSubspace::can_allocate_subspaces(p0)
}

unsafe extern "C" fn virtual_address_subspace_vtable_allocate_subspace(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: usize,
    p4: i32,
    p5: usize,
    p6: usize,
) -> usize {
    rt::same_bytes(VirtualAddressSubspace::allocate_subspace(
        p0,
        p1,
        p2,
        p3,
        PagePermissions::from_raw(p4),
        rt::same_bytes(p5),
        rt::same_bytes(p6),
    ))
}

unsafe extern "C" fn virtual_address_subspace_vtable_recommit_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
    p3: i32,
) -> bool {
    VirtualAddressSubspace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
}

unsafe extern "C" fn virtual_address_subspace_vtable_discard_system_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSubspace::discard_system_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_decommit_pages(
    p0: *mut VirtualAddressSubspace,
    p1: usize,
    p2: usize,
) -> bool {
    VirtualAddressSubspace::decommit_pages(p0, p1, p2)
}

unsafe extern "C" fn virtual_address_subspace_vtable_set_name(
    p0: *mut VirtualAddressSubspace,
    p1: *const string,
) -> bool {
    VirtualAddressSubspace::set_name(p0, p1)
}

pub static VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSubspaceVtable {
            destroy: virtual_address_subspace_vtable_destroy,
            delete: virtual_address_subspace_vtable_delete,
            set_random_seed: virtual_address_subspace_vtable_set_random_seed,
            random_page_address: virtual_address_subspace_vtable_random_page_address,
            allocate_pages: virtual_address_subspace_vtable_allocate_pages,
            free_pages: virtual_address_subspace_vtable_free_pages,
            set_page_permissions: virtual_address_subspace_vtable_set_page_permissions,
            allocate_guard_region: virtual_address_subspace_vtable_allocate_guard_region,
            free_guard_region: virtual_address_subspace_vtable_free_guard_region,
            allocate_shared_pages: virtual_address_subspace_vtable_allocate_shared_pages,
            free_shared_pages: virtual_address_subspace_vtable_free_shared_pages,
            active_memory_protection_key: virtual_address_subspace_vtable_active_memory_protection_key,
            can_allocate_subspaces: virtual_address_subspace_vtable_can_allocate_subspaces,
            allocate_subspace: virtual_address_subspace_vtable_allocate_subspace,
            recommit_pages: virtual_address_subspace_vtable_recommit_pages,
            discard_system_pages: virtual_address_subspace_vtable_discard_system_pages,
            decommit_pages: virtual_address_subspace_vtable_decommit_pages,
            set_name: virtual_address_subspace_vtable_set_name,
            free_subspace: VirtualAddressSubspace::free_subspace,
        },
    },));
