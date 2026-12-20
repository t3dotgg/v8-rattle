// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/virtual-address-space.cc, src/base/virtual-address-space.h

use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, page_permissions};
use crate::lib::__algorithm::all_of::all_of___wrap_iter_const_i8_ptr_Lambda;
use crate::lib::__memory::unique_ptr::unique_ptr_VirtualAddressSpace;
use crate::lib::__optional::comparison::op_eq_i32_i32_0;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_AddressSpaceReservation};
use crate::lib::ctype::isalnum;
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{CmpEQImpl_usize_usize, FatalOOM, V8_Fatal, oom_type};
use crate::src::base::macros::RoundDown_usize;
use crate::src::base::platform::memory_protection_key::MemoryProtectionKey;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{AddressSpaceReservation, OS, OS_MemoryPermission, os_memory_permission};
use crate::src::base::region_allocator::{RegionAllocator, region_allocator_region_state};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::offset_of;

pub unsafe fn ToMemoryPermission(permissions: PagePermissions) -> OS_MemoryPermission {
    match permissions {
        page_permissions::kNoAccess => os_memory_permission::kNoAccess,
        page_permissions::kRead => os_memory_permission::kRead,
        page_permissions::kReadWrite => os_memory_permission::kReadWrite,
        page_permissions::kReadWriteExecute => os_memory_permission::kReadWriteExecute,
        page_permissions::kReadExecute => os_memory_permission::kReadExecute,
        _ => {
            // Other combinations are currently not supported.
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }
}

pub unsafe fn IsValidMappingName(name: *const basic_string<i8>) -> bool {
    all_of___wrap_iter_const_i8_ptr_Lambda(
        <basic_string<i8>>::__Cr_begin_const_a7072(name),
        <basic_string<i8>>::__Cr_end_const_83253(name),
        IsValidMappingName_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsValidMappingName_Lambda {
    pub _empty: u8,
}

impl IsValidMappingName_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { isalnum(c as u8 as i32) != 0 || c as u8 == b'-' }
}

impl VirtualAddressSpace {
    pub unsafe fn ctor(this: *mut Self) {
        let made_1 = VirtualAddressSpaceBase::new(
            OS::CommitPageSize(),
            OS::AllocatePageSize(),
            kNullAddress,
            usize::MAX,
            page_permissions::kReadWriteExecute,
        );
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(VirtualAddressSpaceBase, base.max_page_permissions_) + size_of::<PagePermissions>(),
        );
        (*this).base.base.vptr = &raw const VirtualAddressSpace_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn SetRandomSeed(this: *mut Self, seed: isize) { OS::SetRandomMmapSeed(seed); }

    pub unsafe fn RandomPageAddress(this: *mut Self) -> usize { OS::GetRandomMmapAddr() as usize }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        OS::Allocate(
            hint as *mut rt::c_void,
            size,
            alignment,
            ToMemoryPermission(permissions),
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        ) as usize
    }

    pub unsafe fn FreePages(this: *mut Self, address: usize, size: usize) {
        OS::Free(address as *mut rt::c_void, size);
    }

    pub unsafe fn SetPagePermissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        OS::SetPermissions(address as *mut rt::c_void, size, ToMemoryPermission(permissions))
    }

    pub unsafe fn AllocateGuardRegion(this: *mut Self, address: usize, size: usize) -> bool {
        let hint = address as *mut rt::c_void;
        let result = OS::Allocate(
            hint,
            size,
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(&raw const (*this).base.base),
            os_memory_permission::kNoAccess,
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        if !result.is_null() && result != hint {
            OS::Free(result, size);
        }
        result == hint
    }

    pub unsafe fn FreeGuardRegion(this: *mut Self, address: usize, size: usize) {
        OS::Free(address as *mut rt::c_void, size);
    }

    pub unsafe fn CanAllocateSubspaces(this: *mut Self) -> bool { OS::CanReserveAddressSpace() }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        OS::AllocateShared_void_ptr(hint as *mut rt::c_void, size, ToMemoryPermission(permissions), handle, offset)
            as usize
    }

    pub unsafe fn FreeSharedPages(this: *mut Self, address: usize, size: usize) {
        OS::FreeShared(address as *mut rt::c_void, size);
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
        let mut reservation = OS::CreateAddressSpaceReservation(
            hint as *mut rt::c_void,
            size,
            alignment,
            ToMemoryPermission(max_page_permissions),
            handle,
        );
        if !__optional_storage_base_AddressSpaceReservation::__Cr_has_value_const_8f61d(
            &raw const reservation.base.base.base.base.base,
        ) {
            return unique_ptr_VirtualAddressSpace::new_157();
        }
        let p_1 = rt::operator_new(size_of::<VirtualAddressSubspace>()) as *mut VirtualAddressSubspace;
        VirtualAddressSubspace::ctor(
            p_1,
            *__Cr_optional_15d95::<AddressSpaceReservation>::__Cr_op_deref_c7901(&raw mut reservation),
            this as *mut VirtualAddressSpaceBase,
            max_page_permissions,
            key,
        );
        unique_ptr_VirtualAddressSpace::new_165(p_1 as *mut crate::include::v8_platform::VirtualAddressSpace)
    }

    pub unsafe fn ActiveMemoryProtectionKey(this: *mut Self) -> __Cr_optional_15d95<i32> {
        __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
    }

    pub unsafe fn RecommitPages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        OS::RecommitPages(address as *mut rt::c_void, size, ToMemoryPermission(permissions))
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool {
        OS::DiscardSystemPages(address as *mut rt::c_void, size)
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: usize, size: usize) -> bool {
        OS::DecommitPages(address as *mut rt::c_void, size)
    }

    pub unsafe fn FreeSubspace(this: *mut Self, subspace: *mut VirtualAddressSubspace) {
        OS::FreeAddressSpaceReservation((*subspace).reservation_);
    }
}

impl VirtualAddressSubspace {
    pub unsafe fn ctor(
        this: *mut Self,
        reservation: AddressSpaceReservation,
        parent_space: *mut VirtualAddressSpaceBase,
        max_page_permissions: PagePermissions,
        key: __Cr_optional_15d95<i32>,
    ) {
        *(this as *mut VirtualAddressSpaceBase) = VirtualAddressSpaceBase::new(
            crate::include::v8_platform::VirtualAddressSpace::page_size(
                parent_space as *const crate::include::v8_platform::VirtualAddressSpace,
            ),
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(
                parent_space as *const crate::include::v8_platform::VirtualAddressSpace,
            ),
            reservation.base() as usize,
            reservation.size(),
            max_page_permissions,
        );
        (*this).base.base.vptr = &raw const VirtualAddressSubspace_VTABLE.0.0.slots as *const rt::Table;
        (*this).reservation_ = reservation;
        Mutex::ctor(&raw mut (*this).mutex_);
        RegionAllocator::ctor(
            &raw mut (*this).region_allocator_,
            reservation.base() as usize,
            reservation.size(),
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(
                parent_space as *const crate::include::v8_platform::VirtualAddressSpace,
            ),
        );
        RandomNumberGenerator::ctor(&raw mut (*this).rng_);
        (*this).parent_space_ = parent_space;
        (*this).pkey_ = key;
        <basic_string<i8>>::ctor(&raw mut (*this).name_);
        if (*this).pkey_.__Cr_to_bool_const_b2e93() {
            // Here we assume that the initial page permissions are kNoAccess, which is
            // currently always the case.
            rt::check!(
                MemoryProtectionKey::HasMemoryProtectionKeyAPIs(),
                V8_Fatal,
                c"base::MemoryProtectionKey::HasMemoryProtectionKeyAPIs()"
            );
            MemoryProtectionKey::SetPermissionsAndKey(
                AddressRegion::new_usize(
                    crate::include::v8_platform::VirtualAddressSpace::base(
                        this as *const crate::include::v8_platform::VirtualAddressSpace,
                    ),
                    crate::include::v8_platform::VirtualAddressSpace::size(
                        this as *const crate::include::v8_platform::VirtualAddressSpace,
                    ),
                ),
                page_permissions::kNoAccess,
                *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).pkey_),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const VirtualAddressSubspace_VTABLE.0.0.slots as *const rt::Table;
        // TODO(chromium:1218005) here or in the RegionAllocator destructor we should
        // assert that all allocations have been freed. Otherwise we may end up
        // leaking memory on Windows because VirtualFree(subspace_base, 0) will then
        // only free the first allocation in the subspace, not the entire subspace.
        ((**((*this).parent_space_ as *const *const VirtualAddressSpaceBase_vtable)).FreeSubspace)(
            (*this).parent_space_,
            this,
        );
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name_);
        RegionAllocator::dtor(&raw mut (*this).region_allocator_);
        Mutex::dtor(&raw mut (*this).mutex_);
        VirtualAddressSpaceBase::dtor(this as *mut VirtualAddressSpaceBase);
    }

    pub unsafe fn SetRandomSeed(this: *mut Self, seed: isize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        RandomNumberGenerator::SetSeed(&raw mut (*this).rng_, seed);
    }

    pub unsafe fn RandomPageAddress(this: *mut Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Note: the random numbers generated here aren't uniformly distributed if the
        // size isn't a power of two.
        let addr = crate::include::v8_platform::VirtualAddressSpace::base(
            this as *const crate::include::v8_platform::VirtualAddressSpace,
        )
        .wrapping_add(rt::rem(
            RandomNumberGenerator::NextInt64(&raw mut (*this).rng_) as usize,
            crate::include::v8_platform::VirtualAddressSpace::size(
                this as *const crate::include::v8_platform::VirtualAddressSpace,
            ),
        ));
        RoundDown_usize(
            addr,
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(
                this as *const crate::include::v8_platform::VirtualAddressSpace,
            ) as isize,
        )
    }

    pub unsafe fn AllocatePages(
        this: *mut Self,
        hint: usize,
        size: usize,
        alignment: usize,
        permissions: PagePermissions,
    ) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let address = RegionAllocator::AllocateRegion_usize(&raw mut (*this).region_allocator_, hint, size, alignment);
        if address == RegionAllocator::kAllocationFailure {
            return kNullAddress;
        }
        if !AddressSpaceReservation::Allocate(
            &raw mut (*this).reservation_,
            address as *mut rt::c_void,
            size,
            ToMemoryPermission(permissions),
        ) {
            // This most likely means that we ran out of memory.
            let _cmp = CmpEQImpl_usize_usize(
                size,
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
            return kNullAddress;
        }
        address
    }

    pub unsafe fn FreePages(this: *mut Self, address: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        if !AddressSpaceReservation::Free(&raw mut (*this).reservation_, address as *mut rt::c_void, size) {
            // This can happen due to an out-of-memory condition, such as running out
            // of available VMAs for the process.
            FatalOOM(oom_type::kProcess, c"VirtualAddressSubspace::FreePages".as_ptr());
        }
        let _cmp = CmpEQImpl_usize_usize(
            size,
            RegionAllocator::FreeRegion(
                &raw mut (*this).region_allocator_,
                address,
                std::ptr::null_mut::<AddressRegion>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_) {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            rt::check!(
                OS::SetMemoryRegionName(
                    address as *mut rt::c_void,
                    size,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
                ),
                V8_Fatal,
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if (*this).pkey_.__Cr_to_bool_const_b2e93() {
            // Freeing pages in a subspace effectively means replacing them with fresh
            // pages. As such, we need to re-set the protection key on the new pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            rt::check!(MemoryProtectionKey::SetPermissionsAndKey(AddressRegion::new_usize(address, size), page_permissions::kNoAccess, *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).pkey_)), V8_Fatal, c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
    }

    pub unsafe fn SetPagePermissions(
        this: *mut Self,
        address: usize,
        size: usize,
        permissions: PagePermissions,
    ) -> bool {
        AddressSpaceReservation::SetPermissions(
            &raw mut (*this).reservation_,
            address as *mut rt::c_void,
            size,
            ToMemoryPermission(permissions),
        )
    }

    pub unsafe fn AllocateGuardRegion(this: *mut Self, address: usize, size: usize) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // It is guaranteed that reserved address space is inaccessible, so we just
        // need to mark the region as in-use in the region allocator.
        RegionAllocator::AllocateRegionAt(
            &raw mut (*this).region_allocator_,
            address,
            size,
            region_allocator_region_state::kAllocated,
        )
    }

    pub unsafe fn FreeGuardRegion(this: *mut Self, address: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let _cmp = CmpEQImpl_usize_usize(
            size,
            RegionAllocator::FreeRegion(
                &raw mut (*this).region_allocator_,
                address,
                std::ptr::null_mut::<AddressRegion>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
    }

    pub unsafe fn AllocateSharedPages(
        this: *mut Self,
        hint: usize,
        size: usize,
        permissions: PagePermissions,
        handle: SharedMemoryHandle,
        offset: usize,
    ) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let address = RegionAllocator::AllocateRegion_usize(
            &raw mut (*this).region_allocator_,
            hint,
            size,
            crate::include::v8_platform::VirtualAddressSpace::allocation_granularity(
                this as *const crate::include::v8_platform::VirtualAddressSpace,
            ),
        );
        if address == RegionAllocator::kAllocationFailure {
            return kNullAddress;
        }
        if !AddressSpaceReservation::AllocateShared(
            &raw mut (*this).reservation_,
            address as *mut rt::c_void,
            size,
            ToMemoryPermission(permissions),
            handle,
            offset,
        ) {
            let _cmp = CmpEQImpl_usize_usize(
                size,
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
            return kNullAddress;
        }
        address
    }

    pub unsafe fn FreeSharedPages(this: *mut Self, address: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // The order here is important: on Windows, the allocation first has to be
        // freed to a placeholder before the placeholder can be merged (during the
        // merge_callback) with any surrounding placeholder mappings.
        rt::check!(
            AddressSpaceReservation::FreeShared(&raw mut (*this).reservation_, address as *mut rt::c_void, size),
            V8_Fatal,
            c"reservation_.FreeShared(reinterpret_cast<void*>(address), size)"
        );
        let _cmp = CmpEQImpl_usize_usize(
            size,
            RegionAllocator::FreeRegion(
                &raw mut (*this).region_allocator_,
                address,
                std::ptr::null_mut::<AddressRegion>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_) {
            // Freeing pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            rt::check!(
                OS::SetMemoryRegionName(
                    address as *mut rt::c_void,
                    size,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
                ),
                V8_Fatal,
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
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
        // File backed mapping isn't supported for subspaces.
        // We don't allow subspaces with different keys as that could be unexpected.
        // If we ever want to support this, we should probably require specifying
        // some flag like kSubspacesMayUseDifferentMemoryProtectionKey when creating
        // the initial subspace and checking that flag here.
        rt::check!(
            !(*this).pkey_.__Cr_to_bool_const_b2e93() || op_eq_i32_i32_0(&raw const (*this).pkey_, &raw const key),
            V8_Fatal,
            c"pkey_ implies pkey_ == key"
        );
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let address = RegionAllocator::AllocateRegion_usize(&raw mut (*this).region_allocator_, hint, size, alignment);
        if address == RegionAllocator::kAllocationFailure {
            return unique_ptr_VirtualAddressSpace::new_157();
        }
        let mut reservation = AddressSpaceReservation::CreateSubReservation(
            &raw mut (*this).reservation_,
            address as *mut rt::c_void,
            size,
            ToMemoryPermission(max_page_permissions),
        );
        if !__optional_storage_base_AddressSpaceReservation::__Cr_has_value_const_8f61d(
            &raw const reservation.base.base.base.base.base,
        ) {
            let _cmp = CmpEQImpl_usize_usize(
                size,
                RegionAllocator::FreeRegion(
                    &raw mut (*this).region_allocator_,
                    address,
                    std::ptr::null_mut::<AddressRegion>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"size == region_allocator_.FreeRegion(address)");
            return unique_ptr_VirtualAddressSpace::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(
            p_1,
            *__Cr_optional_15d95::<AddressSpaceReservation>::__Cr_op_deref_c7901(&raw mut reservation),
            this as *mut VirtualAddressSpaceBase,
            max_page_permissions,
            key,
        );
        unique_ptr_VirtualAddressSpace::new_165(p_1 as *mut crate::include::v8_platform::VirtualAddressSpace)
    }

    pub unsafe fn ActiveMemoryProtectionKey(this: *mut Self) -> __Cr_optional_15d95<i32> { (*this).pkey_ }

    pub unsafe fn RecommitPages(this: *mut Self, address: usize, size: usize, permissions: PagePermissions) -> bool {
        AddressSpaceReservation::RecommitPages(
            &raw mut (*this).reservation_,
            address as *mut rt::c_void,
            size,
            ToMemoryPermission(permissions),
        )
    }

    pub unsafe fn DiscardSystemPages(this: *mut Self, address: usize, size: usize) -> bool {
        AddressSpaceReservation::DiscardSystemPages(&raw mut (*this).reservation_, address as *mut rt::c_void, size)
    }

    pub unsafe fn DecommitPages(this: *mut Self, address: usize, size: usize) -> bool {
        let success =
            AddressSpaceReservation::DecommitPages(&raw mut (*this).reservation_, address as *mut rt::c_void, size);
        if success && !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).name_) {
            // Decommitting pages (via MAP_FIXED) resets the name of the mapping.
            // So we need to set it again here.
            rt::check!(
                OS::SetMemoryRegionName(
                    address as *mut rt::c_void,
                    size,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
                ),
                V8_Fatal,
                c"OS::SetMemoryRegionName(reinterpret_cast<void*>(address), size, name_.c_str())"
            );
        }
        if success && (*this).pkey_.__Cr_to_bool_const_b2e93() {
            // Decommitting pages in a subspace effectively means replacing them with
            // fresh pages. As such, we need to re-set the protection key on the new
            // pages.
            //
            // TODO(saelo): consider making AddressSpaceReservation aware of memory
            // protection keys to move this logic closer to where the pages are
            // replaced to make this more clear.
            rt::check!(MemoryProtectionKey::SetPermissionsAndKey(AddressRegion::new_usize(address, size), page_permissions::kNoAccess, *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).pkey_)), V8_Fatal, c"base::MemoryProtectionKey::SetPermissionsAndKey( {address, size}, PagePermissions::kNoAccess, *pkey_)");
        }
        success
    }

    pub unsafe fn FreeSubspace(this: *mut Self, subspace: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let reservation = (*subspace).reservation_;
        let base = reservation.base() as usize;
        let _cmp = CmpEQImpl_usize_usize(
            reservation.size(),
            RegionAllocator::FreeRegion(
                &raw mut (*this).region_allocator_,
                base,
                std::ptr::null_mut::<AddressRegion>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"reservation.size() == region_allocator_.FreeRegion(base)");
        rt::check!(
            AddressSpaceReservation::FreeSubReservation(reservation),
            V8_Fatal,
            c"reservation_.FreeSubReservation(reservation)"
        );
    }

    pub unsafe fn SetName(this: *mut Self, name: *const basic_string<i8>) -> bool {
        rt::check!(IsValidMappingName(name), V8_Fatal, c"IsValidMappingName(name)");
        if AddressSpaceReservation::SetName(
            &raw mut (*this).reservation_,
            <basic_string<i8>>::__Cr_c_str_const_e0295(name),
        ) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).name_, name);
            return true;
        }
        false
    }
}

pub const kNullAddress: usize = 0;

pub static kNullAddress_: rt::Const<usize> = rt::Const::new(kNullAddress);

/// Common parent class to implement deletion of subspaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceBase {
    pub base: crate::include::v8_platform::VirtualAddressSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceBase_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceBase),
    pub delete: unsafe fn(*mut VirtualAddressSpaceBase),
    pub SetRandomSeed: unsafe fn(*mut VirtualAddressSpaceBase, isize),
    pub RandomPageAddress: unsafe fn(*mut VirtualAddressSpaceBase) -> usize,
    pub AllocatePages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub AllocateSharedPages:
        unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut VirtualAddressSpaceBase) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut VirtualAddressSpaceBase) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut VirtualAddressSpaceBase,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut VirtualAddressSpaceBase, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut VirtualAddressSpaceBase, *const basic_string<i8>) -> bool,
    pub FreeSubspace: unsafe fn(*mut VirtualAddressSpaceBase, *mut VirtualAddressSubspace),
}

pub static VirtualAddressSpaceBase_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpaceBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpaceBase_vtable {
            destroy: VirtualAddressSpaceBase::dtor,
            delete: |p0| unsafe {
                VirtualAddressSpaceBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: |p0, p1| rt::pure_virtual(),
            RandomPageAddress: |p0| rt::pure_virtual(),
            AllocatePages: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            FreePages: |p0, p1, p2| rt::pure_virtual(),
            SetPagePermissions: |p0, p1, p2, p3| rt::pure_virtual(),
            AllocateGuardRegion: |p0, p1, p2| rt::pure_virtual(),
            FreeGuardRegion: |p0, p1, p2| rt::pure_virtual(),
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            FreeSharedPages: |p0, p1, p2| rt::pure_virtual(),
            ActiveMemoryProtectionKey: |p0| rt::pure_virtual(),
            CanAllocateSubspaces: |p0| rt::pure_virtual(),
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            RecommitPages: |p0, p1, p2, p3| rt::pure_virtual(),
            DiscardSystemPages: |p0, p1, p2| unsafe {
                crate::include::v8_platform::VirtualAddressSpace::DiscardSystemPages(
                    p0 as *mut crate::include::v8_platform::VirtualAddressSpace,
                    p1,
                    p2,
                )
            },
            DecommitPages: |p0, p1, p2| rt::pure_virtual(),
            SetName: |p0, p1| unsafe {
                crate::include::v8_platform::VirtualAddressSpace::SetName(
                    p0 as *mut crate::include::v8_platform::VirtualAddressSpace,
                    p1,
                )
            },
            FreeSubspace: |p0, p1| rt::pure_virtual(),
        },
    },));

impl VirtualAddressSpaceBase {
    #[inline]
    pub unsafe fn new(p1: usize, p2: usize, p3: usize, p4: usize, p5: PagePermissions) -> Self {
        let mut this = Self { base: crate::include::v8_platform::VirtualAddressSpace::new(p1, p2, p3, p4, p5) };
        this.base.vptr = &raw const VirtualAddressSpaceBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::include::v8_platform::VirtualAddressSpace::dtor(
            this as *mut crate::include::v8_platform::VirtualAddressSpace,
        );
    }
}

/// The virtual address space of the current process. Conceptionally, there
/// should only be one such "root" instance. However, in practice there is no
/// issue with having multiple instances as the actual resources are managed by
/// the OS kernel.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpace {
    pub base: VirtualAddressSpaceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpace_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpace),
    pub delete: unsafe fn(*mut VirtualAddressSpace),
    pub SetRandomSeed: unsafe fn(*mut VirtualAddressSpace, isize),
    pub RandomPageAddress: unsafe fn(*mut VirtualAddressSpace) -> usize,
    pub AllocatePages: unsafe fn(*mut VirtualAddressSpace, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub AllocateSharedPages: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut VirtualAddressSpace, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut VirtualAddressSpace) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut VirtualAddressSpace) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut VirtualAddressSpace,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut VirtualAddressSpace, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut VirtualAddressSpace, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut VirtualAddressSpace, *const basic_string<i8>) -> bool,
    pub FreeSubspace: unsafe fn(*mut VirtualAddressSpace, *mut VirtualAddressSubspace),
}

pub static VirtualAddressSpace_VTABLE: rt::Const<(rt::VTable<VirtualAddressSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSpace_vtable {
            destroy: VirtualAddressSpace::dtor,
            delete: |p0| unsafe {
                VirtualAddressSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: VirtualAddressSpace::SetRandomSeed,
            RandomPageAddress: VirtualAddressSpace::RandomPageAddress,
            AllocatePages: VirtualAddressSpace::AllocatePages,
            FreePages: VirtualAddressSpace::FreePages,
            SetPagePermissions: VirtualAddressSpace::SetPagePermissions,
            AllocateGuardRegion: VirtualAddressSpace::AllocateGuardRegion,
            FreeGuardRegion: VirtualAddressSpace::FreeGuardRegion,
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| unsafe {
                VirtualAddressSpace::AllocateSharedPages(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            FreeSharedPages: VirtualAddressSpace::FreeSharedPages,
            ActiveMemoryProtectionKey: VirtualAddressSpace::ActiveMemoryProtectionKey,
            CanAllocateSubspaces: VirtualAddressSpace::CanAllocateSubspaces,
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                VirtualAddressSpace::AllocateSubspace(p0, p1, p2, p3, p4, rt::same_bytes(p5), rt::same_bytes(p6))
            },
            RecommitPages: VirtualAddressSpace::RecommitPages,
            DiscardSystemPages: VirtualAddressSpace::DiscardSystemPages,
            DecommitPages: VirtualAddressSpace::DecommitPages,
            SetName: VirtualAddressSpace::SetName,
            FreeSubspace: VirtualAddressSpace::FreeSubspace,
        },
    },));

impl VirtualAddressSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VirtualAddressSpaceBase::dtor(this as *mut VirtualAddressSpaceBase); }

    /// It's not possible to assign a name to the root virtual address space.
    #[inline]
    pub unsafe fn SetName(this: *mut Self, name: *const basic_string<i8>) -> bool { false }
}

/// A subspace of a parent virtual address space. This represents a reserved
/// contiguous region of virtual address space in the current process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSubspace {
    pub base: VirtualAddressSpaceBase,
    /// The address space reservation backing this subspace.
    pub reservation_: AddressSpaceReservation,
    /// Mutex guarding the non-threadsafe RegionAllocator and
    /// RandomNumberGenerator.
    pub mutex_: Mutex,
    /// RegionAllocator to manage the virtual address reservation and divide it
    /// into further regions as necessary.
    pub region_allocator_: RegionAllocator,
    /// Random number generator for generating random addresses.
    pub rng_: RandomNumberGenerator,
    /// Pointer to the parent space. Must be kept alive by the owner of this
    /// instance during its lifetime.
    pub parent_space_: *mut VirtualAddressSpaceBase,
    /// Memory protection key for this virtual address subspace.
    /// If set, all memory pages allocated in this subspace will use this key.
    ///
    /// The way this is implemented is that we initially set the key for the
    /// entire backing memory and then ensure that we re-set it whenever we
    /// replace pages in for example FreePages() and DecommitPages(). This way,
    /// all memory pages in this space always have this key set.
    pub pkey_: __Cr_optional_15d95<i32>,
    /// The name assigned to this virtual address space. Only used if SetName is
    /// called and completes successfully, meaning that the OS supports names for
    /// anonymous memory regions.
    pub name_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSubspace_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSubspace),
    pub delete: unsafe fn(*mut VirtualAddressSubspace),
    pub SetRandomSeed: unsafe fn(*mut VirtualAddressSubspace, isize),
    pub RandomPageAddress: unsafe fn(*mut VirtualAddressSubspace) -> usize,
    pub AllocatePages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, usize, PagePermissions) -> usize,
    pub FreePages: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub SetPagePermissions: unsafe fn(*mut VirtualAddressSubspace, usize, usize, PagePermissions) -> bool,
    pub AllocateGuardRegion: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub FreeGuardRegion: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub AllocateSharedPages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, PagePermissions, u32, usize) -> usize,
    pub FreeSharedPages: unsafe fn(*mut VirtualAddressSubspace, usize, usize),
    pub ActiveMemoryProtectionKey: unsafe fn(*mut VirtualAddressSubspace) -> __Cr_optional_15d95<i32>,
    pub CanAllocateSubspaces: unsafe fn(*mut VirtualAddressSubspace) -> bool,
    pub AllocateSubspace: unsafe fn(
        *mut VirtualAddressSubspace,
        usize,
        usize,
        usize,
        PagePermissions,
        usize,
        usize,
    ) -> unique_ptr_VirtualAddressSpace,
    pub RecommitPages: unsafe fn(*mut VirtualAddressSubspace, usize, usize, PagePermissions) -> bool,
    pub DiscardSystemPages: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub DecommitPages: unsafe fn(*mut VirtualAddressSubspace, usize, usize) -> bool,
    pub SetName: unsafe fn(*mut VirtualAddressSubspace, *const basic_string<i8>) -> bool,
    pub FreeSubspace: unsafe fn(*mut VirtualAddressSubspace, *mut VirtualAddressSubspace),
}

pub static VirtualAddressSubspace_VTABLE: rt::Const<(rt::VTable<VirtualAddressSubspace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VirtualAddressSubspace_vtable {
            destroy: VirtualAddressSubspace::dtor,
            delete: |p0| unsafe {
                VirtualAddressSubspace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetRandomSeed: VirtualAddressSubspace::SetRandomSeed,
            RandomPageAddress: VirtualAddressSubspace::RandomPageAddress,
            AllocatePages: VirtualAddressSubspace::AllocatePages,
            FreePages: VirtualAddressSubspace::FreePages,
            SetPagePermissions: VirtualAddressSubspace::SetPagePermissions,
            AllocateGuardRegion: VirtualAddressSubspace::AllocateGuardRegion,
            FreeGuardRegion: VirtualAddressSubspace::FreeGuardRegion,
            AllocateSharedPages: |p0, p1, p2, p3, p4, p5| unsafe {
                VirtualAddressSubspace::AllocateSharedPages(p0, p1, p2, p3, rt::same_bytes(p4), p5)
            },
            FreeSharedPages: VirtualAddressSubspace::FreeSharedPages,
            ActiveMemoryProtectionKey: VirtualAddressSubspace::ActiveMemoryProtectionKey,
            CanAllocateSubspaces: VirtualAddressSubspace::CanAllocateSubspaces,
            AllocateSubspace: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                VirtualAddressSubspace::AllocateSubspace(p0, p1, p2, p3, p4, rt::same_bytes(p5), rt::same_bytes(p6))
            },
            RecommitPages: VirtualAddressSubspace::RecommitPages,
            DiscardSystemPages: VirtualAddressSubspace::DiscardSystemPages,
            DecommitPages: VirtualAddressSubspace::DecommitPages,
            SetName: VirtualAddressSubspace::SetName,
            FreeSubspace: VirtualAddressSubspace::FreeSubspace,
        },
    },));

impl VirtualAddressSubspace {
    #[inline]
    pub unsafe fn CanAllocateSubspaces(this: *mut Self) -> bool { true }
}
