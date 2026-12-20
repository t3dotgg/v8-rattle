// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/trusted-range.cc, src/heap/trusted-range.h

use crate::include::v8_internal::{GB, MB};
use crate::include::v8_platform::PageAllocatorPermission;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::logging::check;
use crate::src::base::macros::{is_aligned, round_down_usize};
use crate::src::common::globals::CONTIGUOUS_READ_ONLY_RESERVATION_SIZE;
use crate::src::heap::normal_page::NormalPage;
use crate::src::utils::allocation::{ReservationParams, VirtualMemoryCage, get_platform_page_allocator};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocator;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAXIMAL_TRUSTED_RANGE_SIZE};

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

impl TrustedRange {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VirtualMemoryCage::construct(this as *mut VirtualMemoryCage);
        (*this).base.vptr = rt::table!(TRUSTED_RANGE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualMemoryCage::destroy(this as *mut VirtualMemoryCage); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedRangeVtable {
    pub destroy: unsafe fn(*mut TrustedRange),
    pub delete: unsafe fn(*mut TrustedRange),
}

pub static TRUSTED_RANGE_VTABLE: rt::Const<(rt::VTable<TrustedRangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TrustedRangeVtable {
        destroy: TrustedRange::destroy,
        delete: |p0| unsafe {
            TrustedRange::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl TrustedRange {
    pub unsafe fn init_reservation(this: *mut Self, requested: usize) -> bool {
        rt::dcheck!(requested <= MAXIMAL_TRUSTED_RANGE_SIZE);
        // DCHECK_GE(requested, kMinimumTrustedRangeSize);
        let page_allocator = get_platform_page_allocator();
        let page_size = NormalPage::PAGE_SIZE as usize;
        check!(
            is_aligned(page_size, PageAllocator::allocate_page_size(page_allocator)),
            c"IsAligned(kPageSize, page_allocator->AllocatePageSize())"
        );
        // We want the trusted range to be allocated above 4GB, for a few reasons:
        //   1. Certain (sandbox) bugs allow access to (only) the first 4GB of the
        //      address space, so we don't want sensitive objects to live there.
        //   2. When pointers to trusted objects have the upper 32 bits cleared, they
        //      may look like compressed pointers to some code in V8. For example, the
        //      stack spill slot visiting logic (visit_spill_slot in frames.cc)
        //      currently assumes that when the top 32-bits are zero, then it's
        //      dealing with a compressed pointer and will attempt to decompress them
        //      with the main cage base, which in this case would break.
        //
        // To achieve this, we simply require 4GB alignment of the allocation and
        // assume that we can never map the zeroth page.
        let base_alignment: usize = 4 * GB as usize;
        let requested_start_hint =
            round_down_usize(PageAllocator::get_random_mmap_addr(page_allocator) as usize, base_alignment as isize);
        let mut params = rt::room!(ReservationParams);
        params.page_allocator = page_allocator;
        params.reservation_size = requested;
        params.page_size = page_size;
        params.base_alignment = base_alignment;
        params.requested_start_hint = requested_start_hint;
        params.permissions = PageAllocatorPermission::NoAccess;
        params.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
        params.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        let success = VirtualMemoryCage::init_reservation(
            this as *mut VirtualMemoryCage,
            &raw const params,
            AddressRegion::new(),
        );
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
            guard_region_size = guard_region_size.max(CONTIGUOUS_READ_ONLY_RESERVATION_SIZE);
            // DCHECK(is_aligned(guard_region_size, page_allocator->allocate_page_size()));
            check!(
                BoundedPageAllocator::allocate_pages_at(
                    (*this).base.page_allocator.arrow(),
                    VirtualMemoryCage::base(this as *const VirtualMemoryCage),
                    guard_region_size,
                    PageAllocatorPermission::NoAccess
                ),
                c"page_allocator_->AllocatePagesAt(base(), guard_region_size, PageAllocator::kNoAccess)"
            );
        }
        success
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/trusted_range.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
