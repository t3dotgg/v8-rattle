// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mutable-page-inl.h, src/heap/mutable-page.cc, src/heap/mutable-page.h

use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicConcurrentSweepingState, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::src::base::flags;
use crate::src::base::atomic_utils::{AsAtomicImplCastHelperPtr, AsAtomicWord};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_implies, unreachable, v8_fatal};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{
    AccessMode, AllocationSpace, Executability, PageSize, is_any_large_space, is_any_new_space,
    is_any_writable_shared_space,
};
use crate::src::copies::base::flags::{bitand_memory_chunk_flag, bitor};
use crate::src::copies::base::logging::cmp_eq_impl_lhs_memory_chunk_flag;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::{memory_chunk, remembered_set};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::BasicSlotSet;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FIRST_CATEGORY, FreeList, FreeListCategory};
use crate::src::heap::heap::Heap;
use crate::src::heap::list::ListNode;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag, bitnot};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{PossiblyEmptyBuckets, SlotSet, TypedSlotSet};
use crate::src::heap::spaces::Space;
use crate::src::objects::casting::{AllowFromWithPage, sbx_cast_ptr};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::OBJECT_ALIGNMENT8_GB_HEAP, src::copies::base::macros::is_aligned_isize_isize,
    src::copies::base::macros::is_aligned_usize_isize,
};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MarkingMode {
    NoMarking,
    MinorMarking,
    MajorMarking,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RememberedSetType {
    OLD_TO_NEW,
    OLD_TO_NEW_BACKGROUND,
    OLD_TO_OLD,
    OLD_TO_SHARED,
    TRUSTED_TO_CODE,
    TRUSTED_TO_TRUSTED,
    TRUSTED_TO_SHARED_TRUSTED,
    SURVIVOR_TO_EXTERNAL_POINTER,
    NUMBER_OF_REMEMBERED_SET_TYPES,
}

impl RememberedSetType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NUMBER_OF_REMEMBERED_SET_TYPES as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// A mutable page that represents a memory region owned by a specific space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutablePage {
    pub base: BasePage,
    /// A single slot set for small pages (of size kPageSize) or an array of slot
    /// set for large pages. In the latter case the number of entries in the array
    /// is ceil(size() / kPageSize).
    pub slot_set: [Ptr<SlotSet>; RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as usize],
    /// A single slot set for small pages (of size kPageSize) or an array of slot
    /// set for large pages. In the latter case the number of entries in the array
    /// is ceil(size() / kPageSize).
    pub typed_slot_set: [Ptr<TypedSlotSet>; RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as usize],
    /// Used by the marker to keep track of the scanning progress in large objects
    /// that have a progress tracker and are scanned in increments and
    /// concurrently.
    pub marking_progress_tracker: MarkingProgressTracker,
    /// Count of bytes marked black on page. With sticky mark-bits, the counter
    /// represents the size of the old objects allocated on the page. This is
    /// handy, since this counter is then used when starting sweeping to set the
    /// approximate allocated size on the space (before it gets refined due to
    /// right/left-trimming or slack tracking).
    pub live_byte_count: atomic<isize, __atomic_base<isize>>,
    pub concurrent_sweeping: AtomicConcurrentSweepingState,
    pub list_node: ListNode<MutablePage>,
    pub categories: Ptr<FreeListCategory>,
    pub possibly_empty_buckets: PossiblyEmptyBuckets,
    /// This also serves as indicator for whether a page is large. See constructor.
    pub active_system_pages: unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>>,
    /// Counts overall allocated LAB size on the page since the last GC. Used
    /// only for new space pages.
    pub allocated_lab_size: usize,
    /// Counts the number of young gen GCs that a page survived in new space. This
    /// counter is reset to 0 whenever the page is empty.
    pub age_in_new_space: usize,
    pub old_to_new_pages_index: usize,
    pub trusted_main_thread_flags: Flags<MemoryChunkFlag, usize>,
    pub marking_bitmap: MarkingBitmap,
    // Possibly platform-dependent fields should go last. We depend on the marking
    // bitmap offset from generated code and assume that it's stable across 64-bit
    // platforms. In theory, there could be a difference between Linux and Android
    // in terms of Mutex size.
    pub mutex: Mutex,
    pub object_mutex: Mutex,
}

rt::derives!(MutablePage, base: BasePage);

impl MutablePage {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.object_mutex.destroy();
        self.mutex.destroy();
        self.active_system_pages.destroy_2();
        self.possibly_empty_buckets.destroy();
        BasePage::destroy(self);
    }
}

#[repr(i64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConcurrentSweepingState {
    /// The page state when sweeping is complete or sweeping must not be
    /// performed on that page. Sweeper threads that are done with their work
    /// will set this value and not touch the page anymore.
    Done,
    /// This page is ready for parallel sweeping.
    PendingSweeping,
    /// This page is ready for parallel promoted page.
    PendingIteration,
    /// This page is currently swept by a sweeper thread.
    InProgress,
}

impl MutablePage {
    #[inline]
    pub unsafe fn get_code_modification_permission() -> PageAllocatorPermission {
        if V8_FLAGS.jitless.to_value() {
            PageAllocatorPermission::ReadWrite
        } else {
            PageAllocatorPermission::ReadWriteExecute
        }
    }

    #[inline]
    pub unsafe fn is_only_old_or_major_marking_on(&self) -> bool { unreachable!() }

    #[inline]
    pub unsafe fn buckets_in_slot_set(&self) -> usize { BasicSlotSet::<4>::buckets_for_size(self.size()) }

    pub unsafe fn buckets_in_slot_set_raw(p0: *const Self) -> usize { (*p0).buckets_in_slot_set() }

    #[inline]
    pub unsafe fn mutex(&self) -> Ptr<Mutex> { self.mutex.p() }

    #[inline]
    pub unsafe fn object_mutex(&self) -> Ptr<Mutex> { self.object_mutex.p() }

    #[inline]
    pub unsafe fn set_concurrent_sweeping_state(&self, state: ConcurrentSweepingState) {
        self.concurrent_sweeping.assign(state);
    }

    #[inline]
    pub unsafe fn concurrent_sweeping_state(&self) -> ConcurrentSweepingState {
        AtomicBaseFalse::<ConcurrentSweepingState, __cxx_atomic_base_impl<ConcurrentSweepingState>>::load(
            &self.concurrent_sweeping,
            MEMORY_ORDER_SEQ_CST,
        )
    }

    #[inline]
    pub unsafe fn sweeping_done(&self) -> bool {
        matches!(
            AtomicBaseFalse::<ConcurrentSweepingState, __cxx_atomic_base_impl<ConcurrentSweepingState>>::to_value(
                &self.concurrent_sweeping
            ),
            ConcurrentSweepingState::Done
        )
    }

    #[inline]
    pub unsafe fn slot_set<const TYPE: u32>(&self) -> Ptr<SlotSet> {
        AsAtomicWord::acquire_load::<_, AsAtomicImplCastHelperPtr<Ptr<SlotSet>>>(self.slot_set[TYPE as usize].p())
    }

    #[inline]
    pub unsafe fn slot_set_non_atomic<const TYPE: u32>(&self) -> Ptr<SlotSet> { self.slot_set[TYPE as usize] }

    #[inline]
    pub unsafe fn typed_slot_set<const TYPE: u32>(&self) -> Ptr<TypedSlotSet> {
        AsAtomicWord::acquire_load::<_, AsAtomicImplCastHelperPtr<Ptr<TypedSlotSet>>>(
            self.typed_slot_set[TYPE as usize].p(),
        )
    }

    #[inline]
    pub unsafe fn typed_slot_set_non_atomic<const TYPE: u32>(&self) -> Ptr<TypedSlotSet> {
        self.typed_slot_set[TYPE as usize]
    }

    #[inline]
    pub unsafe fn extract_slot_set<const TYPE: u32>(&self) -> Ptr<SlotSet> {
        let slot_set = self.slot_set[TYPE as usize];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !slot_set.is_null() {
            self.m().slot_set[TYPE as usize] = Ptr::null();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn set_slot_set<const TYPE: u32>(&self, slot_set: Ptr<SlotSet>) {
        if AccessMode::NON_ATOMIC == AccessMode::ATOMIC {
            AsAtomicWord::release_store::<_, AsAtomicImplCastHelperPtr<Ptr<SlotSet>>>(
                self.slot_set[TYPE as usize].p(),
                slot_set,
            );
            return;
        }
        self.m().slot_set[TYPE as usize] = slot_set;
    }

    #[inline]
    pub unsafe fn extract_typed_slot_set(&self) -> Ptr<TypedSlotSet> {
        let typed_slot_set = self.typed_slot_set[RememberedSetType::OLD_TO_NEW as usize];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !typed_slot_set.is_null() {
            self.m().typed_slot_set[RememberedSetType::OLD_TO_NEW as usize] = Ptr::null();
        }
        typed_slot_set
    }

    #[inline]
    pub unsafe fn marking_progress_tracker(&self) -> Ptr<MarkingProgressTracker> { self.marking_progress_tracker.p() }

    #[inline]
    pub unsafe fn owner(&self) -> Ptr<Space> { BasePage::owner(self).cast() }

    #[inline]
    pub unsafe fn list_node(&self) -> Ptr<ListNode<Self>> { self.list_node.p() }

    #[inline]
    pub unsafe fn possibly_empty_buckets(&self) -> Ptr<PossiblyEmptyBuckets> { self.possibly_empty_buckets.p() }

    pub unsafe fn possibly_empty_buckets_raw(p0: *mut Self) -> *mut PossiblyEmptyBuckets {
        (*p0).possibly_empty_buckets().raw()
    }

    /// Position in the heap's list of pages with old-to-new slots. Guarded by the
    /// mutex of that list.
    pub const NOT_IN_OLD_TO_NEW_PAGES: usize = usize::MAX;

    #[inline]
    pub unsafe fn old_to_new_pages_index(&self) -> usize { self.old_to_new_pages_index }

    #[inline]
    pub unsafe fn set_old_to_new_pages_index(&self, index: usize) { self.m().old_to_new_pages_index = index; }

    #[inline]
    pub unsafe fn increase_allocated_lab_size(&self, bytes: usize) {
        self.m().allocated_lab_size = self.allocated_lab_size.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_allocated_lab_size(&self, bytes: usize) {
        rt::dcheck!(self.allocated_lab_size >= bytes);
        self.m().allocated_lab_size = self.allocated_lab_size.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn allocated_lab_size(&self) -> usize { self.allocated_lab_size }

    #[inline]
    pub unsafe fn increment_age_in_new_space(&self) {
        self.m().age_in_new_space = self.age_in_new_space.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn reset_age_in_new_space(&self) { self.m().age_in_new_space = 0; }

    #[inline]
    pub unsafe fn age_in_new_space(&self) -> usize { self.age_in_new_space }

    #[inline]
    pub unsafe fn reset_allocation_statistics(&self) {
        BasePage::reset_allocation_statistics(self);
        self.m().allocated_lab_size = 0;
    }

    #[inline]
    pub unsafe fn reset_allocation_statistics_for_promoted_page(&self) {
        rt::dcheck!(0 != self.live_bytes());
        self.m().allocated_bytes = self.live_bytes();
        self.m().wasted_memory = self.area_size().wrapping_sub(self.allocated_bytes);
        self.m().allocated_lab_size = 0;
    }

    #[inline]
    // DCHECK(!is_read_only_page());
    pub unsafe fn marking_bitmap_mut(&self) -> Ptr<MarkingBitmap> { self.marking_bitmap.p() }

    #[inline]
    // DCHECK(!is_read_only_page());
    pub unsafe fn marking_bitmap(&self) -> Ptr<MarkingBitmap> { self.marking_bitmap.p() }

    #[inline]
    pub unsafe fn live_bytes(&self) -> usize { self.live_byte_count.load(MEMORY_ORDER_RELAXED) as usize }

    #[inline]
    pub unsafe fn set_live_bytes(&self, value: usize) {
        rt::dcheck!(!false || is_aligned_usize_isize(value, OBJECT_ALIGNMENT8_GB_HEAP));
        self.live_byte_count.store(value as isize, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn increment_live_bytes_atomically(&self, diff: isize) {
        rt::dcheck!(!false || is_aligned_isize_isize(diff, OBJECT_ALIGNMENT8_GB_HEAP));
        self.live_byte_count.fetch_add(diff, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn set_typed_slot_set(&self, typed_slot_set: Ptr<TypedSlotSet>) {
        if AccessMode::NON_ATOMIC == AccessMode::ATOMIC {
            AsAtomicWord::release_store::<_, AsAtomicImplCastHelperPtr<Ptr<TypedSlotSet>>>(
                self.typed_slot_set[RememberedSetType::OLD_TO_NEW as usize].p(),
                typed_slot_set,
            );
            return;
        }
        self.m().typed_slot_set[RememberedSetType::OLD_TO_NEW as usize] = typed_slot_set;
    }

    #[inline]
    pub unsafe fn marking_bitmap_offset() -> isize { offset_of!(Self, marking_bitmap) as isize }

    #[inline]
    pub unsafe fn slot_set_offset(remembered_set_type: RememberedSetType) -> isize {
        offset_of!(Self, slot_set).wrapping_add(size_of::<Ptr<rt::c_void>>() * remembered_set_type as usize) as isize
    }
}

impl<const TYPE: u32> remembered_set::SlotSet<TYPE, { AccessMode::ATOMIC as i32 }> for MutablePage {
    #[inline(always)]
    unsafe fn slot_set(&self) -> Ptr<SlotSet> { MutablePage::slot_set::<TYPE>(self) }
}

impl<const TYPE: u32> remembered_set::SlotSet<TYPE, { AccessMode::NON_ATOMIC as i32 }> for MutablePage {
    #[inline(always)]
    unsafe fn slot_set(&self) -> Ptr<SlotSet> { MutablePage::slot_set_non_atomic::<TYPE>(self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsMutablePage {
    pub _empty: u8,
}

impl CastTraitsMutablePage {
    #[inline]
    pub unsafe fn allow_from(page: Ptr<BasePage>) -> bool { page.is_mutable_page() }
}

rt::forward!(CastTraitsMutablePage as AllowFromWithPage: allow_from(page: Ptr<BasePage>) -> bool = Self::allow_from);

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g. std::unordered_set<MutablePage*, base::hash<MutablePage*>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashMutablePage {
    pub _empty: u8,
}

impl MutablePage {
    #[inline(always)]
    pub unsafe fn from_address(i: Ptr<Isolate>, a: usize) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsMutablePage>(BasePage::from_address_isolate(i, a))
    }

    /// Objects pointers always point within the first kPageSize, so these calls
    /// are always correct.
    #[inline(always)]
    pub unsafe fn from_heap_object(i: Ptr<Isolate>, o: TaggedHeapObject) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(i, o))
    }

    pub unsafe fn clear_liveness(&self) {
        self.marking_bitmap_mut().clear_non_atomic();
        self.set_live_bytes(0);
    }

    #[inline(always)]
    pub unsafe fn set_major_gc_in_progress(&self) { unreachable!() }

    #[inline(always)]
    pub unsafe fn reset_major_gc_in_progress(&self) { unreachable!() }

    #[inline(always)]
    pub unsafe fn clear_flags_non_executable(&self, flags: Flags<MemoryChunkFlag, usize>) {
        self.clear_flags_unlocked(flags);
    }

    #[inline(always)]
    pub unsafe fn set_flags_non_executable(
        &self,
        flags: Flags<MemoryChunkFlag, usize>,
        mask: Flags<MemoryChunkFlag, usize>,
    ) {
        self.set_flags_unlocked(flags, mask);
    }

    #[inline(always)]
    pub unsafe fn clear_flag_non_executable(&self, flag: MemoryChunkFlag) { self.clear_flag_unlocked(flag); }

    #[inline(always)]
    pub unsafe fn set_flag_non_executable(&self, flag: MemoryChunkFlag) { self.set_flag_unlocked(flag); }

    #[inline(always)]
    pub unsafe fn raw_set_trusted_and_untrusted_flags(&self, new_flags: Flags<MemoryChunkFlag, usize>) {
        // Must copy out as the SBXCHECK() macros are not allowed to access the
        // sandbox as that's racy. Copying out is okay as we merely want to shrink the
        // time window here.
        let untrusted_main_thread_flags = self.chunk_mut().untrusted_main_thread_flags;
        let _cmp = cmp_eq_impl_lhs_memory_chunk_flag(untrusted_main_thread_flags, self.trusted_main_thread_flags);
        rt::check!(_cmp, v8_fatal, c"untrusted_main_thread_flags == trusted_main_thread_flags_");
        self.m().trusted_main_thread_flags = new_flags;
        self.chunk_mut().m().untrusted_main_thread_flags = self.trusted_main_thread_flags;
    }

    #[inline(always)]
    pub unsafe fn set_flags_unlocked(&self, flags: Flags<MemoryChunkFlag, usize>, mask: Flags<MemoryChunkFlag, usize>) {
        self.raw_set_trusted_and_untrusted_flags(bitor(
            bitand_memory_chunk_flag(self.trusted_main_thread_flags, mask.bitnot()),
            bitand_memory_chunk_flag(flags, mask),
        ));
    }

    #[inline(always)]
    pub unsafe fn clear_flags_unlocked(&self, flags: Flags<MemoryChunkFlag, usize>) {
        self.raw_set_trusted_and_untrusted_flags(bitand_memory_chunk_flag(
            self.trusted_main_thread_flags,
            flags.bitnot(),
        ));
    }

    /// TODO(mlippautz): Replace those with non-executable or slow versions.
    #[inline(always)]
    pub unsafe fn set_flag_unlocked(&self, flag: MemoryChunkFlag) {
        self.raw_set_trusted_and_untrusted_flags(flags::bitor(self.trusted_main_thread_flags, flag));
    }

    #[inline(always)]
    pub unsafe fn clear_flag_unlocked(&self, flag: MemoryChunkFlag) {
        self.raw_set_trusted_and_untrusted_flags(
            self.trusted_main_thread_flags.without(<Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(flag)),
        );
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: Ptr<BaseSpace>,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: Ptr<VirtualMemory>,
        page_size: PageSize,
        executability: Executability,
    ) {
        {
            rt::object!(t = VirtualMemory::construct_move(reservation));
            BasePage::construct(self, heap, space, chunk_size, area_start, area_end, t, executability);
        }
        self.m().slot_set =
            [Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null()];
        self.m().typed_slot_set =
            [Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null()];
        self.m().marking_progress_tracker = MarkingProgressTracker::new();
        self.m().live_byte_count = atomic::<isize, __atomic_base<isize>>::from_value(0);
        self.m().concurrent_sweeping = AtomicConcurrentSweepingState::from_value(ConcurrentSweepingState::Done);
        self.m().list_node = ListNode::<Self>::new();
        self.m().categories = Ptr::null();
        self.m().possibly_empty_buckets = PossiblyEmptyBuckets::new();
        self.m().active_system_pages = unique_ptr::<ActiveSystemPages, default_delete<ActiveSystemPages>>::new();
        self.m().allocated_lab_size = 0;
        self.m().age_in_new_space = 0;
        self.m().old_to_new_pages_index = Self::NOT_IN_OLD_TO_NEW_PAGES;
        self.m().trusted_main_thread_flags =
            <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        self.marking_bitmap.construct();
        self.mutex.construct();
        self.object_mutex.construct();
        rt::dcheck!(!matches!(space.identity(), AllocationSpace::RO_SPACE));
        if matches!(page_size, PageSize::Regular) {
            self.active_system_pages.assign_move_unique_ptr_move(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<ActiveSystemPages, default_delete<ActiveSystemPages>>>(
                    ActiveSystemPages::new(),
                ))
                .0,
            ));
            self.active_system_pages.init(
                size_of::<MemoryChunk>(),
                MemoryAllocator::get_commit_page_size_bits() as usize,
                self.size(),
            );
        }
        // TODO(sroettger): The following fields are accessed most often (AFAICT) and
        // are moved to the end to occupy the same cache line as the slot set array.
        // Without this change, there was a 0.5% performance impact after cache line
        // aligning the metadata on x64 (before, the metadata started at offset 0x10).
        // After reordering, the impact is still 0.1%/0.2% on jetstream2/speedometer3,
        // so there should be some more optimization potential here.
        // This assert is merely necessary but not sufficient to guarantee that the
        // fields sit on the same cacheline as the metadata object itself is
        // dynamically allocated without alignment restrictions.
    }

    pub unsafe fn old_generation_page_flags(
        marking_mode: MarkingMode,
        space: AllocationSpace,
    ) -> Flags<MemoryChunkFlag, usize> {
        let flags_to_set = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if matches!(marking_mode, MarkingMode::MajorMarking) {
            flags_to_set.bitor_assign_2(flags::bitor(
                memory_chunk::bitor(
                    MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
                    MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
                ),
                MemoryChunkFlag::INCREMENTAL_MARKING,
            ));
        } else if is_any_writable_shared_space(space) {
            // We need to track pointers into the SHARED_SPACE for OLD_TO_SHARED.
            flags_to_set.bitor_assign(MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING);
        } else {
            flags_to_set.bitor_assign(MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING);
            if matches!(marking_mode, MarkingMode::MinorMarking) {
                flags_to_set.bitor_assign(MemoryChunkFlag::INCREMENTAL_MARKING);
            }
        }
        flags_to_set
    }

    pub unsafe fn young_generation_page_flags(marking_mode: MarkingMode) -> Flags<MemoryChunkFlag, usize> {
        let flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(
            MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
        );
        if !matches!(marking_mode, MarkingMode::NoMarking) {
            flags.bitor_assign(MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING);
            flags.bitor_assign(MemoryChunkFlag::INCREMENTAL_MARKING);
        }
        flags
    }

    pub unsafe fn compute_initial_flags(&self, executable: Executability) -> Flags<MemoryChunkFlag, usize> {
        let space = self.owner().identity();
        let flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if is_any_new_space(space) {
            flags.bitor_assign_2(Self::young_generation_page_flags(self.heap().incremental_marking().marking_mode()));
        } else {
            flags.bitor_assign_2(Self::old_generation_page_flags(
                self.heap().incremental_marking().marking_mode(),
                space,
            ));
            if !is_any_large_space(space)
                && self.heap().incremental_marking().black_allocation()
                && FlagValues::BLACK_ALLOCATED_PAGES.to_value()
            {
                // Disable the write barrier for objects pointing to this page. We don't
                // need to trigger the barrier for pointers to old black-allocated pages,
                // since those are never considered for evacuation. However, we have to
                // keep the old->shared remembered set across multiple GCs, so those
                // pointers still need to be recorded.
                if !is_any_writable_shared_space(space) {
                    flags.bitand_assign_flags(bitnot(MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING));
                }
                // And mark the page as black allocated.
                flags.bitor_assign(MemoryChunkFlag::BLACK_ALLOCATED);
            }
        }
        // All pages of a shared heap need to be marked with this flag.
        if is_any_writable_shared_space(space) {
            flags.bitor_assign(MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE);
        }
        flags
    }

    pub unsafe fn set_old_generation_page_flags(&self, marking_mode: MarkingMode) {
        let owner = self.owner_identity();
        let flags_to_set = Self::old_generation_page_flags(marking_mode, owner);
        let flags_to_clear = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if !matches!(marking_mode, MarkingMode::MajorMarking) {
            if is_any_writable_shared_space(owner) {
                // No need to track OLD_TO_NEW or OLD_TO_SHARED within the shared space.
                flags_to_clear.bitor_assign_2(memory_chunk::bitor(
                    MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
                    MemoryChunkFlag::INCREMENTAL_MARKING,
                ));
            } else {
                flags_to_clear.bitor_assign(MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING);
                if !matches!(marking_mode, MarkingMode::MinorMarking) {
                    flags_to_clear.bitor_assign(MemoryChunkFlag::INCREMENTAL_MARKING);
                }
            }
        }
        self.set_flags_non_executable(flags_to_set, flags_to_set);
        self.clear_flags_non_executable(flags_to_clear);
    }

    pub unsafe fn set_young_generation_page_flags(&self, marking_mode: MarkingMode) {
        let flags_to_set = Self::young_generation_page_flags(marking_mode);
        let flags_to_clear = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if matches!(marking_mode, MarkingMode::NoMarking) {
            flags_to_clear.bitor_assign(MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING);
            flags_to_clear.bitor_assign(MemoryChunkFlag::INCREMENTAL_MARKING);
        }
        self.set_flags_non_executable(flags_to_set, flags_to_set);
        self.clear_flags_non_executable(flags_to_clear);
    }

    pub unsafe fn committed_physical_memory(&self) -> usize {
        if !OS::has_lazy_commits() || self.is_large() {
            return self.size();
        }
        self.active_system_pages.size(MemoryAllocator::get_commit_page_size_bits() as usize)
    }

    /// Release memory allocated by the chunk, except that which is needed by
    /// read-only space chunks.
    pub unsafe fn release_allocated_memory_needed_for_writable_chunk(&self) {
        rt::dcheck!(self.sweeping_done());
        self.active_system_pages.reset_ptr(Ptr::null());
        self.possibly_empty_buckets.release();
        self.release_slot_set(RememberedSetType::OLD_TO_NEW);
        self.release_slot_set(RememberedSetType::OLD_TO_NEW_BACKGROUND);
        self.release_slot_set(RememberedSetType::OLD_TO_OLD);
        self.release_slot_set(RememberedSetType::TRUSTED_TO_CODE);
        self.release_slot_set(RememberedSetType::OLD_TO_SHARED);
        self.release_slot_set(RememberedSetType::TRUSTED_TO_TRUSTED);
        self.release_slot_set(RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
        self.release_slot_set(RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        self.release_typed_slot_set(RememberedSetType::OLD_TO_NEW);
        self.release_typed_slot_set(RememberedSetType::OLD_TO_OLD);
        self.release_typed_slot_set(RememberedSetType::OLD_TO_SHARED);
        self.heap().remove_old_to_new_page(self.p());
        if !self.is_large() {
            let page = self.p().cast::<NormalPage>();
            page.release_free_list_categories();
        }
    }

    /// Release all memory allocated by the chunk. Should be called when memory
    /// chunk is about to be freed.
    pub unsafe fn release_all_allocated_memory(&self) { self.release_allocated_memory_needed_for_writable_chunk(); }

    pub unsafe fn allocate_slot_set(&self, type_: RememberedSetType) -> Ptr<SlotSet> {
        let mut new_slot_set = SlotSet::allocate(self.buckets_in_slot_set());
        let old_slot_set = AsAtomicWord::acquire_release_compare_and_swap::<
            Ptr<SlotSet>,
            AsAtomicImplCastHelperPtr<Ptr<SlotSet>>,
        >(
            self.slot_set.p().cast::<Ptr<SlotSet>>().offset(type_ as isize), Ptr::null(), new_slot_set
        );
        if !old_slot_set.is_null() {
            BasicSlotSet::<4>::delete(new_slot_set.cast());
            new_slot_set = old_slot_set;
        } else if matches!(type_, RememberedSetType::OLD_TO_NEW | RememberedSetType::OLD_TO_NEW_BACKGROUND) {
            self.heap().add_old_to_new_page(self.p());
        }
        rt::dcheck!(!new_slot_set.is_null());
        new_slot_set
    }

    /// Not safe to be called concurrently.
    pub unsafe fn release_slot_set(&self, type_: RememberedSetType) {
        let slot_set = *self.slot_set.p().cast::<Ptr<SlotSet>>().offset(type_ as isize);
        if !slot_set.is_null() {
            *self.slot_set.p().cast::<Ptr<SlotSet>>().offset(type_ as isize).m() = Ptr::null();
            BasicSlotSet::<4>::delete(slot_set.cast());
        }
    }

    pub unsafe fn allocate_typed_slot_set(&self, type_: RememberedSetType) -> Ptr<TypedSlotSet> {
        let mut typed_slot_set = rt::new_at(
            rt::operator_new(size_of::<TypedSlotSet>()).cast::<TypedSlotSet>(),
            TypedSlotSet::new(self.chunk_address()),
        );
        let old_value =
            AsAtomicWord::release_compare_and_swap::<Ptr<TypedSlotSet>, AsAtomicImplCastHelperPtr<Ptr<TypedSlotSet>>>(
                self.typed_slot_set.p().cast::<Ptr<TypedSlotSet>>().offset(type_ as isize),
                Ptr::null(),
                typed_slot_set,
            );
        if !old_value.is_null() {
            if !typed_slot_set.is_null() {
                typed_slot_set.delete();
            }
            typed_slot_set = old_value;
        } else if matches!(type_, RememberedSetType::OLD_TO_NEW) {
            self.heap().add_old_to_new_page(self.p());
        }
        rt::dcheck!(!typed_slot_set.is_null());
        typed_slot_set
    }

    /// Not safe to be called concurrently.
    pub unsafe fn release_typed_slot_set(&self, type_: RememberedSetType) {
        let typed_slot_set = *self.typed_slot_set.p().cast::<Ptr<TypedSlotSet>>().offset(type_ as isize);
        if !typed_slot_set.is_null() {
            *self.typed_slot_set.p().cast::<Ptr<TypedSlotSet>>().offset(type_ as isize).m() = Ptr::null();
            if !typed_slot_set.is_null() {
                typed_slot_set.delete();
            }
        }
    }

    pub unsafe fn contains_any_slots(&self) -> bool {
        for rs_type in 0..RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as i32 {
            if !(*self.slot_set.p().cast::<Ptr<SlotSet>>().offset(rs_type as isize)).is_null()
                || !(*self.typed_slot_set.p().cast::<Ptr<TypedSlotSet>>().offset(rs_type as isize)).is_null()
            {
                return true;
            }
        }
        false
    }

    pub unsafe fn compute_free_lists_length(&self) -> i32 {
        let mut length: i32 = 0;
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            length = length.wrapping_add(self.categories.offset(cat as isize).free_list_length());
            cat += 1;
        }
        length
    }

    pub unsafe fn is_liveness_clear(&self) -> bool {
        check_implies!(
            self.marking_bitmap().is_clean(),
            self.live_bytes() == 0,
            c"marking_bitmap()->IsClean() implies live_bytes() == 0"
        );
        self.marking_bitmap().is_clean()
    }

    pub unsafe fn set_flag_maybe_executable(&self, flag: MemoryChunkFlag) {
        if self.is_executable() {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".p()));
            self.set_flag_unlocked(flag);
        } else {
            self.set_flag_unlocked(flag);
        }
    }

    pub unsafe fn clear_flag_maybe_executable(&self, flag: MemoryChunkFlag) {
        if self.is_executable() {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".p()));
            self.clear_flag_unlocked(flag);
        } else {
            self.clear_flag_unlocked(flag);
        }
    }

    pub unsafe fn mark_never_evacuate(&self) { self.set_never_evacuate(); }
}
