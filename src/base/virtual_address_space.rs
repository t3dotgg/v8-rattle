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
use crate::lib::optional::{NULLOPT, PlatformSharedMemoryHandle, eq, optional_2};
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, check, check_eq, fatal_oom, unreachable, v8_fatal};
use crate::src::base::macros::round_down_usize;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{AddressSpaceReservation, MemoryPermission, OS};
use crate::src::base::region_allocator::{RegionAllocator, RegionState};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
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

rt::derives!(VirtualAddressSpaceBase, base: v8_platform::VirtualAddressSpace);

impl VirtualAddressSpaceBase {
    #[inline]
    pub unsafe fn new(p1: usize, p2: usize, p3: usize, p4: usize, p5: PagePermissions) -> Self {
        let mut this = Self { base: v8_platform::VirtualAddressSpace::new(p1, p2, p3, p4, p5) };
        this.vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_BASE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { v8_platform::VirtualAddressSpace::destroy(self); }

    /// Called by a subspace during destruction. Responsible for freeing the
    /// address space reservation and any other data associated with the subspace
    /// in the parent space.
    #[inline(always)]
    pub unsafe fn free_subspace(&self, subspace: Ptr<VirtualAddressSubspace>) {
        ((*self.p().cast::<Ptr<VirtualAddressSpaceBaseVtable>>()).free_subspace)(self.p().raw(), subspace.raw())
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
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSpaceBase) -> optional_2<i32>,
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
                Ptr::new(p0 as *mut v8_platform::VirtualAddressSpace).discard_system_pages(p1, p2)
            },
            decommit_pages: |p0, p1, p2| rt::pure_virtual(),
            set_name: |p0, p1| unsafe { Ptr::new(p0 as *mut v8_platform::VirtualAddressSpace).set_name(Ptr::new(p1)) },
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

rt::derives!(VirtualAddressSpace, base: VirtualAddressSpaceBase);

impl VirtualAddressSpace {
    #[inline]
    pub unsafe fn destroy(&self) { VirtualAddressSpaceBase::destroy(self); }

    /// It's not possible to assign a name to the root virtual address space.
    #[inline]
    pub unsafe fn set_name(&self, name: Ptr<string>) -> bool { false }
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
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSpace) -> optional_2<i32>,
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
            set_name: |p0, p1| unsafe { (*p0).set_name(Ptr::new(p1)) },
            free_subspace: |p0, p1| unsafe { (*p0).free_subspace(Ptr::new(p1)) },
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
    pub parent_space: Ptr<VirtualAddressSpaceBase>,
    /// Memory protection key for this virtual address subspace.
    /// If set, all memory pages allocated in this subspace will use this key.
    ///
    /// The way this is implemented is that we initially set the key for the
    /// entire backing memory and then ensure that we re-set it whenever we
    /// replace pages in for example free_pages() and decommit_pages(). This way,
    /// all memory pages in this space always have this key set.
    pub pkey: optional_2<i32>,
    /// The name assigned to this virtual address space. Only used if set_name is
    /// called and completes successfully, meaning that the OS supports names for
    /// anonymous memory regions.
    pub name: string,
}

rt::derives!(VirtualAddressSubspace, base: VirtualAddressSpaceBase);

impl VirtualAddressSubspace {
    #[inline]
    pub unsafe fn can_allocate_subspaces(&self) -> bool { true }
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
    pub active_memory_protection_key: unsafe fn(*mut VirtualAddressSubspace) -> optional_2<i32>,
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
            set_name: |p0, p1| unsafe { (*p0).set_name(Ptr::new(p1)) },
            free_subspace: |p0, p1| unsafe { (*p0).free_subspace(Ptr::new(p1)) },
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

pub unsafe fn is_valid_mapping_name(name: Ptr<string>) -> bool {
    all_of::<_, i8>(name.begin(), name.end(), |c: i8| isalnum(c as u8 as i32) != 0 || c as u8 == b'-')
}

impl VirtualAddressSpace {
    pub unsafe fn construct(&self) {
        let made = VirtualAddressSpaceBase::new(
            OS::commit_page_size(),
            OS::allocate_page_size(),
            NULL_ADDRESS,
            usize::MAX,
            PagePermissions::ReadWriteExecute,
        );
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(VirtualAddressSpaceBase, base.max_page_permissions) + size_of::<PagePermissions>(),
        );
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SPACE_VTABLE));
        rt::dcheck!(is_power_of_two_usize(v8_platform::VirtualAddressSpace::page_size(self)));
        rt::dcheck!(is_power_of_two_usize(v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(
            v8_platform::VirtualAddressSpace::allocation_granularity(self)
                >= v8_platform::VirtualAddressSpace::page_size(self)
        );
        rt::dcheck!(is_aligned(
            v8_platform::VirtualAddressSpace::allocation_granularity(self),
            v8_platform::VirtualAddressSpace::page_size(self)
        ));
    }

    pub unsafe fn set_random_seed(&self, seed: isize) { OS::set_random_mmap_seed(seed); }

    pub unsafe fn random_page_address(&self) -> usize { OS::get_random_mmap_addr().raw() as usize }

    // DCHECK(is_aligned(alignment, allocation_granularity()));
    // DCHECK(is_aligned(hint, alignment));
    // DCHECK(is_aligned(size, allocation_granularity()));
    pub unsafe fn allocate_pages(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        OS::allocate(
            Ptr::new(hint as *mut rt::c_void),
            size,
            alignment,
            to_memory_permission(permissions),
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        )
        .raw() as usize
    }

    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        OS::free(Ptr::new(address as *mut rt::c_void), size);
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        OS::set_permissions(Ptr::new(address as *mut rt::c_void), size, to_memory_permission(permissions))
    }

    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let hint = Ptr::new(address as *mut rt::c_void);
        let result = OS::allocate(
            hint,
            size,
            self.allocation_granularity(),
            MemoryPermission::NoAccess,
            PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT),
        );
        if !result.is_null() && result != hint {
            OS::free(result, size);
        }
        result == hint
    }

    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        OS::free(Ptr::new(address as *mut rt::c_void), size);
    }

    pub unsafe fn can_allocate_subspaces(&self) -> bool { OS::can_reserve_address_space() }

    // DCHECK(is_aligned(hint, allocation_granularity()));
    // DCHECK(is_aligned(size, allocation_granularity()));
    // DCHECK(is_aligned(offset, allocation_granularity()));
    pub unsafe fn allocate_shared_pages(
        &self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        OS::allocate_shared_void(
            Ptr::new(hint as *mut rt::c_void),
            size,
            to_memory_permission(permissions),
            handle,
            offset,
        )
        .raw() as usize
    }

    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        OS::free_shared(Ptr::new(address as *mut rt::c_void), size);
    }

    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>> {
        rt::dcheck!(is_aligned(alignment, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let reservation = OS::create_address_space_reservation(
            Ptr::new(hint as *mut rt::c_void),
            size,
            alignment,
            to_memory_permission(max_page_permissions),
            handle,
        );
        if !reservation.base.has_value_2() {
            return unique_ptr::new();
        }
        let p = rt::operator_new(size_of::<VirtualAddressSubspace>()).cast::<VirtualAddressSubspace>();
        p.construct(*reservation.deref_mut(), self.p().cast(), max_page_permissions, key);
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn active_memory_protection_key(&self) -> optional_2<i32> { optional_2::from_nullopt_t(NULLOPT) }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        OS::recommit_pages(Ptr::new(address as *mut rt::c_void), size, to_memory_permission(permissions))
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        OS::discard_system_pages(Ptr::new(address as *mut rt::c_void), size)
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        OS::decommit_pages(Ptr::new(address as *mut rt::c_void), size)
    }

    pub unsafe fn free_subspace(&self, subspace: Ptr<VirtualAddressSubspace>) {
        OS::free_address_space_reservation(subspace.reservation);
    }
}

impl VirtualAddressSubspace {
    pub unsafe fn construct(
        &self,
        reservation: AddressSpaceReservation,
        parent_space: Ptr<VirtualAddressSpaceBase>,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
    ) {
        *self.p().cast::<VirtualAddressSpaceBase>().m() = VirtualAddressSpaceBase::new(
            parent_space.page_size(),
            parent_space.allocation_granularity(),
            reservation.base().raw() as usize,
            reservation.size(),
            max_page_permissions,
        );
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SUBSPACE_VTABLE));
        self.m().reservation = reservation;
        self.mutex.construct();
        self.region_allocator.construct(
            reservation.base().raw() as usize,
            reservation.size(),
            parent_space.allocation_granularity(),
        );
        self.rng.construct();
        self.m().parent_space = parent_space;
        self.m().pkey = key;
        self.m().name = string::new();
        if self.pkey.to_bool() {
            // Here we assume that the initial page permissions are NoAccess, which is
            // currently always the case.
            check!(
                MemoryProtectionKey::has_memory_protection_key_apis(),
                c"base::MemoryProtectionKey::HasMemoryProtectionKeyAPIs()"
            );
            MemoryProtectionKey::set_permissions_and_key(
                AddressRegion::with_address(self.base(), self.size()),
                PagePermissions::NoAccess,
                *self.pkey.deref_mut(),
            );
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(VIRTUAL_ADDRESS_SUBSPACE_VTABLE));
        // TODO(chromium:1218005) here or in the RegionAllocator destructor we should
        // assert that all allocations have been freed. Otherwise we may end up
        // leaking memory on Windows because VirtualFree(subspace_base, 0) will then
        // only free the first allocation in the subspace, not the entire subspace.
        self.parent_space.free_subspace(self.p());
        self.name.destroy();
        self.region_allocator.destroy();
        self.mutex.destroy();
        VirtualAddressSpaceBase::destroy(self);
    }

    pub unsafe fn set_random_seed(&self, seed: isize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.rng.set_seed(seed);
    }

    pub unsafe fn random_page_address(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Note: the random numbers generated here aren't uniformly distributed if the
        // size isn't a power of two.
        let addr = self.base().wrapping_add(rt::rem(self.rng.next_int64() as usize, self.size()));
        round_down_usize(addr, self.allocation_granularity() as isize)
    }

    pub unsafe fn allocate_pages(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        rt::dcheck!(is_aligned(alignment, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_subset(permissions, v8_platform::VirtualAddressSpace::max_page_permissions(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address = self.region_allocator.allocate_region_usize(hint, size, alignment);
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return NULL_ADDRESS;
        }
        if !self.reservation.allocate(Ptr::new(address as *mut rt::c_void), size, to_memory_permission(permissions)) {
            // This most likely means that we ran out of memory.
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return NULL_ADDRESS;
        }
        address
    }

    pub unsafe fn free_pages(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        if !self.reservation.free(Ptr::new(address as *mut rt::c_void), size) {
            // This can happen due to an out-of-memory condition, such as running out
            // of available VMAs for the process.
            fatal_oom(OOMType::Process, c"VirtualAddressSubspace::FreePages".p());
        }
        check_eq!(
            size,
            self.region_allocator.free_region(address, Ptr::null()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        if !self.name.empty() {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(Ptr::new(address as *mut rt::c_void), size, self.name.c_str()),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if self.pkey.to_bool() {
            // Freeing pages in a subspace effectively means replacing them with fresh
            // pages. As such, we need to re-set the protection key on the new pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(address, size), PagePermissions::NoAccess, *self.pkey.deref_mut()), c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    // DCHECK(is_subset(permissions, max_page_permissions()));
    pub unsafe fn set_page_permissions(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.reservation.set_permissions(Ptr::new(address as *mut rt::c_void), size, to_memory_permission(permissions))
    }

    pub unsafe fn allocate_guard_region(&self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // It is guaranteed that reserved address space is inaccessible, so we just
        // need to mark the region as in-use in the region allocator.
        self.region_allocator.allocate_region_at(address, size, RegionState::Allocated)
    }

    pub unsafe fn free_guard_region(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        check_eq!(
            size,
            self.region_allocator.free_region(address, Ptr::null()),
            c"size == region_allocator_.FreeRegion(address)"
        );
    }

    pub unsafe fn allocate_shared_pages(
        &self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        rt::dcheck!(is_aligned(hint, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(offset, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address = self.region_allocator.allocate_region_usize(hint, size, self.allocation_granularity());
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return NULL_ADDRESS;
        }
        if !self.reservation.allocate_shared(
            Ptr::new(address as *mut rt::c_void),
            size,
            to_memory_permission(permissions),
            handle,
            offset,
        ) {
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return NULL_ADDRESS;
        }
        address
    }

    pub unsafe fn free_shared_pages(&self, address: usize, size: usize) {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        check!(
            self.reservation.free_shared(Ptr::new(address as *mut rt::c_void), size),
            c"reservation_.FreeShared(reinterpret_cast<void*>(address), size)"
        );
        check_eq!(
            size,
            self.region_allocator.free_region(address, Ptr::null()),
            c"size == region_allocator_.FreeRegion(address)"
        );
        if !self.name.empty() {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(Ptr::new(address as *mut rt::c_void), size, self.name.c_str()),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
    }

    pub unsafe fn allocate_subspace(
        &self,
        hint: usize,
        size: usize,
        alignment: usize,
        max_page_permissions: PagePermissions,
        key: optional_2<i32>,
        handle: PlatformSharedMemoryHandle,
    ) -> unique_ptr<v8_platform::VirtualAddressSpace, default_delete<v8_platform::VirtualAddressSpace>> {
        // File backed mapping isn't supported for subspaces.
        // DCHECK(!handle.has_value());
        // We don't allow subspaces with different keys as that could be unexpected.
        // If we ever want to support this, we should probably require specifying
        // some flag like kSubspacesMayUseDifferentMemoryProtectionKey when creating
        // the initial subspace and checking that flag here.
        rt::check!(!self.pkey.to_bool() || eq(self.pkey.p(), key.p()), v8_fatal, c"pkey_ implies pkey_ == key");
        rt::dcheck!(is_aligned(alignment, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_aligned(hint, alignment));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::allocation_granularity(self)));
        rt::dcheck!(is_subset(max_page_permissions, v8_platform::VirtualAddressSpace::max_page_permissions(self)));
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let address = self.region_allocator.allocate_region_usize(hint, size, alignment);
        if address == RegionAllocator::ALLOCATION_FAILURE {
            return unique_ptr::new();
        }
        let reservation = self.reservation.create_sub_reservation(
            Ptr::new(address as *mut rt::c_void),
            size,
            to_memory_permission(max_page_permissions),
        );
        if !reservation.base.has_value_2() {
            check_eq!(
                size,
                self.region_allocator.free_region(address, Ptr::null()),
                c"size == region_allocator_.FreeRegion(address)"
            );
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(*reservation.deref_mut(), self.p().cast(), max_page_permissions, key);
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn active_memory_protection_key(&self) -> optional_2<i32> { self.pkey }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    // DCHECK(is_subset(permissions, max_page_permissions()));
    pub unsafe fn recommit_pages(&self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        self.reservation.recommit_pages(Ptr::new(address as *mut rt::c_void), size, to_memory_permission(permissions))
    }

    // DCHECK(is_aligned(address, page_size()));
    // DCHECK(is_aligned(size, page_size()));
    pub unsafe fn discard_system_pages(&self, address: usize, size: usize) -> bool {
        self.reservation.discard_system_pages(Ptr::new(address as *mut rt::c_void), size)
    }

    pub unsafe fn decommit_pages(&self, address: usize, size: usize) -> bool {
        rt::dcheck!(is_aligned(address, v8_platform::VirtualAddressSpace::page_size(self)));
        rt::dcheck!(is_aligned(size, v8_platform::VirtualAddressSpace::page_size(self)));
        let success = self.reservation.decommit_pages(Ptr::new(address as *mut rt::c_void), size);
        if success && !self.name.empty() {
            // Decommitting pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            check!(
                OS::set_memory_region_name(Ptr::new(address as *mut rt::c_void), size, self.name.c_str()),
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if success && self.pkey.to_bool() {
            // Decommitting pages in a subspace effectively means replacing them with
            // fresh pages. As such, we need to re-set the protection key on the new
            // pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(address, size), PagePermissions::NoAccess, *self.pkey.deref_mut()), c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
        success
    }

    pub unsafe fn free_subspace(&self, subspace: Ptr<Self>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let reservation = subspace.reservation;
        let base = reservation.base().raw() as usize;
        check_eq!(
            reservation.size(),
            self.region_allocator.free_region(base, Ptr::null()),
            c"reservation.size() == region_allocator_.FreeRegion(base)"
        );
        check!(
            AddressSpaceReservation::free_sub_reservation(reservation),
            c"reservation_.FreeSubReservation(reservation)"
        );
    }

    pub unsafe fn set_name(&self, name: Ptr<string>) -> bool {
        check!(is_valid_mapping_name(name), c"IsValidMappingName(name)");
        if self.reservation.set_name(name.c_str()) {
            self.name.assign_str_str_2(name);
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
