// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/trusted-range.cc, src/heap/trusted-range.h

use crate::include::v8_internal::{GB, MB};
use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, page_freeing_mode, page_initialization_mode};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{IsAligned_usize_usize, RoundDown_usize};
use crate::src::common::globals::kContiguousReadOnlyReservationSize;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{GetPlatformPageAllocator, VirtualMemoryCage, VirtualMemoryCage_ReservationParams};

impl TrustedRange {
    pub unsafe fn InitReservation(this: *mut Self, requested: usize) -> bool {
        let page_allocator = GetPlatformPageAllocator();
        let kPageSize = NormalPage::kPageSize as usize;
        rt::check!(
            IsAligned_usize_usize(
                kPageSize,
                ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator)
            ),
            V8_Fatal,
            c"IsAligned(kPageSize, page_allocator->AllocatePageSize())"
        );
        // We want the trusted range to be allocated above 4GB, for a few reasons:
        //   1. Certain (sandbox) bugs allow access to (only) the first 4GB of the
        //      address space, so we don't want sensitive objects to live there.
        //   2. When pointers to trusted objects have the upper 32 bits cleared, they
        //      may look like compressed pointers to some code in V8. For example, the
        //      stack spill slot visiting logic (VisitSpillSlot in frames.cc)
        //      currently assumes that when the top 32-bits are zero, then it's
        //      dealing with a compressed pointer and will attempt to decompress them
        //      with the main cage base, which in this case would break.
        //
        // To achieve this, we simply require 4GB alignment of the allocation and
        // assume that we can never map the zeroth page.
        let base_alignment: usize = 4 * GB as usize;
        let requested_start_hint = RoundDown_usize(
            ((**(page_allocator as *const *const PageAllocator_vtable)).GetRandomMmapAddr)(page_allocator) as usize,
            base_alignment as isize,
        );
        let mut params = rt::room!(VirtualMemoryCage_ReservationParams);
        params.page_allocator = page_allocator;
        params.reservation_size = requested;
        params.page_size = kPageSize;
        params.base_alignment = base_alignment;
        params.requested_start_hint = requested_start_hint;
        params.permissions = PageAllocator::kNoAccess;
        params.page_initialization_mode = page_initialization_mode::kAllocatedPagesCanBeUninitialized;
        params.page_freeing_mode = page_freeing_mode::kMakeInaccessible;
        let success =
            VirtualMemoryCage::InitReservation(this as *mut VirtualMemoryCage, &raw const params, AddressRegion::new());
        if success {
            // Reserve the null page to mitigate (compressed) nullptr dereference bugs.
            //
            // We typically use Smi::zero()/nullptr for protected pointer fields
            // (compressed pointers in trusted space) if the field is empty.
            // As such, we can have the equivalent of nullptr deref bugs if either some
            // code doesn't handle empty fields or if objects aren't correctly
            // initialized and fields are left empty. To mitigate these, we make the
            // first pages of trusted space inaccessible so that any access is
            // guaranteed to crash safely.
            let mut guard_region_size = (1 * MB) as usize;
            guard_region_size = guard_region_size.max(kContiguousReadOnlyReservationSize);
            rt::check!(
                BoundedPageAllocator::AllocatePagesAt(
                    (*this).base.page_allocator_.op_arrow(),
                    VirtualMemoryCage::base(this as *const VirtualMemoryCage),
                    guard_region_size,
                    PageAllocator::kNoAccess
                ),
                V8_Fatal,
                c"page_allocator_->AllocatePagesAt(base(), guard_region_size, PageAllocator::kNoAccess)"
            );
        }
        success
    }
}

/// When the sandbox is enabled, the heap's trusted spaces are located outside
/// of the sandbox so that an attacker cannot corrupt their contents. This
/// special virtual memory cage hosts them. It also acts as a pointer
/// compression cage inside of which compressed pointers can be used to
/// reference objects. We have one trusted range per isolate group.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedRange {
    pub base: VirtualMemoryCage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedRange_vtable {
    pub destroy: unsafe fn(*mut TrustedRange),
    pub delete: unsafe fn(*mut TrustedRange),
}

pub static TrustedRange_VTABLE: rt::Const<(rt::VTable<TrustedRange_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrustedRange_vtable {
        destroy: TrustedRange::dtor,
        delete: |p0| unsafe {
            TrustedRange::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TrustedRange {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VirtualMemoryCage::ctor(this as *mut VirtualMemoryCage);
        (*this).base.vptr = &raw const TrustedRange_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VirtualMemoryCage::dtor(this as *mut VirtualMemoryCage); }
}
