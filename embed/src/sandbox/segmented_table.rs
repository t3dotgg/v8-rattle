// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h
// What libv8.so has in another form than src/sandbox/segmented_table.rs, or alone.

use super::*;
use crate::include::v8_platform::VirtualAddressSpaceVtable;

impl SegmentedTableBase {
    /// Initializes the table by reserving the backing memory.
    pub unsafe fn initialize(
        this: *mut Self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        check_null!((*this).vas, c"(vas_) == nullptr");
        check_null!((*this).base, c"(base_) == nullptr");
        let root_space = get_platform_virtual_address_space();
        const { assert!(Self::USE_CONTIGUOUS_MEMORY) };
        check!(
            is_aligned(reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            c"IsAligned(reservation_size, root_space->allocation_granularity())"
        );
        check!(
            is_aligned(read_only_reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            c"IsAligned(read_only_reservation_size, root_space->allocation_granularity())"
        );
        let mut pkey = optional::<i32>::new_2();
        if Self::USE_CONTIGUOUS_MEMORY && wants_write_protection && ThreadIsolation::enabled() {
            pkey = optional::<i32>::from_v(ThreadIsolation::pkey());
        }
        if ((**(root_space as *const *const VirtualAddressSpaceVtable)).can_allocate_subspaces)(root_space) {
            {
                rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = rt::same_bytes(((**(root_space as *const *const VirtualAddressSpaceVtable)).allocate_subspace)(root_space, VirtualAddressSpace::NO_HINT, reservation_size, Self::ALIGNMENT, PagePermissions::ReadWrite as i32, rt::same_bytes(pkey), rt::same_bytes(PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)))));
                (*this).vas =
                    unique_ptr::<VirtualAddressSpace, default_delete<VirtualAddressSpace>>::release(&raw mut subspace);
            }
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            check!(!pkey.to_bool(), c"!pkey");
            let reservation_base: usize = ((**(root_space as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                root_space,
                VirtualAddressSpace::NO_HINT,
                reservation_size,
                Self::ALIGNMENT,
                PagePermissions::NoAccess as i32,
            );
            if reservation_base != 0 {
                let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>())
                    as *mut EmulatedVirtualAddressSubspace;
                EmulatedVirtualAddressSubspace::construct(
                    p,
                    root_space,
                    reservation_base,
                    reservation_size,
                    reservation_size,
                );
                (*this).vas = p as *mut VirtualAddressSpace;
            }
        }
        if (*this).vas.is_null() {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"SegmentedTable::InitializeTable (subspace allocation)".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_name)(
            (*this).vas,
            &rt::scoped(string::with_s(*POINTER_TABLE_ADDRESS_SPACE_NAME.p(), rt::zeroed!(allocator<i8>))).0,
        );
        (*this).base = VirtualAddressSpace::base((*this).vas) as *mut rt::c_void;
        if read_only_reservation_size != 0 {
            (*this).read_only_reservation_size = read_only_reservation_size;
            check_le!(read_only_reservation_size, reservation_size, c"read_only_reservation_size <= reservation_size");
            let _cmp = cmp_eq_impl_i32_usize(0, read_only_reservation_size % Self::SEGMENT_SIZE);
            rt::check!(_cmp, v8_fatal, c"0 == read_only_reservation_size % kSegmentSize");
            let first_segment: usize = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                read_only_reservation_size,
                Self::ALIGNMENT,
                PagePermissions::Read as i32,
            );
            if first_segment != VirtualAddressSpace::base((*this).vas) {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _cmp = cmp_eq_impl_usize(
                first_segment.wrapping_sub(VirtualAddressSpace::base((*this).vas)),
                Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET,
            );
            rt::check!(_cmp, v8_fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size != 0 {
            // Deallocate all read only segments.
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                (*this).read_only_reservation_size,
            );
        }
        (*this).base = std::ptr::null_mut::<rt::c_void>();
        if !(*this).vas.is_null() {
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).delete)((*this).vas);
        }
        (*this).vas = std::ptr::null_mut::<VirtualAddressSpace>();
    }

    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn free_table_segment(this: *mut Self, segment: SegmentedTableBaseSegmentBase) {
        let segment_start = VirtualAddressSpace::base((*this).vas).wrapping_add(segment.offset() as usize);
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
            (*this).vas,
            segment_start,
            Self::SEGMENT_SIZE,
        );
    }

    /// Tries to allocate a segment from the table.
    pub unsafe fn try_allocate_segment(this: *mut Self) -> OptionalSegmentBase {
        let start: usize = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            (*this).vas,
            VirtualAddressSpace::NO_HINT,
            Self::SEGMENT_SIZE,
            Self::SEGMENT_SIZE,
            PagePermissions::ReadWrite as i32,
        );
        if start == 0 {
            return OptionalSegmentBase::new();
        }
        let offset = start.wrapping_sub(VirtualAddressSpace::base((*this).vas)) as u32;
        let segment = SegmentedTableBaseSegmentBase::at(offset);
        OptionalSegmentBase::from_v(segment)
    }

    pub unsafe fn unseal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::ReadWrite as i32,
        );
        check!(success, c"success");
    }

    /// Helpers to toggle the first segment's permissions between Read (sealed)
    /// and ReadWrite (unsealed).
    pub unsafe fn seal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::Read as i32,
        );
        check!(success, c"success");
    }
}
