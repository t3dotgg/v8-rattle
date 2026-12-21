// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/code-range.cc, src/heap/code-range.h

use std::ptr;
use crate::include::v8_internal::{GB, MB, NULL_ADDRESS, PTR_COMPR_CAGE_BASE_ALIGNMENT};
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::unordered_map::{UnorderedMapUsizeVectorUsize, eq};
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_ge, check_gt, check_le, check_lt, cmp_le_impl_lhs_i32, fatal, v8_fatal,
};
use crate::src::base::macros::{is_aligned, round_down_usize, round_up, round_up_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{MemoryPermission, OS};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::{
    CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, MINIMUM_CODE_RANGE_SIZE, RESERVED_CODE_RANGE_PAGES,
};
use crate::src::copies::base::macros::round_down_4294967296;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::normal_page::NormalPage;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::utils::allocation::{ReservationParams, VirtualMemoryCage, get_platform_page_allocator};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAXIMAL_CODE_RANGE_SIZE, src::common::globals::PLATFORM_REQUIRES_CODE_RANGE};

/// Set of address regions that are made unaivailable for the underlying
/// allocator by acquiring them from the provided allocator and making them
/// unavailable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedZones {
    pub allocator: Ptr<BoundedPageAllocator>,
    pub red_zones: vector<AddressRegion, allocator<AddressRegion>>,
}

impl RedZones {
    #[inline]
    pub unsafe fn destroy(&self) { self.red_zones.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { allocator: Ptr::null(), red_zones: vector::new() } }

    /// Clears the red zones and throws away the allocator without touching the
    /// actual memory. After invoking `Reset()` it's impossible to manage the
    /// underlying red zones any longer.
    #[inline]
    pub unsafe fn reset(&self) {
        self.m().allocator = Ptr::null();
        self.red_zones.clear();
    }

    #[inline]
    pub unsafe fn num_red_zones(&self) -> usize { self.red_zones.size() }
}

impl rt::Destroy for RedZones {
    #[inline(always)]
    unsafe fn destroy(this: *mut RedZones) { RedZones::destroy(&*this) }
}

/// The process-wide singleton that keeps track of code range regions with the
/// intention to reuse free code range regions as a workaround for CFG memory
/// leaks (see crbug.com/870054).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRangeAddressHint {
    pub mutex: Mutex,
    /// A map from code range size to an array of recently freed code range
    /// addresses. There should be O(1) different code range sizes.
    /// The length of each array is limited by the peak number of code ranges,
    /// which should be also O(1).
    pub recently_freed: UnorderedMapUsizeVectorUsize,
}

impl CodeRangeAddressHint {
    #[inline]
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().recently_freed = UnorderedMapUsizeVectorUsize::new();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.recently_freed.destroy();
        self.mutex.destroy();
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for CodeRangeAddressHint {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeRangeAddressHint) { CodeRangeAddressHint::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub embedded_blob_code_copy: AtomicPtr<Ptr<u8>>,
    /// When sharing a CodeRange among Isolates, calls to remap_embedded_builtins may
    /// race during Isolate::Init.
    pub remap_embedded_builtins_mutex: Mutex,
    /// Red zones that we should not allocate in.
    pub red_zones: RedZones,
}

rt::derives!(CodeRange, base: VirtualMemoryCage);

impl CodeRange {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct(&self) {
        VirtualMemoryCage::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CODE_RANGE_VTABLE));
        self.m().embedded_blob_code_copy = AtomicPtr::<Ptr<u8>>::from_value(Ptr::null());
        self.remap_embedded_builtins_mutex.construct();
        self.m().red_zones = RedZones::new();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CodeRangeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn embedded_blob_code_copy(&self) -> Ptr<u8> {
        // remap_embedded_builtins_mutex is designed to protect write contention to
        // embedded_blob_code_copy. It is safe to be read without taking the
        // mutex. It is read to check if short builtins ought to be enabled because
        // a shared CodeRange has already remapped builtins and to find where the
        // instruction stream for a builtin is.
        //
        // For the first, this racing with an Isolate calling remap_embedded_builtins
        // may result in disabling short builtins, which is not a correctness issue.
        //
        // For the second, this racing with an Isolate calling remap_embedded_builtins
        // may result in an already running Isolate that did not have short builtins
        // enabled (due to max old generation size) to switch over to using remapped
        // builtins, which is also not a correctness issue as the remapped builtins
        // are byte-equivalent.
        //
        // Both these scenarios should be rare. The initial Isolate is usually
        // created by itself, i.e. without contention. Additionally, the first
        // Isolate usually remaps builtins on machines with enough memory, not
        // subsequent Isolates in the same process.
        self.embedded_blob_code_copy.load(MEMORY_ORDER_ACQUIRE)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRangeVtable {
    pub destroy: unsafe fn(*mut CodeRange),
    pub delete: unsafe fn(*mut CodeRange),
}

pub static CODE_RANGE_VTABLE: rt::Const<(rt::VTable<CodeRangeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeRangeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

pub unsafe fn get_code_range_address_hint() -> Ptr<CodeRangeAddressHint> {
    if GET_CODE_RANGE_ADDRESS_HINT_OBJECT_GUARD.begin() {
        GET_CODE_RANGE_ADDRESS_HINT_OBJECT.p().construct_code_range_address_hint();
        GET_CODE_RANGE_ADDRESS_HINT_OBJECT_GUARD.end();
    }
    GET_CODE_RANGE_ADDRESS_HINT_OBJECT.p().get()
}

pub static GET_CODE_RANGE_ADDRESS_HINT_OBJECT: rt::Global<LeakyObject<CodeRangeAddressHint>> = rt::Global::zeroed();

pub static GET_CODE_RANGE_ADDRESS_HINT_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn function_in_static_binary_for_address_hint() {}

impl RedZones {
    /// Initializes the red zones with an underlying allocator.
    pub unsafe fn initialize(&self, allocator: Ptr<BoundedPageAllocator>) { self.m().allocator = allocator; }

    #[cfg(not(feature = "libv8.so"))]
    /// Adds a `region` as red zone if it is contained (partially or full) in the
    /// region managed by the underlying allocator. The `region` must not be part
    /// of the red zone already. The allocator must still be able to allocate the
    /// region. Returns true if `region` was added as a red zone and false
    /// otherwise.
    pub unsafe fn try_add(&self, region: AddressRegion) -> bool {
        if self.allocator.is_null() {
            return false;
        }
        let allocator_region = AddressRegion::with_address(self.allocator.begin(), self.allocator.size());
        let overlap = allocator_region.get_overlap(region);
        if overlap.size() == 0 {
            return false;
        }
        // The region passed in here already needs to be sufficiently aligned to the
        // allocator.
        check_eq_2!(
            0,
            rt::rem(overlap.size(), self.allocator.allocate_page_size()),
            c"0 == overlap.size() % allocator_->AllocatePageSize()"
        );
        self.red_zones.emplace_back_with_arg::<Ptr<AddressRegion>, _>(overlap);
        // TODO(429538831): Once better understood, turn this into a regular
        // OOM.
        check!(
            self.allocator.allocate_pages_at(overlap.begin(), overlap.size(), PageAllocatorPermission::NoAccess),
            c"allocator_->AllocatePagesAt(overlap.begin(), overlap.size(), PageAllocator::kNoAccess)"
        );
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Removes a `needle` from the red zones if it is contained (partially or
    /// full) in the existing red zones. Returns true if `needle` was removed from
    /// the existing red zones, and false otherwise.
    pub unsafe fn try_remove(&self, needle: AddressRegion) -> bool {
        if self.allocator.is_null() {
            return false;
        }
        let allocate_page_size = self.allocator.allocate_page_size();
        let mut did_remove_region = false;
        rt::scoped!(vector<AddressRegion, allocator<AddressRegion>>, new_red_zones = vector::<AddressRegion, allocator<AddressRegion>>::new());
        let mut it = self.red_zones.begin_mut();
        while !eq_wrap_iter(it, self.red_zones.end_mut()) {
            let red_zone_region = *it.deref();
            let overlap = red_zone_region.get_overlap(needle);
            if overlap.size() == 0 {
                it.inc();
                continue;
            }
            // We have an overlap. We cannot partially free the red zone here but
            // have to return all of it and then conditonally re-add ranges
            // manually. This is necessary as we still want the non-removed parts to
            // be unavailable for allocation.
            check_eq_2!(0, rt::rem(overlap.size(), allocate_page_size), c"0 == overlap.size() % allocate_page_size");
            self.allocator.free_pages(Ptr::new(red_zone_region.begin() as *mut rt::c_void), red_zone_region.size());
            it = self.red_zones.erase_ptr(__wrap_iter::from_ptr(it));
            did_remove_region = true;
            // If the overlap was the whole region, we just need to remove the entry and
            // we are done.
            if overlap.size() == red_zone_region.size() {
                continue;
            }
            let new_red_zones = new_red_zones.p();
            let add_new_red_zone = move |red_zone_begin: usize, red_zone_size: usize| {
                check_eq_2!(0, rt::rem(red_zone_size, allocate_page_size), c"0 == red_zone_size % allocate_page_size");
                check!(
                    self.allocator.allocate_pages_at(red_zone_begin, red_zone_size, PageAllocatorPermission::NoAccess),
                    c"allocator_->AllocatePagesAt(red_zone_begin, red_zone_size, PageAllocator::kNoAccess)"
                );
                new_red_zones.emplace_back_with_2_args_3(red_zone_begin, red_zone_size);
            };
            if red_zone_region.begin() != overlap.begin() {
                check_gt!(overlap.begin(), red_zone_region.begin(), c"overlap.begin() > red_zone_region.begin()");
                add_new_red_zone(red_zone_region.begin(), overlap.begin().wrapping_sub(red_zone_region.begin()));
            }
            if red_zone_region.end() != overlap.end() {
                check_lt!(overlap.end(), red_zone_region.end(), c"overlap.end() < red_zone_region.end()");
                add_new_red_zone(overlap.end(), red_zone_region.end().wrapping_sub(overlap.end()));
            }
        }
        // Add the new red zones.
        self.red_zones.insert_copy_with_last(
            __wrap_iter::from_ptr(self.red_zones.end_mut()),
            new_red_zones.begin_mut(),
            new_red_zones.end_mut(),
        );
        did_remove_region
    }
}

impl CodeRangeAddressHint {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_address_hint(&self, code_range_size: usize, allocate_page_size: usize) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.recently_freed.find_mut_3(code_range_size.p());
        // No recently freed region has been found, try to provide a hint for placing
        // a code region.
        if eq(it, self.recently_freed.end_mut()) || it.second.empty() {
            return round_up_usize(
                rt::fn_address(function_in_static_binary_for_address_hint as unsafe fn()),
                allocate_page_size as isize,
            );
        }
        let result = *it.second.back_mut();
        check!(is_aligned(result, allocate_page_size), c"IsAligned(result, allocate_page_size)");
        it.second.pop_back();
        result
    }

    pub unsafe fn notify_freed_code_range(&self, code_range_start: usize, code_range_size: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.recently_freed.index_copy(code_range_size.p()).push_back_copy_usize_2(code_range_start);
    }
}

impl CodeRange {
    pub unsafe fn destroy(&self) {
        self.free();
        self.red_zones.destroy();
        self.remap_embedded_builtins_mutex.destroy();
        VirtualMemoryCage::destroy(self);
    }

    /// Returns the size of the initial area of a code range, which is marked
    /// writable and reserved to contain unwind information.
    pub unsafe fn get_writable_reserved_area_size() -> usize {
        RESERVED_CODE_RANGE_PAGES * MemoryAllocator::get_commit_page_size() as usize
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Initialize the address space reservation for the code range. The immutable
    /// flag specifies if the reservation will live until the end of the process
    /// and can be sealed.
    pub unsafe fn init_reservation(
        &self,
        mut page_allocator: Ptr<PageAllocator>,
        mut requested: usize,
        immutable: bool,
    ) -> bool {
        rt::dcheck!(requested != 0);
        page_allocator = get_platform_page_allocator();
        if requested <= MINIMUM_CODE_RANGE_SIZE {
            requested = MINIMUM_CODE_RANGE_SIZE;
        }
        let page_size = NormalPage::PAGE_SIZE as usize;
        let allocate_page_size = page_allocator.allocate_page_size();
        check!(is_aligned(page_size, allocate_page_size), c"IsAligned(kPageSize, allocate_page_size)");
        rt::dcheck!(!PLATFORM_REQUIRES_CODE_RANGE || requested <= MAXIMAL_CODE_RANGE_SIZE);
        let mut params = rt::room!(ReservationParams);
        params.page_allocator = page_allocator;
        params.reservation_size = requested;
        params.base_alignment = ReservationParams::ANY_BASE_ALIGNMENT;
        params.page_size = page_size;
        if V8_FLAGS.jitless.to_value() {
            params.permissions = PageAllocatorPermission::NoAccess;
            params.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
            params.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        } else {
            params.permissions = PageAllocatorPermission::NoAccessWillJitLater;
            params.page_initialization_mode = PageInitializationMode::RecommitOnly;
            params.page_freeing_mode = PageFreeingMode::Discard;
        }
        let radius_in_mb: usize =
            if MAX_PC_RELATIVE_CODE_RANGE_IN_MB > 1024 { MAX_PC_RELATIVE_CODE_RANGE_IN_MB } else { 4096 };
        let preferred_region = Self::get_preferred_region(radius_in_mb, page_size);
        if V8_FLAGS.trace_code_range_allocation.to_value() {
            printf(
                c"=== Preferred region: [%p, %p)\n".p(),
                rt::va!(
                    Ptr::new(preferred_region.begin() as *mut rt::c_void),
                    Ptr::new(preferred_region.end() as *mut rt::c_void)
                ),
            );
        }
        // For configurations with enabled pointer compression and shared external
        // code range we can afford trying harder to allocate code range near .text
        // section.
        let should_try_harder = V8_FLAGS.better_code_range_allocation.to_value();
        if should_try_harder {
            // TODO(v8:11880): consider using base::OS::get_first_free_memory_range_within()
            // to avoid attempts that's going to fail anyway.

            rt::object!(candidate_cage = VirtualMemoryCage::construct());
            // Try to allocate code range at the end of preferred region, by going
            // towards the start in steps.
            let allocation_tries: i32 = 16;
            params.requested_start_hint =
                round_down_usize(preferred_region.end().wrapping_sub(requested), page_size as isize);
            let step = round_down_usize(preferred_region.size() / allocation_tries as usize, page_size as isize);
            for i in 0..allocation_tries {
                if V8_FLAGS.trace_code_range_allocation.to_value() {
                    printf(
                        c"=== Attempt #%d, hint=%p\n".p(),
                        rt::va!(i, Ptr::new(params.requested_start_hint as *mut rt::c_void)),
                    );
                }
                if candidate_cage.init_reservation(params.p(), AddressRegion::new()) {
                    if V8_FLAGS.trace_code_range_allocation.to_value() {
                        printf(
                            c"=== Attempt #%d (%p): [%p, %p)\n".p(),
                            rt::va!(
                                i,
                                Ptr::new(params.requested_start_hint as *mut rt::c_void),
                                Ptr::new(candidate_cage.region().begin() as *mut rt::c_void),
                                Ptr::new(candidate_cage.region().end() as *mut rt::c_void)
                            ),
                        );
                    }
                    // Allocation succeeded, check if it's in the preferred range.
                    if preferred_region.contains_address_region(candidate_cage.region()) {
                        break;
                    }
                    // This allocation is not the one we are searhing for.
                    candidate_cage.free();
                }
                if step == 0 {
                    break;
                }
                params.requested_start_hint = params.requested_start_hint.wrapping_sub(step);
            }
            if candidate_cage.is_reserved() {
                self.assign_move(candidate_cage);
            }
        }
        if !self.is_reserved() {
            let the_hint = get_code_range_address_hint().get_address_hint(requested, allocate_page_size);
            // Last resort, use whatever region we could get with minimum constraints.
            params.requested_start_hint = the_hint;
            if !VirtualMemoryCage::init_reservation(self, params.p(), AddressRegion::new()) {
                params.requested_start_hint = NULL_ADDRESS;
                if !VirtualMemoryCage::init_reservation(self, params.p(), AddressRegion::new()) {
                    return false;
                }
            }
            if V8_FLAGS.trace_code_range_allocation.to_value() {
                printf(
                    c"=== Fallback attempt, hint=%p: [%p, %p)\n".p(),
                    rt::va!(
                        Ptr::new(params.requested_start_hint as *mut rt::c_void),
                        Ptr::new(self.region().begin() as *mut rt::c_void),
                        Ptr::new(self.region().end() as *mut rt::c_void)
                    ),
                );
            }
        }
        if V8_FLAGS.abort_on_far_code_range.to_value() && !preferred_region.contains_address_region(self.region()) {
            // We didn't manage to allocate the code range close enough.
            fatal!(c"Failed to allocate code range close to the .text section");
        }
        // On some platforms, specifically Win64, we need to reserve some pages at
        // the beginning of an executable space. See
        //   https://cs.chromium.org/chromium/src/components/crash/content/
        //     app/crashpad_win.cc?rcl=fd680447881449fba2edcf0589320e7253719212&l=204
        // for details.
        let required_writable_area_size = Self::get_writable_reserved_area_size();
        // The size of the area that might have been excluded from the area
        // allocatable by the BoundedPageAllocator.
        let mut excluded_allocatable_area_size: usize = 0;
        if required_writable_area_size > 0 {
            check_le!(required_writable_area_size, page_size, c"required_writable_area_size <= kPageSize");
            // If the start of the reservation is not kPageSize-aligned then
            // there's a non-allocatable region before the area controlled by
            // the BoundedPageAllocator. Use it if it's big enough.
            let non_allocatable_size = self.page_allocator.begin().wrapping_sub(self.base());
            if V8_FLAGS.trace_code_range_allocation.to_value() {
                printf(
                    c"=== non-allocatable region: [%p, %p)\n".p(),
                    rt::va!(
                        Ptr::new(self.base() as *mut rt::c_void),
                        Ptr::new(self.base().wrapping_add(non_allocatable_size) as *mut rt::c_void)
                    ),
                );
            }
            // Exclude the first page from allocatable pages if the required writable
            // area doesn't fit into the non-allocatable area.
            if non_allocatable_size < required_writable_area_size {
                if V8_FLAGS.trace_code_range_allocation.to_value() {
                    printf(c"=== Exclude the first page from allocatable area\n".p(), rt::va!());
                }
                excluded_allocatable_area_size = page_size;
                check!(self.page_allocator.allocate_pages_at(self.page_allocator.begin(), excluded_allocatable_area_size, PageAllocatorPermission::NoAccess), c"page_allocator_->AllocatePagesAt(page_allocator_->begin(), excluded_allocatable_area_size, PageAllocator::kNoAccess)");
            }
            // Commit required amount of writable memory.
            if !self.reservation().set_permissions(
                self.base(),
                required_writable_area_size,
                PageAllocatorPermission::ReadWrite,
            ) {
                return false;
            }
        }
        self.red_zones.initialize(self.page_allocator.get());
        // Contiguous RO space supports checking for RO space objects via raw
        // compressed addresses. In case the code range crosses a
        // `PTR_COMPR_CAGE_BASE_ALIGNMENT` (4GiB) boundary we need to add a
        // corresponding red zone to the code range so that no compressed
        // code pointers look like RO-space.
        //
        // Cases:
        // - CR: code range
        // - RZ: red zone aligned at 4G of size CONTIGUOUS_READ_ONLY_RESERVATION_SIZE
        //                       |--------- CR ---------|
        //                |--- RZ ---|
        //                             |--- RZ ---|
        //                                           |--- RZ ---|

        // The checks below only work when the code range is not fully contained
        // within the aligned region.
        let _cmp = self.size() >= CONTIGUOUS_READ_ONLY_RESERVATION_SIZE;
        rt::check!(_cmp, v8_fatal, c"size() >= kContiguousReadOnlyReservationSize");
        // Read-only red zone addresses repeat every PTR_COMPR_CAGE_BASE_ALIGNMENT
        // (4GiB), but there's at most one red zone region that overlaps with the
        // code range. The code below can deal with multiple overlaps though.
        check_ge!(
            PTR_COMPR_CAGE_BASE_ALIGNMENT - CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
            self.size(),
            c"kPtrComprCageBaseAlignment - kContiguousReadOnlyReservationSize >= size()"
        );
        // To keep it simple and avoid computing various cases, we just loop over
        // with a window of kPtrComprCageBaseAlignment-aligned possible starts and
        // commit those that are contained in the code range.
        // We add excluded_allocatable_area_size as that area is generally already
        // reserved at the beginning of the code range.
        check_eq_2!(
            0,
            rt::rem(excluded_allocatable_area_size, allocate_page_size),
            c"0 == excluded_allocatable_area_size % allocate_page_size"
        );
        check_eq_2!(
            0,
            rt::rem(CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, allocate_page_size),
            c"0 == kContiguousReadOnlyReservationSize % allocate_page_size"
        );
        let allocatable_begin = self.page_allocator.begin().wrapping_add(excluded_allocatable_area_size);
        let allocatable_end = self.page_allocator.begin().wrapping_add(self.page_allocator.size());
        let window_begin = round_down_4294967296(allocatable_begin);
        let window_end = round_up::<4294967296>(allocatable_end);
        let mut number_of_red_zones: i32 = 0;
        let mut current = window_begin;
        while current <= window_end {
            let red_zone_start = current.max(allocatable_begin);
            let red_zone_end = current.wrapping_add(CONTIGUOUS_READ_ONLY_RESERVATION_SIZE).min(allocatable_end);
            if red_zone_start < red_zone_end {
                number_of_red_zones = number_of_red_zones.wrapping_add(1);
                let red_zone_size = red_zone_end.wrapping_sub(red_zone_start);
                // Sanity check until bug is resolved.
                check_lt!(red_zone_size, self.size(), c"red_zone_size < size()");
                check_ge!(red_zone_start, self.base(), c"red_zone_start >= base()");
                check_le!(red_zone_end, self.base().wrapping_add(self.size()), c"red_zone_end <= base() + size()");
                check!(
                    self.red_zones.try_add(AddressRegion::with_address(red_zone_start, red_zone_size)),
                    c"red_zones_.TryAdd( base::AddressRegion(red_zone_start, red_zone_size))"
                );
            }
            current = current.wrapping_add(PTR_COMPR_CAGE_BASE_ALIGNMENT);
        }
        let _cmp = cmp_le_impl_lhs_i32(self.red_zones.num_red_zones(), 1);
        rt::check!(_cmp, v8_fatal, c"red_zones_.num_red_zones() <= 1");
        check_le!(number_of_red_zones, 1, c"number_of_red_zones <= 1");
        // Don't pre-commit the code cage on Windows since it uses memory and it's not
        // required for recommit.
        // iOS cannot adjust page permissions for MAP_JIT'd pages, they are set as RWX
        // at the start.

        if matches!(params.page_initialization_mode, PageInitializationMode::RecommitOnly) {
            let base =
                Ptr::new(self.page_allocator.begin().wrapping_add(excluded_allocatable_area_size) as *mut rt::c_void);
            let size = self.page_allocator.size().wrapping_sub(excluded_allocatable_area_size);
            if ThreadIsolation::enabled() {
                if !ThreadIsolation::make_executable(base.raw() as usize, size) {
                    return false;
                }
            } else if !params.page_allocator.set_permissions(base, size, PageAllocatorPermission::ReadWriteExecute) {
                return false;
            }
            if !params.page_allocator.dyn_discard_system_pages(base, size) {
                return false;
            }
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Preferred region for the code range is an intersection of the following
    /// regions:
    /// a) [builtins - kMaxPCRelativeDistance, builtins + kMaxPCRelativeDistance)
    /// b) [RoundDown(builtins, 4GB), round_up(builtins, 4GB)) in order to ensure
    /// Requirement (a) is there to avoid remaping of embedded builtins into
    /// the code for architectures where PC-relative jump/call distance is big
    /// enough.
    /// Requirement (b) is aiming at helping CPU branch predictors in general and
    /// in case V8_EXTERNAL_CODE_SPACE is enabled it ensures that
    /// ExternalCodeCompressionScheme works for all pointers in the code range.
    pub unsafe fn get_preferred_region(radius_in_megabytes: usize, allocate_page_size: usize) -> AddressRegion {
        // Compute builtins location.
        let mut embedded_blob_code_start = Isolate::current_embedded_blob_code().raw() as usize;
        let embedded_blob_code_end: usize = if embedded_blob_code_start == NULL_ADDRESS {
            // When there's no embedded blob use address of a function from the binary
            // as an approximation.
            embedded_blob_code_start = rt::fn_address(function_in_static_binary_for_address_hint as unsafe fn());
            embedded_blob_code_start.wrapping_add(1)
        } else {
            embedded_blob_code_start.wrapping_add(Isolate::current_embedded_blob_code_size() as usize)
        };
        // Fulfil requirement (a).
        let max_size: usize = usize::MAX;
        let radius = radius_in_megabytes.wrapping_mul(MB as usize);
        let mut region_start = round_up_usize(embedded_blob_code_end.wrapping_sub(radius), allocate_page_size as isize);
        if region_start > embedded_blob_code_end {
            // |region_start| underflowed.
            region_start = 0;
        }
        let mut region_end =
            round_down_usize(embedded_blob_code_start.wrapping_add(radius), allocate_page_size as isize);
        if region_end < embedded_blob_code_start {
            // |region_end| overflowed.
            region_end = round_down_usize(max_size, allocate_page_size as isize);
        }
        // Fulfil requirement (b).
        let _4_gb: usize = 4 * GB as usize;
        let four_gb_cage_start = round_down_usize(embedded_blob_code_start, _4_gb as isize);
        let four_gb_cage_end = four_gb_cage_start.wrapping_add(_4_gb);
        region_start = region_start.max(four_gb_cage_start);
        region_end = region_end.min(four_gb_cage_end);
        AddressRegion::with_address(region_start, region_end.wrapping_sub(region_start))
    }

    pub unsafe fn free(&self) {
        // TODO(361480580): this DCHECK is temporarily disabled since we free the
        // global CodeRange in the PoolTest.
        // DCHECK(!immutable);

        if self.is_reserved() {
            get_code_range_address_hint()
                .notify_freed_code_range(self.reservation().region().begin(), self.reservation().region().size());
            VirtualMemoryCage::free(self);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn remap_embedded_builtins(
        &self,
        isolate: Ptr<Isolate>,
        embedded_blob_code: Ptr<u8>,
        embedded_blob_code_size: usize,
    ) -> Ptr<u8> {
        let _guard = rt::scoped(MutexGuard::new(self.remap_embedded_builtins_mutex.p()));
        // Remap embedded builtins into the end of the address range controlled by
        // the BoundedPageAllocator.
        let code_region = AddressRegion::with_address(self.page_allocator().begin(), self.page_allocator().size());
        let _cmp = code_region.begin() != NULL_ADDRESS;
        rt::check!(_cmp, v8_fatal, c"code_region.begin() != kNullAddress");
        check!(!code_region.is_empty(), c"!code_region.is_empty()");
        let mut embedded_blob_code_copy = self.embedded_blob_code_copy.load(MEMORY_ORDER_ACQUIRE);
        if !embedded_blob_code_copy.is_null() {
            rt::dcheck!(
                code_region.contains_with_size(embedded_blob_code_copy.raw() as usize, embedded_blob_code_size)
            );
            return embedded_blob_code_copy;
        }
        let allocate_page_size = self.page_allocator().allocate_page_size();
        let allocate_code_size = round_up_usize(embedded_blob_code_size, allocate_page_size as isize);
        // Allocate the re-embedded code blob in such a way that it will be reachable
        // by PC-relative addressing from biggest possible region.  Start near the
        // end and step downward if the target is already occupied (e.g. by code
        // compiled before the blob was created, or by a red zone).
        let max_pc_relative_code_range = MAX_PC_RELATIVE_CODE_RANGE_IN_MB * MB as usize;
        let mut blob_offset = max_pc_relative_code_range.min(code_region.size()).wrapping_sub(allocate_code_size);
        let mut blob_begin: usize = 0;
        loop {
            blob_begin = code_region.begin().wrapping_add(blob_offset);
            // TODO(429538831): This should be using allocate_pages_at() which lacks
            // support for RecommitOnly though.
            embedded_blob_code_copy = self
                .page_allocator()
                .allocate_pages(
                    Ptr::new(blob_begin as *mut rt::c_void),
                    allocate_code_size,
                    allocate_page_size,
                    PageAllocatorPermission::NoAccessWillJitLater,
                )
                .cast();
            if embedded_blob_code_copy == Ptr::new(blob_begin as *mut u8) {
                break;
            }
            // The allocation didn't land at the requested address.  Free the
            // wrongly-placed allocation and try a lower address.
            if !embedded_blob_code_copy.is_null() {
                self.page_allocator().free_pages(embedded_blob_code_copy.cast(), allocate_code_size);
                embedded_blob_code_copy = Ptr::null();
            }
            if blob_offset < allocate_code_size {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Can't allocate space for re-embedded builtins".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            blob_offset = blob_offset.wrapping_sub(allocate_code_size);
        }
        if code_region.size() > max_pc_relative_code_range {
            // The re-embedded code blob might not be reachable from the end part of
            // the code range, so ensure that code pages will never be allocated in
            // the "unreachable" area.
            let unreachable_start = (embedded_blob_code_copy.raw() as usize).wrapping_add(max_pc_relative_code_range);
            if code_region.contains(unreachable_start) {
                let unreachable_size = code_region.end().wrapping_sub(unreachable_start);
                self.red_zones.try_remove(AddressRegion::with_address(unreachable_start, unreachable_size));
                // TODO(429538831): This should be using allocate_pages_at() which lacks
                // support for RecommitOnly though.
                let result = self.page_allocator().allocate_pages(
                    Ptr::new(unreachable_start as *mut rt::c_void),
                    unreachable_size,
                    allocate_page_size,
                    PageAllocatorPermission::NoAccess,
                );
                check_eq!(
                    result.raw() as usize,
                    unreachable_start,
                    c"reinterpret_cast<Address>(result) == unreachable_start"
                );
            }
        }
        // Clear the red zones to make them unusable.
        self.red_zones.reset();
        let commit_page_size = self.page_allocator().commit_page_size();
        let code_size = round_up_usize(embedded_blob_code_size, commit_page_size as isize);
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
        let mut source_is_remappable = is_aligned(embedded_blob_code.raw() as usize, commit_page_size);
        // On Linux, remap_pages is destructive unless the source is a
        // file-backed mapping, so only remap when the embedded blob is the one
        // embedded in the binary (and hence file-backed).
        source_is_remappable &= Isolate::current_embedded_blob_is_binary_embedded();
        if source_is_remappable {
            let ok = OS::remap_pages(
                embedded_blob_code.cast(),
                code_size,
                embedded_blob_code_copy.cast(),
                MemoryPermission::ReadExecute,
            );
            if ok {
                self.embedded_blob_code_copy.store(embedded_blob_code_copy, MEMORY_ORDER_RELEASE);
                return embedded_blob_code_copy;
            }
        }
        if ThreadIsolation::enabled() {
            // iOS code pages are already RWX and don't need to be modified.

            if !self.page_allocator().recommit_pages(
                embedded_blob_code_copy.cast(),
                code_size,
                PageAllocatorPermission::ReadWriteExecute,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Re-embedded builtins: recommit pages".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _rwx_write_scope = rt::scoped(RwxMemoryWriteScope::new(
                c"Enable write access to copy the blob code into the code range".p(),
            ));
            rt::memcpy(
                embedded_blob_code_copy.cast::<rt::c_void>(),
                embedded_blob_code.cast::<rt::c_void>(),
                embedded_blob_code_size,
            );
        } else {
            if !self.page_allocator().set_permissions(
                embedded_blob_code_copy.cast(),
                code_size,
                PageAllocatorPermission::ReadWrite,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Re-embedded builtins: set permissions".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            rt::memcpy(
                embedded_blob_code_copy.cast::<rt::c_void>(),
                embedded_blob_code.cast::<rt::c_void>(),
                embedded_blob_code_size,
            );
            if !self.page_allocator().set_permissions(
                embedded_blob_code_copy.cast(),
                code_size,
                PageAllocatorPermission::ReadExecute,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"Re-embedded builtins: set permissions".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
        self.embedded_blob_code_copy.store(embedded_blob_code_copy, MEMORY_ORDER_RELEASE);
        embedded_blob_code_copy
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/code_range.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
