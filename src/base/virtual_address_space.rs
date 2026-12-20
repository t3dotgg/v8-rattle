// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space.cc, src/base/virtual-address-space.h

use std::ptr;
use crate::include::v8_platform;
use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle};
use crate::lib::algorithm::all_of;
use crate::lib::ctype::isalnum;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, __optional_storage_base, eq_i32, optional};
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{OOMType, check, check_eq_3, fatal_oom, unreachable, v8_fatal};
use crate::src::base::macros::round_down_usize;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{AddressSpaceReservation, MemoryPermission, OS};
use crate::src::base::region_allocator::{RegionAllocator, RegionState};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{include::v8_platform::is_subset, src::base::bits::is_power_of_two_usize, src::base::macros::is_aligned};

pub const NULL_ADDRESS: usize = 0;

pub static NULL_ADDRESS_STATIC: rt::Const<usize> = rt::Const::new(NULL_ADDRESS);

/// Common parent class to implement deletion of subspaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceBase {
    pub base: v8_platform::VirtualAddressSpace,
}

impl VirtualAddressSpaceBase {
    #[inline]
    pub unsafe fn new(p1: usize, p2: usize, p3: usize, p4: usize, p5: PagePermissions) -> Self {
        let mut this = Self { base: v8_platform::VirtualAddressSpace::new(p1, p2, p3, p4, p5) };
        this.base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_BASE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        v8_platform::VirtualAddressSpace::destroy(this as *mut v8_platform::VirtualAddressSpace);
    }

    /// Called by a subspace during destruction. Responsible for freeing the
    /// address space reservation and any other data associated with the subspace
    /// in the parent space.
    #[inline(always)]
    pub unsafe fn free_subspace(this: *mut Self, subspace: *mut VirtualAddressSubspace) {
        ((**(this as *const *const VirtualAddressSpaceBaseVtable)).free_subspace)(this, subspace)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceBaseVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceBase),
    pub delete: unsafe fn(*mut VirtualAddressSpaceBase),
    pub set_random_seed: unsafe fn(*mut VirtualAddressSpaceBase, isize),
    pub random_page_address: unsafe fn(*mut VirtualAddressSpaceBase) -> usize,
    pub allocate_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub set_page_permissions: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSpaceBase) -> optional<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut VirtualAddressSpaceBase) -> bool,
    pub allocate_subspace:
        unsafe fn(
            *mut VirtualAddressSpaceBase,
            usize,
            usize,
            usize,
            i32,
            usize,
            usize,
        )
            -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut VirtualAddressSpaceBase, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSpaceBase, *mut VirtualAddressSubspace),
}

#[cfg(not(feature = "libv8.so"))]
pub static VIRTUAL_ADDRESS_SPACE_BASE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualAddressSpaceBaseVtable {
            destroy: VirtualAddressSpaceBase::destroy,
            delete: |p0| unsafe {
                VirtualAddressSpaceBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_random_seed: |p0, p1| rt::pure_virtual(),
            random_page_address: |p0| rt::pure_virtual(),
            allocate_pages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            free_pages: |p0, p1, p2| rt::pure_virtual(),
            set_page_permissions: |p0, p1, p2, p3| rt::pure_virtual(),
            allocate_guard_region: |p0, p1, p2| rt::pure_virtual(),
            free_guard_region: |p0, p1, p2| rt::pure_virtual(),
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            free_shared_pages: |p0, p1, p2| rt::pure_virtual(),
            active_memory_protection_key: |p0| rt::pure_virtual(),
            can_allocate_subspaces: |p0| rt::pure_virtual(),
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            recommit_pages: |p0, p1, p2, p3| rt::pure_virtual(),
            discard_system_pages: |p0, p1, p2| unsafe {
                v8_platform::VirtualAddressSpace::discard_system_pages(
                    p0 as *mut v8_platform::VirtualAddressSpace,
                    p1,
                    p2,
                )
            },
            decommit_pages: |p0, p1, p2| rt::pure_virtual(),
            set_name: |p0, p1| unsafe {
                v8_platform::VirtualAddressSpace::set_name(p0 as *mut v8_platform::VirtualAddressSpace, p1)
            },
            free_subspace: |p0, p1| rt::pure_virtual(),
        },
    },));

/// The virtual address space of the current process. Conceptionally, there
/// should only be one such "root" instance. However, in practice there is no
/// issue with having multiple instances as the actual resources are managed by
/// the OS kernel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpace {
    pub base: VirtualAddressSpaceBase,
}

impl VirtualAddressSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualAddressSpaceBase::destroy(this as *mut VirtualAddressSpaceBase); }

    /// It's not possible to assign a name to the root virtual address space.
    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: *const string) -> bool { false }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpace),
    pub delete: unsafe fn(*mut VirtualAddressSpace),
    pub set_random_seed: unsafe fn(*mut VirtualAddressSpace, isize),
    pub random_page_address: unsafe fn(*mut VirtualAddressSpace) -> usize,
    pub allocate_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSpace) -> optional<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut VirtualAddressSpace) -> bool,
    pub allocate_subspace:
        unsafe fn(
            *mut VirtualAddressSpace,
            usize,
            usize,
            usize,
            i32,
            usize,
            usize,
        )
            -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut VirtualAddressSpace, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSpace, *mut VirtualAddressSubspace),
}

#[cfg(not(feature = "libv8.so"))]
pub static VIRTUAL_ADDRESS_SPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualAddressSpaceVtable {
            destroy: VirtualAddressSpace::destroy,
            delete: |p0| unsafe {
                VirtualAddressSpace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_random_seed: VirtualAddressSpace::set_random_seed,
            random_page_address: VirtualAddressSpace::random_page_address,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                VirtualAddressSpace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
            },
            free_pages: VirtualAddressSpace::free_pages,
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                VirtualAddressSpace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
            },
            allocate_guard_region: VirtualAddressSpace::allocate_guard_region,
            free_guard_region: VirtualAddressSpace::free_guard_region,
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                VirtualAddressSpace::allocate_shared_pages(
                    p0,
                    p1,
                    p2,
                    PagePermissions::from_raw(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            free_shared_pages: VirtualAddressSpace::free_shared_pages,
            active_memory_protection_key: VirtualAddressSpace::active_memory_protection_key,
            can_allocate_subspaces: VirtualAddressSpace::can_allocate_subspaces,
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                VirtualAddressSpace::allocate_subspace(
                    p0,
                    p1,
                    p2,
                    p3,
                    PagePermissions::from_raw(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                VirtualAddressSpace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
            },
            discard_system_pages: VirtualAddressSpace::discard_system_pages,
            decommit_pages: VirtualAddressSpace::decommit_pages,
            set_name: VirtualAddressSpace::set_name,
            free_subspace: VirtualAddressSpace::free_subspace,
        },
    },));

/// A subspace of a parent virtual address space. This represents a reserved
/// contiguous region of virtual address space in the current process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSubspace {
    pub base: VirtualAddressSpaceBase,
    /// The address space reservation backing this subspace.
    pub reservation: AddressSpaceReservation,
    /// Mutex guarding the non-threadsafe RegionAllocator and
    /// RandomNumberGenerator.
    pub mutex: Mutex,
    /// RegionAllocator to manage the virtual address reservation and divide it
    /// into further regions as necessary.
    pub region_allocator: RegionAllocator,
    /// Random number generator for generating random addresses.
    pub rng: RandomNumberGenerator,
    /// Pointer to the parent space. Must be kept alive by the owner of this
    /// instance during its lifetime.
    pub parent_space: *mut VirtualAddressSpaceBase,
    /// Memory protection key for this virtual address subspace.
    /// If set, all memory pages allocated in this subspace will use this key.
    ///
    /// The way this is implemented is that we initially set the key for the
    /// entire backing memory and then ensure that we re-set it whenever we
    /// replace pages in for example free_pages() and decommit_pages(). This way,
    /// all memory pages in this space always have this key set.
    pub pkey: optional<i32>,
    /// The name assigned to this virtual address space. Only used if set_name is
    /// called and completes successfully, meaning that the OS supports names for
    /// anonymous memory regions.
    pub name: string,
}

impl VirtualAddressSubspace {
    #[inline]
    pub unsafe fn can_allocate_subspaces(this: *mut Self) -> bool { true }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSubspaceVtable {
    pub destroy: unsafe fn(*mut VirtualAddressSubspace),
    pub delete: unsafe fn(*mut VirtualAddressSubspace),
    pub set_random_seed: unsafe fn(*mut VirtualAddressSubspace, isize),
    pub random_page_address: unsafe fn(*mut VirtualAddressSubspace) -> usize,
    pub allocate_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, usize, i32) -> usize,
    pub free_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub set_page_permissions: unsafe fn(*mut VirtualAddressSubspace, usize, usize, i32) -> bool,
    pub allocate_guard_region: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub free_guard_region: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub allocate_shared_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, i32, u32, usize) -> usize,
    pub free_shared_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSubspace) -> optional<i32>,
    pub can_allocate_subspaces: unsafe fn(*mut VirtualAddressSubspace) -> bool,
    pub allocate_subspace:
        unsafe fn(
            *mut VirtualAddressSubspace,
            usize,
            usize,
            usize,
            i32,
            usize,
            usize,
        )
            -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>>,
    pub recommit_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, i32) -> bool,
    pub discard_system_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub decommit_pages: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub set_name: unsafe fn(*mut VirtualAddressSubspace, *const string) -> bool,
    pub free_subspace: unsafe fn(*mut VirtualAddressSubspace, *mut VirtualAddressSubspace),
}

#[cfg(not(feature = "libv8.so"))]
pub static VIRTUAL_ADDRESS_SUBSPACE_VTABLE: rt::Const<(rt::VTable<VirtualAddressSubspaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualAddressSubspaceVtable {
            destroy: VirtualAddressSubspace::destroy,
            delete: |p0| unsafe {
                VirtualAddressSubspace::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_random_seed: VirtualAddressSubspace::set_random_seed,
            random_page_address: VirtualAddressSubspace::random_page_address,
            allocate_pages: |p0, p1, p2, p3, p4| unsafe {
                VirtualAddressSubspace::allocate_pages(p0, p1, p2, p3, PagePermissions::from_raw(p4))
            },
            free_pages: VirtualAddressSubspace::free_pages,
            set_page_permissions: |p0, p1, p2, p3| unsafe {
                VirtualAddressSubspace::set_page_permissions(p0, p1, p2, PagePermissions::from_raw(p3))
            },
            allocate_guard_region: VirtualAddressSubspace::allocate_guard_region,
            free_guard_region: VirtualAddressSubspace::free_guard_region,
            allocate_shared_pages: |p0, p1, p2, p3, p4, p5| unsafe {
                VirtualAddressSubspace::allocate_shared_pages(
                    p0,
                    p1,
                    p2,
                    PagePermissions::from_raw(p3),
                    rt::same_bytes(p4),
                    p5,
                )
            },
            free_shared_pages: VirtualAddressSubspace::free_shared_pages,
            active_memory_protection_key: VirtualAddressSubspace::active_memory_protection_key,
            can_allocate_subspaces: VirtualAddressSubspace::can_allocate_subspaces,
            allocate_subspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                VirtualAddressSubspace::allocate_subspace(
                    p0,
                    p1,
                    p2,
                    p3,
                    PagePermissions::from_raw(p4),
                    rt::same_bytes(p5),
                    rt::same_bytes(p6),
                )
            },
            recommit_pages: |p0, p1, p2, p3| unsafe {
                VirtualAddressSubspace::recommit_pages(p0, p1, p2, PagePermissions::from_raw(p3))
            },
            discard_system_pages: VirtualAddressSubspace::discard_system_pages,
            decommit_pages: VirtualAddressSubspace::decommit_pages,
            set_name: VirtualAddressSubspace::set_name,
            free_subspace: VirtualAddressSubspace::free_subspace,
        },
    },));

pub unsafe fn to_memory_permission(permissions: PagePermissions) -> MemoryPermission {
    match permissions {
        PagePermissions::NoAccess => MemoryPermission::NoAccess,
        PagePermissions::Read => MemoryPermission::Read,
        PagePermissions::ReadWrite => MemoryPermission::ReadWrite,
        PagePermissions::ReadWriteExecute => MemoryPermission::ReadWriteExecute,
        PagePermissions::ReadExecute => MemoryPermission::ReadExecute,
        _ => {
            // Other combinations are currently not supported.
            unreachable!()
        }
    }
}

pub unsafe fn is_valid_mapping_name(name: *const string) -> bool {
    all_of::<_, i8, i8>(string::begin(name), string::end(name), |c: i8| isalnum(c as u8 as i32) != 0 || c as u8 == b'-')
}

impl VirtualAddressSpace {
    pub unsafe fn construct(this: *mut Self) {
        let made = VirtualAddressSpaceBase::new(
            OS::commit_page_size(),
            OS::allocate_page_size(),
            NULL_ADDRESS,
            usize::MAX,
            PagePermissions::ReadWriteExecute,
        );
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(VirtualAddressSpaceBase, base.max_page_permissions) + size_of::<PagePermissions>(),
        );
        (*this).base.base.vptr = rt::table!(VIRTUAL_ADDRESS_SPACE_VTABLE);
        rt::dcheck!(is_power_of_two_usize(v8_platform::VirtualAddressSpace::page_size(&raw const (*this).base.base)));
        rt::dcheck!(is_power_of_two_usize(v8_platform::VirtualAddressSpace::allocation_granularity(
            &raw const (*this).base.base
        )));
        rt::dcheck!(
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
                >= v8_platform::VirtualAddressSpace::page_size(&raw const (*this).base.base)
        );
        rt::dcheck!(is_aligned(
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base),
            v8_platform::VirtualAddressSpace::page_size(&raw const (*this).base.base)
        ));
    }
}

rt::forward!(VirtualAddressSpace as Construct: construct(this: *mut Self) = Self::construct);

impl VirtualAddressSpace {
    pub unsafe fn set_random_seed(this: *mut Self, seed: isize) { OS::set_random_mmap_seed(seed); }

    pub unsafe fn random_page_address(this: *mut Self) -> usize { OS::get_random_mmap_addr() as usize }

    // DCHECK(is_aligned(alignment, allocation_granularity()));
    // DCHECK(is_aligned(hint, alignment));
    // DCHECK(is_aligned(size, allocation_granularity()));
    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        OS::allocate(
            hint as *mut rt::c_void,
            size,
            alignment,
            to_memory_permission(permissions),
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        ) as usize
    }

    pub unsafe fn free_pages(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        OS::free(address as *mut rt::c_void, size);
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn set_page_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        OS::set_permissions(address as *mut rt::c_void, size, to_memory_permission(permissions))
    }

    pub unsafe fn allocate_guard_region(this: *mut Self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        let hint = address as *mut rt::c_void;
        let result = OS::allocate(
            hint,
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base),
            MemoryPermission::NoAccess,
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        );
        if !result.is_null() && result != hint {
            OS::free(result, size);
        }
        result == hint
    }

    pub unsafe fn free_guard_region(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        OS::free(address as *mut rt::c_void, size);
    }

    pub unsafe fn can_allocate_subspaces(this: *mut Self) -> bool { OS::can_reserve_address_space() }

    // DCHECK(is_aligned(hint, allocation_granularity()));
    // DCHECK(is_aligned(size, allocation_granularity()));
    // DCHECK(is_aligned(offset, allocation_granularity()));
    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        OS::allocate_shared_void(hint as *mut rt::c_void, size, to_memory_permission(permissions), handle, offset)
            as usize
    }

    pub unsafe fn free_shared_pages(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        OS::free_shared(address as *mut rt::c_void, size);
    }

    pub unsafe fn allocate_subspace(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>> {
        rt::dcheck!(is_aligned(
            alignment,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base)
        ));
        let mut reservation = OS::create_address_space_reservation(
            hint as *mut rt::c_void,
            size,
            alignment,
            to_memory_permission(max_page_permissions),
            handle,
        );
        if !__optional_storage_base::has_value_2(&raw const reservation.base.base.base.base.base) {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<VirtualAddressSubspace>()) as *mut VirtualAddressSubspace;
        VirtualAddressSubspace::construct(
            p,
            *optional::deref_mut_2(&raw mut reservation),
            this as *mut VirtualAddressSpaceBase,
            max_page_permissions,
            key,
        );
        unique_ptr::with_ptr(p as *mut v8_platform::VirtualAddressSpace)
    }

    pub unsafe fn active_memory_protection_key(this: *mut Self) -> optional<i32> {
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn recommit_pages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        OS::recommit_pages(address as *mut rt::c_void, size, to_memory_permission(permissions))
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        OS::discard_system_pages(address as *mut rt::c_void, size)
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn decommit_pages(this: *mut Self, address: usize, size: usize) -> bool {
        OS::decommit_pages(address as *mut rt::c_void, size)
    }

    pub unsafe fn free_subspace(this: *mut Self, subspace: *mut VirtualAddressSubspace) {
        OS::free_address_space_reservation((*subspace).reservation);
    }
}

impl VirtualAddressSubspace {
    pub unsafe fn construct(
        this: *mut Self,
        reservation: AddressSpaceReservation,
        parent_space: *mut VirtualAddressSpaceBase,
        max_page_permissions: PagePermissions,
        key: optional<i32>,
    ) {
        *(this as *mut VirtualAddressSpaceBase) = VirtualAddressSpaceBase::new(
            v8_platform::VirtualAddressSpace::page_size(parent_space as *const v8_platform::VirtualAddressSpace),
            v8_platform::VirtualAddressSpace::allocation_granularity(
                parent_space as *const v8_platform::VirtualAddressSpace,
            ),
            reservation.base() as usize,
            reservation.size(),
            max_page_permissions,
        );
        (*this).base.base.vptr = rt::table!(VIRTUAL_ADDRESS_SUBSPACE_VTABLE);
        (*this).reservation = reservation;
        Mutex::construct(&raw mut (*this).mutex);
        RegionAllocator::construct(
            &raw mut (*this).region_allocator,
            reservation.base() as usize,
            reservation.size(),
            v8_platform::VirtualAddressSpace::allocation_granularity(
                parent_space as *const v8_platform::VirtualAddressSpace,
            ),
        );
        RandomNumberGenerator::construct(&raw mut (*this).rng);
        (*this).parent_space = parent_space;
        (*this).pkey = key;
        (*this).name = string::new();
        if (*this).pkey.to_bool() {
            // Here we assume that the initial page permissions are NoAccess, which is
            // currently always the case.
            check!(
                MemoryProtectionKey::has_memory_protection_key_apis(),
                c"base::MemoryProtectionKey::HasMemoryProtectionKeyAPIs()"
            );
            MemoryProtectionKey::set_permissions_and_key(
                AddressRegion::with_address(
                    v8_platform::VirtualAddressSpace::base(this as *const v8_platform::VirtualAddressSpace),
                    v8_platform::VirtualAddressSpace::size(this as *const v8_platform::VirtualAddressSpace),
                ),
                PagePermissions::NoAccess,
                *optional::deref_mut(&raw mut (*this).pkey),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(VIRTUAL_ADDRESS_SUBSPACE_VTABLE);
        // TODO(chromium:1218005) here or in the RegionAllocator destructor we should
        // assert that all allocations have been freed. Otherwise we may end up
        // leaking memory on Windows because VirtualFree(subspace_base, 0) will then
        // only free the first allocation in the subspace, not the entire subspace.
        VirtualAddressSpaceBase::free_subspace((*this).parent_space, this);
        string::destroy(&raw mut (*this).name);
        RegionAllocator::destroy(&raw mut (*this).region_allocator);
        Mutex::destroy(&raw mut (*this).mutex);
        VirtualAddressSpaceBase::destroy(this as *mut VirtualAddressSpaceBase);
    }

    pub unsafe fn set_random_seed(this: *mut Self, seed: isize) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        RandomNumberGenerator::set_seed(&raw mut (*this).rng, seed);
    }

    pub unsafe fn random_page_address(this: *mut Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Note: the random numbers generated here aren't uniformly distributed if the
        // size isn't a power of two.
        let addr = v8_platform::VirtualAddressSpace::base(this as *const v8_platform::VirtualAddressSpace)
            .wrapping_add(rt::rem(
                RandomNumberGenerator::next_int64(&raw mut (*this).rng) as usize,
                v8_platform::VirtualAddressSpace::size(this as *const v8_platform::VirtualAddressSpace),
            ));
        round_down_usize(
            addr,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
                as isize,
        )
    }

    pub unsafe fn allocate_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        rt::dcheck!(is_aligned(
            alignment,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_subset(
            permissions,
            v8_platform::VirtualAddressSpace::max_page_permissions(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address = RegionAllocator::allocate_region_usize(&raw mut (*this).region_allocator, hint, size, alignment);
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return NULL_ADDRESS;
        }
        if !AddressSpaceReservation::allocate(
            &raw mut (*this).reservation,
            address as *mut rt::c_void,
            size,
            to_memory_permission(permissions),
        ) {
            // This most likely means that we ran out of memory.
            check_eq_3!(
                size,
                RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return NULL_ADDRESS;
        }
        address
    }

    pub unsafe fn free_pages(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        if !AddressSpaceReservation::free(&raw mut (*this).reservation, address as *mut rt::c_void, size) {
            // This can happen due to an out-of-memory condition, such as running out
            // of available VMAs for the process.
            fatal_oom(OOMType::Process, c"VirtualAddressSubspace::FreePages".as_ptr());
        }
        check_eq_3!(
            size,
            RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        if !string::empty(&raw const (*this).name) {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(address as *mut rt::c_void, size, string::c_str_i8(&raw const (*this).name)),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if (*this).pkey.to_bool() {
            // Freeing pages in a subspace effectively means replacing them with fresh
            // pages. As such, we need to re-set the protection key on the new pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(address, size), PagePermissions::NoAccess, *optional::deref_mut(&raw mut (*this).pkey)), c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    // DCHECK(is_subset(permissions, max_page_permissions()));
    pub unsafe fn set_page_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        AddressSpaceReservation::set_permissions(
            &raw mut (*this).reservation,
            address as *mut rt::c_void,
            size,
            to_memory_permission(permissions),
        )
    }

    pub unsafe fn allocate_guard_region(this: *mut Self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // It is guaranteed that reserved address space is inaccessible, so we just
        // need to mark the region as in-use in the region allocator.
        RegionAllocator::allocate_region_at(&raw mut (*this).region_allocator, address, size, RegionState::Allocated)
    }

    pub unsafe fn free_guard_region(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        check_eq_3!(
            size,
            RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
            c"size == region_allocator_.FreeRegion(address)"
        );
    }

    pub unsafe fn allocate_shared_pages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        rt::dcheck!(is_aligned(
            hint,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            offset,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address = RegionAllocator::allocate_region_usize(
            &raw mut (*this).region_allocator,
            hint,
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace),
        );
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return NULL_ADDRESS;
        }
        if !AddressSpaceReservation::allocate_shared(
            &raw mut (*this).reservation,
            address as *mut rt::c_void,
            size,
            to_memory_permission(permissions),
            handle,
            offset,
        ) {
            check_eq_3!(
                size,
                RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return NULL_ADDRESS;
        }
        address
    }

    pub unsafe fn free_shared_pages(this: *mut Self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        check!(
            AddressSpaceReservation::free_shared(&raw mut (*this).reservation, address as *mut rt::c_void, size),
            c"reservation_.FreeShared(reinterpret_cast<void*>(address), size)"
        );
        check_eq_3!(
            size,
            RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        if !string::empty(&raw const (*this).name) {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(address as *mut rt::c_void, size, string::c_str_i8(&raw const (*this).name)),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
    }

    pub unsafe fn allocate_subspace(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>> {
        // File backed mapping isn't supported for subspaces.
        // DCHECK(!handle.has_value());
        // We don't allow subspaces with different keys as that could be unexpected.
        // If we ever want to support this, we should probably require specifying
        // some flag like kSubspacesMayUseDifferentMemoryProtectionKey when creating
        // the initial subspace and checking that flag here.
        rt::check!(
            !(*this).pkey.to_bool() || eq_i32(&raw const (*this).pkey, &raw const key),
            v8_fatal,
            c"pkey_ implies pkey_ == key"
        );
        rt::dcheck!(is_aligned(
            alignment,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::allocation_granularity(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_subset(
            max_page_permissions,
            v8_platform::VirtualAddressSpace::max_page_permissions(this as *const v8_platform::VirtualAddressSpace)
        ));
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let address = RegionAllocator::allocate_region_usize(&raw mut (*this).region_allocator, hint, size, alignment);
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return unique_ptr::new();
        }
        let mut reservation = AddressSpaceReservation::create_sub_reservation(
            &raw mut (*this).reservation,
            address as *mut rt::c_void,
            size,
            to_memory_permission(max_page_permissions),
        );
        if !__optional_storage_base::has_value_2(&raw const reservation.base.base.base.base.base) {
            check_eq_3!(
                size,
                RegionAllocator::free_region(&raw mut (*this).region_allocator, address, ptr::null_mut()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return unique_ptr::from_mutrtcvoid(ptr::null_mut());
        }
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(
            p,
            *optional::deref_mut_2(&raw mut reservation),
            this as *mut VirtualAddressSpaceBase,
            max_page_permissions,
            key,
        );
        unique_ptr::with_ptr(p as *mut v8_platform::VirtualAddressSpace)
    }

    pub unsafe fn active_memory_protection_key(this: *mut Self) -> optional<i32> { (*this).pkey }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    // DCHECK(is_subset(permissions, max_page_permissions()));
    pub unsafe fn recommit_pages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        AddressSpaceReservation::recommit_pages(
            &raw mut (*this).reservation,
            address as *mut rt::c_void,
            size,
            to_memory_permission(permissions),
        )
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        AddressSpaceReservation::discard_system_pages(&raw mut (*this).reservation, address as *mut rt::c_void, size)
    }

    pub unsafe fn decommit_pages(this: *mut Self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(
            address,
            v8_platform::VirtualAddressSpace::page_size(this as *const v8_platform::VirtualAddressSpace)
        ));
        rt::dcheck!(is_aligned(
            size,
            v8_platform::VirtualAddressSpace::page_size(this as *const v8_platform::VirtualAddressSpace)
        ));
        let success =
            AddressSpaceReservation::decommit_pages(&raw mut (*this).reservation, address as *mut rt::c_void, size);
        if success && !string::empty(&raw const (*this).name) {
            // Decommitting pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(address as *mut rt::c_void, size, string::c_str_i8(&raw const (*this).name)),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if success && (*this).pkey.to_bool() {
            // Decommitting pages in a subspace effectively means replacing them with
            // fresh pages. As such, we need to re-set the protection key on the new
            // pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(address, size), PagePermissions::NoAccess, *optional::deref_mut(&raw mut (*this).pkey)), c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
        success
    }

    pub unsafe fn free_subspace(this: *mut Self, subspace: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let reservation = (*subspace).reservation;
        let base = reservation.base() as usize;
        check_eq_3!(
            reservation.size(),
            RegionAllocator::free_region(&raw mut (*this).region_allocator, base, ptr::null_mut()),
            c"reservation.size() == region_allocator_.FreeRegion(base)"
        );
        check!(
            AddressSpaceReservation::free_sub_reservation(reservation),
            c"reservation_.FreeSubReservation(reservation)"
        );
    }

    pub unsafe fn set_name(this: *mut Self, name: *const string) -> bool {
        check!(is_valid_mapping_name(name), c"IsValidMappingName(name)");
        if AddressSpaceReservation::set_name(&raw mut (*this).reservation, string::c_str_i8(name)) {
            string::assign_str_str_2(&raw mut (*this).name, name);
            return true;
        }
        false
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/virtual_address_space.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
