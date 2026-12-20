// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/code-range.cc, src/heap/code-range.h

use crate::include::v8_internal::{GB, MB, kNullAddress, kPtrComprCageBaseAlignment};
use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_u8_ptr_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__vector::vector::{vector_AddressRegion, vector_ElementOfImplCorpusType};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_usize_vector_usize};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, page_freeing_mode, page_initialization_mode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpGTImpl_usize_usize, CmpLEImpl_i32_i32,
    CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal,
};
use crate::src::base::macros::{IsAligned_usize_usize, RoundDown_usize, RoundUp_usize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{OS, os_memory_permission};
use crate::src::codegen::x64::constants_x64::kMaxPCRelativeCodeRangeInMB;
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::{kContiguousReadOnlyReservationSize, kMinimumCodeRangeSize, kReservedCodeRangePages};
use crate::src::copies::base::logging::CmpLEImpl_usize_i32;
use crate::src::copies::base::macros::{RoundDown_4294967296_usize, RoundUp_4294967296_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::utils::allocation::{
    GetPlatformPageAllocator, VirtualMemory, VirtualMemoryCage, VirtualMemoryCage_ReservationParams,
};
use crate::src::utils::utils::PrintF;

pub static GetCodeRangeAddressHint_object: rt::Global<LeakyObject<CodeRangeAddressHint, 48>> = rt::Global::zeroed();

pub static GetCodeRangeAddressHint_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetCodeRangeAddressHint() -> *mut CodeRangeAddressHint {
    if GetCodeRangeAddressHint_object_guard.begin() {
        LeakyObject::<CodeRangeAddressHint, 48>::base_ctor_233_0cf91(GetCodeRangeAddressHint_object.p());
        GetCodeRangeAddressHint_object_guard.end();
    }
    LeakyObject::<CodeRangeAddressHint, 48>::base_get_79fc9(GetCodeRangeAddressHint_object.p())
}

pub unsafe fn FunctionInStaticBinaryForAddressHint() {}

impl RedZones {
    /// Initializes the red zones with an underlying allocator.
    pub unsafe fn Initialize(this: *mut Self, allocator: *mut BoundedPageAllocator) { (*this).allocator_ = allocator; }

    /// Adds a `region` as red zone if it is contained (partially or full) in the
    /// region managed by the underlying allocator. The `region` must not be part
    /// of the red zone already. The allocator must still be able to allocate the
    /// region. Returns true if `region` was added as a red zone and false
    /// otherwise.
    pub unsafe fn TryAdd(this: *mut Self, region: AddressRegion) -> bool {
        if (*this).allocator_.is_null() {
            return false;
        }
        let allocator_region = AddressRegion::new_usize(
            BoundedPageAllocator::begin((*this).allocator_),
            BoundedPageAllocator::size((*this).allocator_),
        );
        let overlap = allocator_region.GetOverlap(region);
        if overlap.size() == 0 {
            return false;
        }
        // The region passed in here already needs to be sufficiently aligned to the
        // allocator.
        let _cmp =
            CmpEQImpl_i32_usize(0, rt::rem(overlap.size(), BoundedPageAllocator::AllocatePageSize((*this).allocator_)));
        rt::check!(_cmp, V8_Fatal, c"0 == overlap.size() % allocator_->AllocatePageSize()");
        vector_AddressRegion::__Cr_emplace_back_T_1091_2584d(&raw mut (*this).red_zones_, overlap);
        // TODO(429538831): Once better understood, turn this into a regular
        // OOM.
        rt::check!(
            BoundedPageAllocator::AllocatePagesAt(
                (*this).allocator_,
                overlap.begin(),
                overlap.size(),
                PageAllocator::kNoAccess
            ),
            V8_Fatal,
            c"allocator_->AllocatePagesAt(overlap.begin(), overlap.size(), PageAllocator::kNoAccess)"
        );
        true
    }

    /// Removes a `needle` from the red zones if it is contained (partially or
    /// full) in the existing red zones. Returns true if `needle` was removed from
    /// the existing red zones, and false otherwise.
    pub unsafe fn TryRemove(this: *mut Self, needle: AddressRegion) -> bool {
        if (*this).allocator_.is_null() {
            return false;
        }
        let allocate_page_size: usize = BoundedPageAllocator::AllocatePageSize((*this).allocator_);
        let mut did_remove_region = false;
        let mut new_red_zones = vector_AddressRegion::new();
        let _new_red_zones = rt::guard(&raw mut new_red_zones);
        let mut it = vector_AddressRegion::begin(&raw mut (*this).red_zones_);
        while !__Cr_op_eq_T_T_bc68b::<AddressRegion>(it, vector_AddressRegion::end(&raw mut (*this).red_zones_)) {
            let red_zone_region = *it.op_deref();
            let overlap = red_zone_region.GetOverlap(needle);
            if overlap.size() == 0 {
                __wrap_iter::<*mut AddressRegion>::__Cr_op_inc_0be8d(&raw mut it);
                continue;
            }
            // We have an overlap. We cannot partially free the red zone here but
            // have to return all of it and then conditonally re-add ranges
            // manually. This is necessary as we still want the non-removed parts to
            // be unavailable for allocation.
            let _cmp = CmpEQImpl_i32_usize(0, rt::rem(overlap.size(), allocate_page_size));
            rt::check!(_cmp, V8_Fatal, c"0 == overlap.size() % allocate_page_size");
            BoundedPageAllocator::FreePages(
                (*this).allocator_,
                red_zone_region.begin() as *mut rt::c_void,
                red_zone_region.size(),
            );
            it = vector_AddressRegion::__Cr_erase_T_95407(
                &raw mut (*this).red_zones_,
                __wrap_iter::<*const AddressRegion>::new_T_56(it),
            );
            did_remove_region = true;
            // If the overlap was the whole region, we just need to remove the entry and
            // we are done.
            if overlap.size() == red_zone_region.size() {
                continue;
            }
            let add_new_red_zone =
                RedZones_TryRemove_Lambda { this_: this, new_red_zones: &raw mut new_red_zones, allocate_page_size };
            if red_zone_region.begin() != overlap.begin() {
                let _cmp = CmpGTImpl_usize_usize(overlap.begin(), red_zone_region.begin());
                rt::check!(_cmp, V8_Fatal, c"overlap.begin() > red_zone_region.begin()");
                RedZones_TryRemove_Lambda::call(
                    &raw const add_new_red_zone,
                    red_zone_region.begin(),
                    overlap.begin().wrapping_sub(red_zone_region.begin()),
                );
            }
            if red_zone_region.end() != overlap.end() {
                let _cmp = CmpLTImpl_usize_usize(overlap.end(), red_zone_region.end());
                rt::check!(_cmp, V8_Fatal, c"overlap.end() < red_zone_region.end()");
                RedZones_TryRemove_Lambda::call(
                    &raw const add_new_red_zone,
                    overlap.end(),
                    red_zone_region.end().wrapping_sub(overlap.end()),
                );
            }
        }
        // Add the new red zones.
        vector_AddressRegion::__Cr_insert_T_T_T_542_c4e87(
            &raw mut (*this).red_zones_,
            __wrap_iter::<*const AddressRegion>::new_T_56(vector_AddressRegion::end(&raw mut (*this).red_zones_)),
            vector_AddressRegion::begin(&raw mut new_red_zones),
            vector_AddressRegion::end(&raw mut new_red_zones),
        );
        did_remove_region
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZones_TryRemove_Lambda {
    pub this_: *mut RedZones,
    pub new_red_zones: *mut vector_AddressRegion,
    pub allocate_page_size: usize,
}

impl RedZones_TryRemove_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, red_zone_begin: usize, red_zone_size: usize) {
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(red_zone_size, (*this).allocate_page_size));
        rt::check!(_cmp, V8_Fatal, c"0 == red_zone_size % allocate_page_size");
        rt::check!(
            BoundedPageAllocator::AllocatePagesAt(
                (*(*this).this_).allocator_,
                red_zone_begin,
                red_zone_size,
                PageAllocator::kNoAccess
            ),
            V8_Fatal,
            c"allocator_->AllocatePagesAt(red_zone_begin, red_zone_size, PageAllocator::kNoAccess)"
        );
        vector_AddressRegion::emplace_back_usize_ref_usize_ref((*this).new_red_zones, red_zone_begin, red_zone_size);
    }
}

impl CodeRangeAddressHint {
    pub unsafe fn GetAddressHint(this: *mut Self, code_range_size: usize, allocate_page_size: usize) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let it = unordered_map_usize_vector_usize::__Cr_find_usize_ref_d1561(
            &raw mut (*this).recently_freed_,
            &raw const code_range_size,
        );
        // No recently freed region has been found, try to provide a hint for placing
        // a code region.
        if __Cr_op_eq_T_T_95895::<usize, vector_ElementOfImplCorpusType>(
            it,
            unordered_map_usize_vector_usize::end(&raw mut (*this).recently_freed_),
        ) || vector_ElementOfImplCorpusType::empty(&raw const (*it.op_arrow()).second)
        {
            return RoundUp_usize(
                rt::fn_address(FunctionInStaticBinaryForAddressHint as unsafe fn()),
                allocate_page_size as isize,
            );
        }
        let result = *vector_ElementOfImplCorpusType::back(&raw mut (*it.op_arrow()).second);
        rt::check!(
            IsAligned_usize_usize(result, allocate_page_size),
            V8_Fatal,
            c"IsAligned(result, allocate_page_size)"
        );
        vector_ElementOfImplCorpusType::__Cr_pop_back_a6347(&raw mut (*it.op_arrow()).second);
        result
    }

    pub unsafe fn NotifyFreedCodeRange(this: *mut Self, code_range_start: usize, code_range_size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
            unordered_map_usize_vector_usize::__Cr_op_index_usize_ref_9143f(
                &raw mut (*this).recently_freed_,
                &raw const code_range_size,
            ),
            code_range_start,
        );
    }
}

impl CodeRange {
    pub unsafe fn dtor(this: *mut Self) {
        Self::Free(this);
        RedZones::dtor(&raw mut (*this).red_zones_);
        Mutex::dtor(&raw mut (*this).remap_embedded_builtins_mutex_);
        VirtualMemoryCage::dtor(this as *mut VirtualMemoryCage);
    }

    /// Returns the size of the initial area of a code range, which is marked
    /// writable and reserved to contain unwind information.
    pub unsafe fn GetWritableReservedAreaSize() -> usize {
        kReservedCodeRangePages.wrapping_mul(MemoryAllocator::GetCommitPageSize() as usize)
    }

    /// Initialize the address space reservation for the code range. The immutable
    /// flag specifies if the reservation will live until the end of the process
    /// and can be sealed.
    pub unsafe fn InitReservation(
        this: *mut Self,
        mut page_allocator: *mut PageAllocator,
        mut requested: usize,
        immutable: bool,
    ) -> bool {
        page_allocator = GetPlatformPageAllocator();
        if requested <= kMinimumCodeRangeSize {
            requested = kMinimumCodeRangeSize;
        }
        let kPageSize = NormalPage::kPageSize as usize;
        let allocate_page_size: usize =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator);
        rt::check!(
            IsAligned_usize_usize(kPageSize, allocate_page_size),
            V8_Fatal,
            c"IsAligned(kPageSize, allocate_page_size)"
        );
        let mut params = rt::room!(VirtualMemoryCage_ReservationParams);
        params.page_allocator = page_allocator;
        params.reservation_size = requested;
        params.base_alignment = VirtualMemoryCage_ReservationParams::kAnyBaseAlignment;
        params.page_size = kPageSize;
        if (*v8_flags.p()).jitless.to_bool() {
            params.permissions = PageAllocator::kNoAccess;
            params.page_initialization_mode = page_initialization_mode::kAllocatedPagesCanBeUninitialized;
            params.page_freeing_mode = page_freeing_mode::kMakeInaccessible;
        } else {
            params.permissions = PageAllocator::kNoAccessWillJitLater;
            params.page_initialization_mode = page_initialization_mode::kRecommitOnly;
            params.page_freeing_mode = page_freeing_mode::kDiscard;
        }
        let kRadiusInMB: usize = if kMaxPCRelativeCodeRangeInMB > 1024 { kMaxPCRelativeCodeRangeInMB } else { 4096 };
        let preferred_region = Self::GetPreferredRegion(kRadiusInMB, kPageSize);
        if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
            PrintF(
                c"=== Preferred region: [%p, %p)\n".as_ptr(),
                rt::va!(preferred_region.begin() as *mut rt::c_void, preferred_region.end() as *mut rt::c_void),
            );
        }
        // For configurations with enabled pointer compression and shared external
        // code range we can afford trying harder to allocate code range near .text
        // section.
        let kShouldTryHarder = (*v8_flags.p()).better_code_range_allocation.to_bool();
        if kShouldTryHarder {
            // TODO(v8:11880): consider using base::OS::GetFirstFreeMemoryRangeWithin()
            // to avoid attempts that's going to fail anyway.

            rt::local!(candidate_cage, VirtualMemoryCage);
            VirtualMemoryCage::ctor(candidate_cage);
            let _candidate_cage = rt::guard(candidate_cage);
            // Try to allocate code range at the end of preferred region, by going
            // towards the start in steps.
            let kAllocationTries: i32 = 16;
            params.requested_start_hint =
                RoundDown_usize(preferred_region.end().wrapping_sub(requested), kPageSize as isize);
            let step = RoundDown_usize(preferred_region.size() / kAllocationTries as usize, kPageSize as isize);
            for i in 0..kAllocationTries {
                if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
                    PrintF(
                        c"=== Attempt #%d, hint=%p\n".as_ptr(),
                        rt::va!(i, params.requested_start_hint as *mut rt::c_void),
                    );
                }
                if VirtualMemoryCage::InitReservation(candidate_cage, &raw const params, AddressRegion::new()) {
                    if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
                        PrintF(
                            c"=== Attempt #%d (%p): [%p, %p)\n".as_ptr(),
                            rt::va!(
                                i,
                                params.requested_start_hint as *mut rt::c_void,
                                VirtualMemoryCage::region(candidate_cage).begin() as *mut rt::c_void,
                                VirtualMemoryCage::region(candidate_cage).end() as *mut rt::c_void
                            ),
                        );
                    }
                    // Allocation succeeded, check if it's in the preferred range.
                    if preferred_region.contains_AddressRegion(VirtualMemoryCage::region(candidate_cage)) {
                        break;
                    }
                    // This allocation is not the one we are searhing for.
                    VirtualMemoryCage::Free(candidate_cage);
                }
                if step == 0 {
                    break;
                }
                params.requested_start_hint = params.requested_start_hint.wrapping_sub(step);
            }
            if VirtualMemoryCage::IsReserved(candidate_cage) {
                VirtualMemoryCage::op_assign(this as *mut VirtualMemoryCage, candidate_cage);
            }
        }
        if !VirtualMemoryCage::IsReserved(this as *const VirtualMemoryCage) {
            let the_hint =
                CodeRangeAddressHint::GetAddressHint(GetCodeRangeAddressHint(), requested, allocate_page_size);
            // Last resort, use whatever region we could get with minimum constraints.
            params.requested_start_hint = the_hint;
            if !VirtualMemoryCage::InitReservation(
                this as *mut VirtualMemoryCage,
                &raw const params,
                AddressRegion::new(),
            ) {
                params.requested_start_hint = kNullAddress;
                if !VirtualMemoryCage::InitReservation(
                    this as *mut VirtualMemoryCage,
                    &raw const params,
                    AddressRegion::new(),
                ) {
                    return false;
                }
            }
            if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
                PrintF(
                    c"=== Fallback attempt, hint=%p: [%p, %p)\n".as_ptr(),
                    rt::va!(
                        params.requested_start_hint as *mut rt::c_void,
                        VirtualMemoryCage::region(this as *const VirtualMemoryCage).begin() as *mut rt::c_void,
                        VirtualMemoryCage::region(this as *const VirtualMemoryCage).end() as *mut rt::c_void
                    ),
                );
            }
        }
        if (*v8_flags.p()).abort_on_far_code_range.to_bool()
            && !preferred_region.contains_AddressRegion(VirtualMemoryCage::region(this as *const VirtualMemoryCage))
        {
            // We didn't manage to allocate the code range close enough.
            rt::fatal!(V8_Fatal, c"Failed to allocate code range close to the .text section");
        }
        // On some platforms, specifically Win64, we need to reserve some pages at
        // the beginning of an executable space. See
        //   https://cs.chromium.org/chromium/src/components/crash/content/
        //     app/crashpad_win.cc?rcl=fd680447881449fba2edcf0589320e7253719212&l=204
        // for details.
        let required_writable_area_size = Self::GetWritableReservedAreaSize();
        // The size of the area that might have been excluded from the area
        // allocatable by the BoundedPageAllocator.
        let mut excluded_allocatable_area_size: usize = 0;
        if required_writable_area_size > 0 {
            let _cmp = CmpLEImpl_usize_usize(required_writable_area_size, kPageSize);
            rt::check!(_cmp, V8_Fatal, c"required_writable_area_size <= kPageSize");
            // If the start of the reservation is not kPageSize-aligned then
            // there's a non-allocatable region before the area controlled by
            // the BoundedPageAllocator. Use it if it's big enough.
            let non_allocatable_size = BoundedPageAllocator::begin((*this).base.page_allocator_.op_arrow())
                .wrapping_sub(VirtualMemoryCage::base(this as *const VirtualMemoryCage));
            if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
                PrintF(
                    c"=== non-allocatable region: [%p, %p)\n".as_ptr(),
                    rt::va!(
                        VirtualMemoryCage::base(this as *const VirtualMemoryCage) as *mut rt::c_void,
                        VirtualMemoryCage::base(this as *const VirtualMemoryCage).wrapping_add(non_allocatable_size)
                            as *mut rt::c_void
                    ),
                );
            }
            // Exclude the first page from allocatable pages if the required writable
            // area doesn't fit into the non-allocatable area.
            if non_allocatable_size < required_writable_area_size {
                if (*v8_flags.p()).trace_code_range_allocation.to_bool() {
                    PrintF(c"=== Exclude the first page from allocatable area\n".as_ptr(), rt::va!());
                }
                excluded_allocatable_area_size = kPageSize;
                rt::check!(BoundedPageAllocator::AllocatePagesAt((*this).base.page_allocator_.op_arrow(), BoundedPageAllocator::begin((*this).base.page_allocator_.op_arrow()), excluded_allocatable_area_size, PageAllocator::kNoAccess), V8_Fatal, c"page_allocator_->AllocatePagesAt(page_allocator_->begin(), excluded_allocatable_area_size, PageAllocator::kNoAccess)");
            }
            // Commit required amount of writable memory.
            if !VirtualMemory::SetPermissions(
                VirtualMemoryCage::reservation(this as *mut VirtualMemoryCage),
                VirtualMemoryCage::base(this as *const VirtualMemoryCage),
                required_writable_area_size,
                PageAllocator::kReadWrite,
            ) {
                return false;
            }
        }
        RedZones::Initialize(&raw mut (*this).red_zones_, (*this).base.page_allocator_.get());
        // Contiguous RO space supports checking for RO space objects via raw
        // compressed addresses. In case the code range crosses a
        // `kPtrComprCageBaseAlignment` (4GiB) boundary we need to add a
        // corresponding red zone to the code range so that no compressed
        // code pointers look like RO-space.
        //
        // Cases:
        // - CR: code range
        // - RZ: red zone aligned at 4G of size kContiguousReadOnlyReservationSize
        //                       |--------- CR ---------|
        //                |--- RZ ---|
        //                             |--- RZ ---|
        //                                           |--- RZ ---|

        // The checks below only work when the code range is not fully contained
        // within the aligned region.
        let _cmp = CmpGEImpl_usize_usize(
            VirtualMemoryCage::size(this as *const VirtualMemoryCage),
            kContiguousReadOnlyReservationSize,
        );
        rt::check!(_cmp, V8_Fatal, c"size() >= kContiguousReadOnlyReservationSize");
        // Read-only red zone addresses repeat every kPtrComprCageBaseAlignment
        // (4GiB), but there's at most one red zone region that overlaps with the
        // code range. The code below can deal with multiple overlaps though.
        let _cmp = CmpGEImpl_usize_usize(
            kPtrComprCageBaseAlignment - kContiguousReadOnlyReservationSize,
            VirtualMemoryCage::size(this as *const VirtualMemoryCage),
        );
        rt::check!(_cmp, V8_Fatal, c"kPtrComprCageBaseAlignment - kContiguousReadOnlyReservationSize >= size()");
        // To keep it simple and avoid computing various cases, we just loop over
        // with a window of kPtrComprCageBaseAlignment-aligned possible starts and
        // commit those that are contained in the code range.
        // We add excluded_allocatable_area_size as that area is generally already
        // reserved at the beginning of the code range.
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(excluded_allocatable_area_size, allocate_page_size));
        rt::check!(_cmp, V8_Fatal, c"0 == excluded_allocatable_area_size % allocate_page_size");
        let _cmp = CmpEQImpl_i32_usize(0, rt::rem(kContiguousReadOnlyReservationSize, allocate_page_size));
        rt::check!(_cmp, V8_Fatal, c"0 == kContiguousReadOnlyReservationSize % allocate_page_size");
        let allocatable_begin = BoundedPageAllocator::begin((*this).base.page_allocator_.op_arrow())
            .wrapping_add(excluded_allocatable_area_size);
        let allocatable_end = BoundedPageAllocator::begin((*this).base.page_allocator_.op_arrow())
            .wrapping_add(BoundedPageAllocator::size((*this).base.page_allocator_.op_arrow()));
        let window_begin = RoundDown_4294967296_usize(allocatable_begin);
        let window_end = RoundUp_4294967296_usize(allocatable_end);
        let mut number_of_red_zones: i32 = 0;
        let mut current = window_begin;
        while current <= window_end {
            let red_zone_start = current.max(allocatable_begin);
            let red_zone_end = current.wrapping_add(kContiguousReadOnlyReservationSize).min(allocatable_end);
            if red_zone_start < red_zone_end {
                number_of_red_zones = number_of_red_zones.wrapping_add(1);
                let red_zone_size = red_zone_end.wrapping_sub(red_zone_start);
                // Sanity check until bug is resolved.
                let _cmp =
                    CmpLTImpl_usize_usize(red_zone_size, VirtualMemoryCage::size(this as *const VirtualMemoryCage));
                rt::check!(_cmp, V8_Fatal, c"red_zone_size < size()");
                let _cmp =
                    CmpGEImpl_usize_usize(red_zone_start, VirtualMemoryCage::base(this as *const VirtualMemoryCage));
                rt::check!(_cmp, V8_Fatal, c"red_zone_start >= base()");
                let _cmp = CmpLEImpl_usize_usize(
                    red_zone_end,
                    VirtualMemoryCage::base(this as *const VirtualMemoryCage)
                        .wrapping_add(VirtualMemoryCage::size(this as *const VirtualMemoryCage)),
                );
                rt::check!(_cmp, V8_Fatal, c"red_zone_end <= base() + size()");
                rt::check!(
                    RedZones::TryAdd(
                        &raw mut (*this).red_zones_,
                        AddressRegion::new_usize(red_zone_start, red_zone_size)
                    ),
                    V8_Fatal,
                    c"red_zones_.TryAdd( base::AddressRegion(red_zone_start, red_zone_size))"
                );
            }
            current = current.wrapping_add(kPtrComprCageBaseAlignment);
        }
        let _cmp = CmpLEImpl_usize_i32(RedZones::num_red_zones(&raw const (*this).red_zones_), 1);
        rt::check!(_cmp, V8_Fatal, c"red_zones_.num_red_zones() <= 1");
        let _cmp = CmpLEImpl_i32_i32(number_of_red_zones, 1);
        rt::check!(_cmp, V8_Fatal, c"number_of_red_zones <= 1");
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        if params.page_initialization_mode == page_initialization_mode::kRecommitOnly {
            let base = BoundedPageAllocator::begin((*this).base.page_allocator_.op_arrow())
                .wrapping_add(excluded_allocatable_area_size) as *mut rt::c_void;
            let size = BoundedPageAllocator::size((*this).base.page_allocator_.op_arrow())
                .wrapping_sub(excluded_allocatable_area_size);
            if ThreadIsolation::Enabled() {
                if !ThreadIsolation::MakeExecutable(base as usize, size) {
                    return false;
                }
            } else if !((**(params.page_allocator as *const *const PageAllocator_vtable)).SetPermissions)(
                params.page_allocator,
                base,
                size,
                PageAllocator::kReadWriteExecute,
            ) {
                return false;
            }
            if !((**(params.page_allocator as *const *const PageAllocator_vtable)).DiscardSystemPages)(
                params.page_allocator,
                base,
                size,
            ) {
                return false;
            }
        }
        true
    }

    /// Preferred region for the code range is an intersection of the following
    /// regions:
    /// a) [builtins - kMaxPCRelativeDistance, builtins + kMaxPCRelativeDistance)
    /// b) [RoundDown(builtins, 4GB), RoundUp(builtins, 4GB)) in order to ensure
    /// Requirement (a) is there to avoid remaping of embedded builtins into
    /// the code for architectures where PC-relative jump/call distance is big
    /// enough.
    /// Requirement (b) is aiming at helping CPU branch predictors in general and
    /// in case V8_EXTERNAL_CODE_SPACE is enabled it ensures that
    /// ExternalCodeCompressionScheme works for all pointers in the code range.
    /// static
    pub unsafe fn GetPreferredRegion(radius_in_megabytes: usize, allocate_page_size: usize) -> AddressRegion {
        // Compute builtins location.
        let mut embedded_blob_code_start = Isolate::CurrentEmbeddedBlobCode() as usize;
        let embedded_blob_code_end: usize = if embedded_blob_code_start == kNullAddress {
            // When there's no embedded blob use address of a function from the binary
            // as an approximation.
            embedded_blob_code_start = rt::fn_address(FunctionInStaticBinaryForAddressHint as unsafe fn());
            embedded_blob_code_start.wrapping_add(1)
        } else {
            embedded_blob_code_start.wrapping_add(Isolate::CurrentEmbeddedBlobCodeSize() as usize)
        };
        // Fulfil requirement (a).
        let max_size: usize = usize::MAX;
        let radius = radius_in_megabytes.wrapping_mul(MB as usize);
        let mut region_start = RoundUp_usize(embedded_blob_code_end.wrapping_sub(radius), allocate_page_size as isize);
        if region_start > embedded_blob_code_end {
            // |region_start| underflowed.
            region_start = 0;
        }
        let mut region_end =
            RoundDown_usize(embedded_blob_code_start.wrapping_add(radius), allocate_page_size as isize);
        if region_end < embedded_blob_code_start {
            // |region_end| overflowed.
            region_end = RoundDown_usize(max_size, allocate_page_size as isize);
        }
        // Fulfil requirement (b).
        let k4GB: usize = 4 * GB as usize;
        let four_gb_cage_start = RoundDown_usize(embedded_blob_code_start, k4GB as isize);
        let four_gb_cage_end = four_gb_cage_start.wrapping_add(k4GB);
        region_start = region_start.max(four_gb_cage_start);
        region_end = region_end.min(four_gb_cage_end);
        AddressRegion::new_usize(region_start, region_end.wrapping_sub(region_start))
    }

    pub unsafe fn Free(this: *mut Self) {
        // TODO(361480580): this DCHECK is temporarily disabled since we free the
        // global CodeRange in the PoolTest.
        // DCHECK(!immutable_);

        if VirtualMemoryCage::IsReserved(this as *const VirtualMemoryCage) {
            CodeRangeAddressHint::NotifyFreedCodeRange(
                GetCodeRangeAddressHint(),
                (*VirtualMemory::region(VirtualMemoryCage::reservation(this as *mut VirtualMemoryCage))).begin(),
                (*VirtualMemory::region(VirtualMemoryCage::reservation(this as *mut VirtualMemoryCage))).size(),
            );
            VirtualMemoryCage::Free(this as *mut VirtualMemoryCage);
        }
    }

    /// Remap and copy the embedded builtins into this CodeRange. This method is
    /// idempotent and only performs the copy once. This property is so that this
    /// method can be used uniformly regardless of whether there is a single global
    /// pointer address space or multiple pointer cages. Returns the address of
    /// the copy.
    ///
    /// The builtins code region will be freed with the code range at tear down.
    ///
    /// When ENABLE_SLOW_DCHECKS is on, the contents of the embedded_blob_code are
    /// compared against the already copied version.
    pub unsafe fn RemapEmbeddedBuiltins(
        this: *mut Self,
        isolate: *mut Isolate,
        embedded_blob_code: *const u8,
        embedded_blob_code_size: usize,
    ) -> *mut u8 {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).remap_embedded_builtins_mutex_));
        // Remap embedded builtins into the end of the address range controlled by
        // the BoundedPageAllocator.
        let code_region = AddressRegion::new_usize(
            BoundedPageAllocator::begin(VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage)),
            BoundedPageAllocator::size(VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage)),
        );
        let _cmp = CmpNEImpl_usize_usize(code_region.begin(), kNullAddress);
        rt::check!(_cmp, V8_Fatal, c"code_region.begin() != kNullAddress");
        rt::check!(!code_region.is_empty(), V8_Fatal, c"!code_region.is_empty()");
        let mut embedded_blob_code_copy = __atomic_base_u8_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).embedded_blob_code_copy_.base,
            memory_order_acquire,
        );
        if !embedded_blob_code_copy.is_null() {
            return embedded_blob_code_copy;
        }
        let this_1 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
        let allocate_page_size: usize = BoundedPageAllocator::AllocatePageSize(this_1);
        let allocate_code_size = RoundUp_usize(embedded_blob_code_size, allocate_page_size as isize);
        // Allocate the re-embedded code blob in such a way that it will be reachable
        // by PC-relative addressing from biggest possible region.  Start near the
        // end and step downward if the target is already occupied (e.g. by code
        // compiled before the blob was created, or by a red zone).
        let max_pc_relative_code_range = kMaxPCRelativeCodeRangeInMB * MB as usize;
        let mut blob_offset = max_pc_relative_code_range.min(code_region.size()).wrapping_sub(allocate_code_size);
        let mut blob_begin: usize = 0;
        loop {
            blob_begin = code_region.begin().wrapping_add(blob_offset);
            // TODO(429538831): This should be using AllocatePagesAt() which lacks
            // support for kRecommitOnly though.
            let this_2 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
            embedded_blob_code_copy = BoundedPageAllocator::AllocatePages(
                this_2,
                blob_begin as *mut rt::c_void,
                allocate_code_size,
                allocate_page_size,
                PageAllocator::kNoAccessWillJitLater,
            ) as *mut u8;
            if embedded_blob_code_copy == blob_begin as *mut u8 {
                break;
            }
            // The allocation didn't land at the requested address.  Free the
            // wrongly-placed allocation and try a lower address.
            if !embedded_blob_code_copy.is_null() {
                let this_3 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
                BoundedPageAllocator::FreePages(this_3, embedded_blob_code_copy as *mut rt::c_void, allocate_code_size);
                embedded_blob_code_copy = std::ptr::null_mut::<u8>();
            }
            if blob_offset < allocate_code_size {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"Can't allocate space for re-embedded builtins".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            blob_offset = blob_offset.wrapping_sub(allocate_code_size);
        }
        if code_region.size() > max_pc_relative_code_range {
            // The re-embedded code blob might not be reachable from the end part of
            // the code range, so ensure that code pages will never be allocated in
            // the "unreachable" area.
            let unreachable_start = (embedded_blob_code_copy as usize).wrapping_add(max_pc_relative_code_range);
            if code_region.contains(unreachable_start) {
                let unreachable_size = code_region.end().wrapping_sub(unreachable_start);
                RedZones::TryRemove(
                    &raw mut (*this).red_zones_,
                    AddressRegion::new_usize(unreachable_start, unreachable_size),
                );
                // TODO(429538831): This should be using AllocatePagesAt() which lacks
                // support for kRecommitOnly though.
                let this_4 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
                let result: *mut rt::c_void = BoundedPageAllocator::AllocatePages(
                    this_4,
                    unreachable_start as *mut rt::c_void,
                    unreachable_size,
                    allocate_page_size,
                    PageAllocator::kNoAccess,
                );
                let _cmp = CmpEQImpl_usize_usize(result as usize, unreachable_start);
                rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<Address>(result) == unreachable_start");
            }
        }
        // Clear the red zones to make them unusable.
        RedZones::Reset(&raw mut (*this).red_zones_);
        let this_5 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
        let commit_page_size: usize = BoundedPageAllocator::CommitPageSize(this_5);
        let code_size = RoundUp_usize(embedded_blob_code_size, commit_page_size as isize);
        // By default, the embedded builtins are not remapped, but copied. This
        // costs memory, since builtins become private dirty anonymous memory,
        // rather than shared, clean, file-backed memory for the embedded version.
        // If the OS supports it, we can remap the builtins *on top* of the space
        // allocated in the code range, making the "copy" shared, clean, file-backed
        // memory, and thus saving sizeof(builtins).
        //
        // Builtins should start at a page boundary, see
        // platform-embedded-file-writer-mac.cc. If it's not the case (e.g. if the
        // embedded builtins are not coming from the binary), fall back to copying.
        let mut source_is_remappable = IsAligned_usize_usize(embedded_blob_code as usize, commit_page_size);
        // On Linux, RemapPages is destructive unless the source is a
        // file-backed mapping, so only remap when the embedded blob is the one
        // embedded in the binary (and hence file-backed).
        source_is_remappable &= Isolate::CurrentEmbeddedBlobIsBinaryEmbedded();
        if source_is_remappable {
            let ok = OS::RemapPages(
                embedded_blob_code as *const rt::c_void,
                code_size,
                embedded_blob_code_copy as *mut rt::c_void,
                os_memory_permission::kReadExecute,
            );
            if ok {
                __atomic_base_u8_ptr_0::store(
                    &raw mut (*this).embedded_blob_code_copy_.base,
                    embedded_blob_code_copy,
                    memory_order_release,
                );
                return embedded_blob_code_copy;
            }
        }
        if ThreadIsolation::Enabled() {
            // iOS code pages are already RWX and don't need to be modified.

            let this_6 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
            if !BoundedPageAllocator::RecommitPages(
                this_6,
                embedded_blob_code_copy as *mut rt::c_void,
                code_size,
                PageAllocator::kReadWriteExecute,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"Re-embedded builtins: recommit pages".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(
                c"Enable write access to copy the blob code into the code range".as_ptr(),
            ));
            rt::memcpy(
                embedded_blob_code_copy as *mut rt::c_void,
                embedded_blob_code as *const rt::c_void,
                embedded_blob_code_size,
            );
        } else {
            let this_7 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
            if !BoundedPageAllocator::SetPermissions(
                this_7,
                embedded_blob_code_copy as *mut rt::c_void,
                code_size,
                PageAllocator::kReadWrite,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"Re-embedded builtins: set permissions".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
            rt::memcpy(
                embedded_blob_code_copy as *mut rt::c_void,
                embedded_blob_code as *const rt::c_void,
                embedded_blob_code_size,
            );
            let this_8 = VirtualMemoryCage::page_allocator(this as *const VirtualMemoryCage);
            if !BoundedPageAllocator::SetPermissions(
                this_8,
                embedded_blob_code_copy as *mut rt::c_void,
                code_size,
                PageAllocator::kReadExecute,
            ) {
                V8::FatalProcessOutOfMemory(
                    isolate,
                    c"Re-embedded builtins: set permissions".as_ptr(),
                    V8_kNoOOMDetails.p(),
                );
            }
        }
        __atomic_base_u8_ptr_0::store(
            &raw mut (*this).embedded_blob_code_copy_.base,
            embedded_blob_code_copy,
            memory_order_release,
        );
        embedded_blob_code_copy
    }
}

/// Set of address regions that are made unaivailable for the underlying
/// allocator by acquiring them from the provided allocator and making them
/// unavailable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZones {
    pub allocator_: *mut BoundedPageAllocator,
    pub red_zones_: vector_AddressRegion,
}

impl rt::Destroy for RedZones {
    #[inline(always)]
    unsafe fn destroy(this: *mut RedZones) { RedZones::dtor(this) }
}

impl RedZones {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_AddressRegion::__Cr_dtor_6810b(&raw mut (*this).red_zones_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { allocator_: std::ptr::null_mut::<BoundedPageAllocator>(), red_zones_: vector_AddressRegion::new() }
    }

    /// Clears the red zones and throws away the allocator without touching the
    /// actual memory. After invoking `Reset()` it's impossible to manage the
    /// underlying red zones any longer.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).allocator_ = std::ptr::null_mut::<BoundedPageAllocator>();
        vector_AddressRegion::__Cr_clear_b473f(&raw mut (*this).red_zones_);
    }

    #[inline]
    pub unsafe fn num_red_zones(this: *const Self) -> usize {
        vector_AddressRegion::size(&raw const (*this).red_zones_)
    }
}

/// The process-wide singleton that keeps track of code range regions with the
/// intention to reuse free code range regions as a workaround for CFG memory
/// leaks (see crbug.com/870054).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRangeAddressHint {
    pub mutex_: Mutex,
    /// A map from code range size to an array of recently freed code range
    /// addresses. There should be O(1) different code range sizes.
    /// The length of each array is limited by the peak number of code ranges,
    /// which should be also O(1).
    pub recently_freed_: unordered_map_usize_vector_usize,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CodeRangeAddressHint {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeRangeAddressHint) { CodeRangeAddressHint::dtor(this) }
}

impl CodeRangeAddressHint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).recently_freed_ = unordered_map_usize_vector_usize::new();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_vector_usize::__Cr_dtor_9c003(&raw mut (*this).recently_freed_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

/// A code range is a virtual memory cage that may contain executable code. It
/// has the following layout.
///
/// +---------+---------+-----------------  ~~~  -+
/// |   RW    |   ...   |     ...                 |
/// +---------+---------+------------------ ~~~  -+
/// ^                   ^
/// base                allocatable base
///
/// <------------------><------------------------->
///   non-allocatable       allocatable region
///   region
/// <-------->
///  reserved
/// <--------------------------------------------->
///                 CodeRange
///
/// The start of the reservation may include reserved page with read-write access
/// as required by some platforms (Win64) followed by an unmapped region which
/// make allocatable base MemoryChunk::kAlignment-aligned. The cage's page
/// allocator explicitly marks the optional reserved page as occupied, so it's
/// excluded from further allocations.
///
/// The following conditions hold:
/// 1) |reservation()->region()| == [base(), base() + size()[,
/// 2) |base| is OS page size aligned,
/// 3) |allocatable base| is MemoryChunk::kAlignment-aligned,
/// 4) non-allocatable region might be empty (if |base| == |allocatable base|),
/// 5) if optional RW pages are necessary and they don't fit into non-allocatable
///    region, then the first page is excluded from allocatable area.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRange {
    pub base: VirtualMemoryCage,
    /// Used when short builtin calls are enabled, where embedded builtins are
    /// copied into the CodeRange so calls can be nearer.
    pub embedded_blob_code_copy_: __Cr_atomic_d8969<*mut u8>,
    /// When sharing a CodeRange among Isolates, calls to RemapEmbeddedBuiltins may
    /// race during Isolate::Init.
    pub remap_embedded_builtins_mutex_: Mutex,
    /// Red zones that we should not allocate in.
    pub red_zones_: RedZones,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRange_vtable {
    pub destroy: unsafe fn(*mut CodeRange),
    pub delete: unsafe fn(*mut CodeRange),
}

pub static CodeRange_VTABLE: rt::Const<(rt::VTable<CodeRange_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeRange_vtable {
        destroy: CodeRange::dtor,
        delete: |p0| unsafe {
            CodeRange::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CodeRange {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        VirtualMemoryCage::ctor(this as *mut VirtualMemoryCage);
        (*this).base.vptr = &raw const CodeRange_VTABLE.0.0.slots as *const rt::Table;
        (*this).embedded_blob_code_copy_ = __Cr_atomic_d8969::<*mut u8>::new_T(std::ptr::null_mut::<u8>());
        Mutex::ctor(&raw mut (*this).remap_embedded_builtins_mutex_);
        (*this).red_zones_ = RedZones::new();
    }

    #[inline]
    pub unsafe fn embedded_blob_code_copy(this: *const Self) -> *mut u8 {
        // remap_embedded_builtins_mutex_ is designed to protect write contention to
        // embedded_blob_code_copy_. It is safe to be read without taking the
        // mutex. It is read to check if short builtins ought to be enabled because
        // a shared CodeRange has already remapped builtins and to find where the
        // instruction stream for a builtin is.
        //
        // For the first, this racing with an Isolate calling RemapEmbeddedBuiltins
        // may result in disabling short builtins, which is not a correctness issue.
        //
        // For the second, this racing with an Isolate calling RemapEmbeddedBuiltins
        // may result in an already running Isolate that did not have short builtins
        // enabled (due to max old generation size) to switch over to using remapped
        // builtins, which is also not a correctness issue as the remapped builtins
        // are byte-equivalent.
        //
        // Both these scenarios should be rare. The initial Isolate is usually
        // created by itself, i.e. without contention. Additionally, the first
        // Isolate usually remaps builtins on machines with enough memory, not
        // subsequent Isolates in the same process.
        __atomic_base_u8_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).embedded_blob_code_copy_.base,
            memory_order_acquire,
        )
    }
}
