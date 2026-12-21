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
        &self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        check_null!(self.vas, c"(vas_) == nullptr");
        check_null!(self.base, c"(base_) == nullptr");
        let root_space = get_platform_virtual_address_space();
        const { assert!(Self::USE_CONTIGUOUS_MEMORY) };
        check!(
            is_aligned(reservation_size, root_space.allocation_granularity()),
            c"IsAligned(reservation_size, root_space->allocation_granularity())"
        );
        check!(
            is_aligned(read_only_reservation_size, root_space.allocation_granularity()),
            c"IsAligned(read_only_reservation_size, root_space->allocation_granularity())"
        );
        let mut pkey = optional_2::<i32>::new();
        if Self::USE_CONTIGUOUS_MEMORY && wants_write_protection && ThreadIsolation::enabled() {
            pkey = optional_2::from_value(ThreadIsolation::pkey());
        }
        if ((*root_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).can_allocate_subspaces)(root_space.raw()) {
            rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = rt::same_bytes(((*root_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_subspace)(root_space.raw(), VirtualAddressSpace::NO_HINT, reservation_size, Self::ALIGNMENT, PagePermissions::ReadWrite as i32, rt::same_bytes(pkey), rt::same_bytes(PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)))));
            self.m().vas = subspace.release();
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            check!(!pkey.to_bool(), c"!pkey");
            let reservation_base: usize = ((*root_space.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
                root_space.raw(),
                VirtualAddressSpace::NO_HINT,
                reservation_size,
                Self::ALIGNMENT,
                PagePermissions::NoAccess as i32,
            );
            if reservation_base != 0 {
                let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>())
                    .cast::<EmulatedVirtualAddressSubspace>();
                p.construct(root_space, reservation_base, reservation_size, reservation_size);
                self.m().vas = p.cast();
            }
        }
        if self.vas.is_null() {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"SegmentedTable::InitializeTable (subspace allocation)".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_name)(
            self.vas.raw(),
            Ptr::to(
                &mut rt::scoped(string::with_value(*POINTER_TABLE_ADDRESS_SPACE_NAME.p(), rt::zeroed!(allocator<i8>)))
                    .0,
            )
            .raw(),
        );
        self.m().base = Ptr::new(self.vas.base() as *mut rt::c_void);
        if read_only_reservation_size != 0 {
            self.m().read_only_reservation_size = read_only_reservation_size;
            check_le!(read_only_reservation_size, reservation_size, c"read_only_reservation_size <= reservation_size");
            check_eq_2!(
                0,
                read_only_reservation_size % Self::SEGMENT_SIZE,
                c"0 == read_only_reservation_size % kSegmentSize"
            );
            let first_segment: usize = ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
                self.vas.raw(),
                self.vas.base(),
                read_only_reservation_size,
                Self::ALIGNMENT,
                PagePermissions::Read as i32,
            );
            if first_segment != self.vas.base() {
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _cmp = first_segment.wrapping_sub(self.vas.base()) == Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET as usize;
            rt::check!(_cmp, v8_fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size != 0 {
            // Deallocate all read only segments.
            ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
                self.vas.raw(),
                self.vas.base(),
                self.read_only_reservation_size,
            );
        }
        self.m().base = Ptr::null();
        if !self.vas.is_null() {
            ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).delete)(self.vas.raw());
        }
        self.m().vas = Ptr::null();
    }

    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn free_table_segment(&self, segment: SegmentedTableBaseSegmentBase) {
        let segment_start = self.vas.base().wrapping_add(segment.offset() as usize);
        ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).free_pages)(
            self.vas.raw(),
            segment_start,
            Self::SEGMENT_SIZE,
        );
    }

    /// Tries to allocate a segment from the table. Its memory is zero-filled.
    pub unsafe fn try_allocate_segment(&self) -> OptionalSegmentBase {
        let start: usize = ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            self.vas.raw(),
            VirtualAddressSpace::NO_HINT,
            Self::SEGMENT_SIZE,
            Self::SEGMENT_SIZE,
            PagePermissions::ReadWrite as i32,
        );
        if start == 0 {
            return OptionalSegmentBase::new();
        }
        let offset = start.wrapping_sub(self.vas.base()) as u32;
        let segment = SegmentedTableBaseSegmentBase::at(offset);
        OptionalSegmentBase::from_value(segment)
    }

    pub unsafe fn unseal_read_only_segments(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            self.vas.raw(),
            self.vas.base(),
            self.read_only_reservation_size,
            PagePermissions::ReadWrite as i32,
        );
        check!(success, c"success");
    }

    /// Helpers to toggle the first segment's permissions between Read (sealed)
    /// and ReadWrite (unsealed).
    pub unsafe fn seal_read_only_segments(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((*self.vas.cast::<Ptr<VirtualAddressSpaceVtable>>()).set_page_permissions)(
            self.vas.raw(),
            self.vas.base(),
            self.read_only_reservation_size,
            PagePermissions::Read as i32,
        );
        check!(success, c"success");
    }
}
