// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mutable-page-inl.h, src/heap/mutable-page.cc, src/heap/mutable-page.h

use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::atomic::{
    AtomicBaseConcurrentSweepingState, AtomicBaseIsize, AtomicBaseTrue, AtomicIsize, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_SEQ_CST, atomic,
};
use crate::lib::memory::{UniquePtrActiveSystemPages, make_unique};
use crate::src::base::flags;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelperPtr};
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
use crate::src::copies::base::logging::cmp_eq_impl_memory_chunk_flag;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::{list, memory_chunk, slot_set};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::BasicSlotSet;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FIRST_CATEGORY, FreeList, FreeListCategory};
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::AllowFrom;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag, bitnot};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{PossiblyEmptyBuckets, TypedSlotSet, TypedSlotSetVtable};
use crate::src::heap::spaces::Space;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::offset_of;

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
    pub const fn remembered_set_type(number: u32) -> Self {
        if !matches!(number, 0..=8) {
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
    pub slot_set: [*mut slot_set::SlotSet; RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as usize],
    /// A single slot set for small pages (of size kPageSize) or an array of slot
    /// set for large pages. In the latter case the number of entries in the array
    /// is ceil(size() / kPageSize).
    pub typed_slot_set: [*mut TypedSlotSet; RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as usize],
    /// Used by the marker to keep track of the scanning progress in large objects
    /// that have a progress tracker and are scanned in increments and
    /// concurrently.
    pub marking_progress_tracker: MarkingProgressTracker,
    /// Count of bytes marked black on page. With sticky mark-bits, the counter
    /// represents the size of the old objects allocated on the page. This is
    /// handy, since this counter is then used when starting sweeping to set the
    /// approximate allocated size on the space (before it gets refined due to
    /// right/left-trimming or slack tracking).
    pub live_byte_count: AtomicIsize,
    pub concurrent_sweeping: atomic<ConcurrentSweepingState, AtomicBaseConcurrentSweepingState>,
    pub list_node: list::ListNode<MutablePage>,
    pub categories: *mut FreeListCategory,
    pub possibly_empty_buckets: PossiblyEmptyBuckets,
    /// This also serves as indicator for whether a page is large. See constructor.
    pub active_system_pages: UniquePtrActiveSystemPages,
    /// Counts overall allocated LAB size on the page since the last GC. Used
    /// only for new space pages.
    pub allocated_lab_size: usize,
    /// Counts the number of young gen GCs that a page survived in new space. This
    /// counter is reset to 0 whenever the page is empty.
    pub age_in_new_space: usize,
    pub trusted_main_thread_flags: Flags<MemoryChunkFlag, usize>,
    pub marking_bitmap: MarkingBitmap,
    // Possibly platform-dependent fields should go last. We depend on the marking
    // bitmap offset from generated code and assume that it's stable across 64-bit
    // platforms. In theory, there could be a difference between Linux and Android
    // in terms of Mutex size.
    pub mutex: Mutex,
    pub object_mutex: Mutex,
}

impl MutablePage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).object_mutex);
        Mutex::destroy(&raw mut (*this).mutex);
        UniquePtrActiveSystemPages::destroy_3(&raw mut (*this).active_system_pages);
        PossiblyEmptyBuckets::destroy(&raw mut (*this).possibly_empty_buckets);
        BasePage::destroy(this as *mut BasePage);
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
        if (*V8_FLAGS.p()).jitless.to_bool() {
            PageAllocatorPermission::ReadWrite
        } else {
            PageAllocatorPermission::ReadWriteExecute
        }
    }

    #[inline]
    pub unsafe fn is_only_old_or_major_marking_on(this: *const Self) -> bool { unreachable!() }

    #[inline]
    pub unsafe fn buckets_in_slot_set(this: *const Self) -> usize {
        BasicSlotSet::<4>::buckets_for_size(BasePage::size(this as *const BasePage))
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex }

    #[inline]
    pub unsafe fn object_mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).object_mutex }

    #[inline]
    pub unsafe fn set_concurrent_sweeping_state(this: *mut Self, state: ConcurrentSweepingState) {
        atomic::<ConcurrentSweepingState, AtomicBaseConcurrentSweepingState>::assign(
            &raw mut (*this).concurrent_sweeping,
            state,
        );
    }

    #[inline]
    pub unsafe fn concurrent_sweeping_state(this: *mut Self) -> ConcurrentSweepingState {
        AtomicBaseConcurrentSweepingState::load(&raw const (*this).concurrent_sweeping.base, MEMORY_ORDER_SEQ_CST)
    }

    #[inline]
    pub unsafe fn sweeping_done(this: *const Self) -> bool {
        matches!(
            AtomicBaseConcurrentSweepingState::to_concurrent_sweeping_state(
                &raw const (*this).concurrent_sweeping.base
            ),
            ConcurrentSweepingState::Done
        )
    }

    #[inline]
    pub unsafe fn slot_set<const N: usize>(this: *mut Self) -> *mut slot_set::SlotSet {
        AsAtomicImpl::<isize>::acquire_load::<*mut slot_set::SlotSet, AsAtomicImplCastHelperPtr<*mut slot_set::SlotSet>>(
            &raw mut (*this).slot_set[N],
        )
    }

    #[inline]
    pub unsafe fn slot_set_non_atomic<const N: usize>(this: *mut Self) -> *mut slot_set::SlotSet { (*this).slot_set[N] }

    #[inline]
    pub unsafe fn typed_slot_set<const N: usize>(this: *mut Self) -> *mut TypedSlotSet {
        AsAtomicImpl::<isize>::acquire_load::<*mut TypedSlotSet, AsAtomicImplCastHelperPtr<*mut TypedSlotSet>>(
            &raw mut (*this).typed_slot_set[N],
        )
    }

    #[inline]
    pub unsafe fn typed_slot_set_non_atomic<const N: usize>(this: *mut Self) -> *mut TypedSlotSet {
        (*this).typed_slot_set[N]
    }

    #[inline]
    pub unsafe fn extract_slot_set<const N: usize>(this: *mut Self) -> *mut slot_set::SlotSet {
        let slot_set = (*this).slot_set[N];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !slot_set.is_null() {
            (*this).slot_set[N] = std::ptr::null_mut::<slot_set::SlotSet>();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn set_slot_set<const N: usize>(this: *mut Self, slot_set: *mut slot_set::SlotSet) {
        if AccessMode::NON_ATOMIC == AccessMode::ATOMIC {
            AsAtomicImpl::<isize>::release_store::<
                *mut slot_set::SlotSet,
                AsAtomicImplCastHelperPtr<*mut slot_set::SlotSet>,
            >(&raw mut (*this).slot_set[N], slot_set);
            return;
        }
        (*this).slot_set[N] = slot_set;
    }

    #[inline]
    pub unsafe fn extract_typed_slot_set(this: *mut Self) -> *mut TypedSlotSet {
        let typed_slot_set = (*this).typed_slot_set[0];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !typed_slot_set.is_null() {
            (*this).typed_slot_set[0] = std::ptr::null_mut::<TypedSlotSet>();
        }
        typed_slot_set
    }

    #[inline]
    pub unsafe fn marking_progress_tracker(this: *mut Self) -> *mut MarkingProgressTracker {
        &raw mut (*this).marking_progress_tracker
    }

    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut Space { BasePage::owner(this as *const BasePage) as *mut Space }

    #[inline]
    pub unsafe fn list_node(this: *mut Self) -> *mut list::ListNode<Self> { &raw mut (*this).list_node }

    #[inline]
    pub unsafe fn possibly_empty_buckets(this: *mut Self) -> *mut PossiblyEmptyBuckets {
        &raw mut (*this).possibly_empty_buckets
    }

    #[inline]
    pub unsafe fn increase_allocated_lab_size(this: *mut Self, bytes: usize) {
        (*this).allocated_lab_size = (*this).allocated_lab_size.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_allocated_lab_size(this: *mut Self, bytes: usize) {
        (*this).allocated_lab_size = (*this).allocated_lab_size.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn allocated_lab_size(this: *const Self) -> usize { (*this).allocated_lab_size }

    #[inline]
    pub unsafe fn increment_age_in_new_space(this: *mut Self) {
        (*this).age_in_new_space = (*this).age_in_new_space.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn reset_age_in_new_space(this: *mut Self) { (*this).age_in_new_space = 0; }

    #[inline]
    pub unsafe fn age_in_new_space(this: *const Self) -> usize { (*this).age_in_new_space }

    #[inline]
    pub unsafe fn reset_allocation_statistics(this: *mut Self) {
        BasePage::reset_allocation_statistics(this as *mut BasePage);
        (*this).allocated_lab_size = 0;
    }

    #[inline]
    pub unsafe fn reset_allocation_statistics_for_promoted_page(this: *mut Self) {
        (*this).base.allocated_bytes = Self::live_bytes(this);
        (*this).base.wasted_memory =
            BasePage::area_size(this as *const BasePage).wrapping_sub((*this).base.allocated_bytes);
        (*this).allocated_lab_size = 0;
    }

    #[inline]
    pub unsafe fn marking_bitmap(this: *mut Self) -> *mut MarkingBitmap { &raw mut (*this).marking_bitmap }

    #[inline]
    pub unsafe fn marking_bitmap_const(this: *const Self) -> *const MarkingBitmap { &raw const (*this).marking_bitmap }

    #[inline]
    pub unsafe fn live_bytes(this: *const Self) -> usize {
        AtomicBaseIsize::load(&raw const (*this).live_byte_count.base.base, MEMORY_ORDER_RELAXED) as usize
    }

    #[inline]
    pub unsafe fn set_live_bytes(this: *mut Self, value: usize) {
        AtomicBaseIsize::store(&raw mut (*this).live_byte_count.base.base, value as isize, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn increment_live_bytes_atomically(this: *mut Self, diff: isize) {
        AtomicBaseTrue::<isize>::fetch_add(&raw mut (*this).live_byte_count.base, diff, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn set_typed_slot_set(this: *mut Self, typed_slot_set: *mut TypedSlotSet) {
        if AccessMode::NON_ATOMIC == AccessMode::ATOMIC {
            AsAtomicImpl::<isize>::release_store::<*mut TypedSlotSet, AsAtomicImplCastHelperPtr<*mut TypedSlotSet>>(
                &raw mut (*this).typed_slot_set[0],
                typed_slot_set,
            );
            return;
        }
        (*this).typed_slot_set[0] = typed_slot_set;
    }

    #[inline]
    pub unsafe fn marking_bitmap_offset() -> isize { offset_of!(Self, marking_bitmap) as isize }

    #[inline]
    pub unsafe fn slot_set_offset(remembered_set_type: RememberedSetType) -> isize {
        offset_of!(Self, slot_set).wrapping_add(size_of::<*mut rt::c_void>() * remembered_set_type as usize) as isize
    }
}

pub trait SlotSet<const TYPE: u32, const ACCESS_MODE: i32, const N: usize>: Sized {
    unsafe fn slot_set(this: *mut MutablePage) -> *mut slot_set::SlotSet;
}

impl<const N: u32, const N_2: usize> SlotSet<N, { AccessMode::ATOMIC as i32 }, N_2> for MutablePage {
    #[inline(always)]
    unsafe fn slot_set(this: *mut Self) -> *mut slot_set::SlotSet { MutablePage::slot_set::<N_2>(this) }
}

impl<const N: u32, const N_2: usize> SlotSet<N, { AccessMode::NON_ATOMIC as i32 }, N_2> for MutablePage {
    #[inline(always)]
    unsafe fn slot_set(this: *mut Self) -> *mut slot_set::SlotSet { MutablePage::slot_set_non_atomic::<N_2>(this) }
}

pub trait ListNode: Sized {
    unsafe fn list_node(this: *mut Self) -> *mut list::ListNode<Self>;
}

impl ListNode for MutablePage {
    #[inline(always)]
    unsafe fn list_node(this: *mut Self) -> *mut list::ListNode<MutablePage> { MutablePage::list_node(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsMutablePage {
    pub _empty: u8,
}

impl CastTraitsMutablePage {
    #[inline]
    pub unsafe fn allow_from(page: *const BasePage) -> bool { BasePage::is_mutable_page(page) }
}

impl AllowFrom for CastTraitsMutablePage {
    #[inline(always)]
    unsafe fn allow_from(page: *const BasePage) -> bool { CastTraitsMutablePage::allow_from(page) }
}

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g. std::unordered_set<MutablePage*, base::hash<MutablePage*>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashMutablePage {
    pub _empty: u8,
}

impl MutablePage {
    #[inline(always)]
    pub unsafe fn from_address(i: *const Isolate, a: usize) -> *mut Self {
        sbx_cast_ptr::<BasePage, Self, CastTraitsMutablePage>(BasePage::from_address_isolate(i, a))
    }

    /// Objects pointers always point within the first kPageSize, so these calls
    /// are always correct.
    #[inline(always)]
    pub unsafe fn from_heap_object(i: *const Isolate, o: TaggedHeapObject) -> *mut Self {
        sbx_cast_ptr::<BasePage, Self, CastTraitsMutablePage>(BasePage::from_heap_object_isolate(i, o))
    }

    pub unsafe fn clear_liveness(this: *mut Self) {
        MarkingBitmap::clear_non_atomic(Self::marking_bitmap(this));
        Self::set_live_bytes(this, 0);
    }

    #[inline(always)]
    pub unsafe fn set_major_gc_in_progress(this: *mut Self) { unreachable!() }

    #[inline(always)]
    pub unsafe fn reset_major_gc_in_progress(this: *mut Self) { unreachable!() }

    #[inline(always)]
    pub unsafe fn clear_flags_non_executable(this: *mut Self, flags: Flags<MemoryChunkFlag, usize>) {
        Self::clear_flags_unlocked(this, flags);
    }

    #[inline(always)]
    pub unsafe fn set_flags_non_executable(
        this: *mut Self,
        flags: Flags<MemoryChunkFlag, usize>,
        mask: Flags<MemoryChunkFlag, usize>,
    ) {
        Self::set_flags_unlocked(this, flags, mask);
    }

    #[inline(always)]
    pub unsafe fn clear_flag_non_executable(this: *mut Self, flag: MemoryChunkFlag) {
        Self::clear_flag_unlocked(this, flag);
    }

    #[inline(always)]
    pub unsafe fn set_flag_non_executable(this: *mut Self, flag: MemoryChunkFlag) {
        Self::set_flag_unlocked(this, flag);
    }

    #[inline(always)]
    pub unsafe fn raw_set_trusted_and_untrusted_flags(this: *mut Self, new_flags: Flags<MemoryChunkFlag, usize>) {
        // Must copy out as the SBXCHECK() macros are not allowed to access the
        // sandbox as that's racy. Copying out is okay as we merely want to shrink the
        // time window here.
        let untrusted_main_thread_flags = (*BasePage::chunk(this as *mut BasePage)).untrusted_main_thread_flags;
        let _cmp = cmp_eq_impl_memory_chunk_flag(untrusted_main_thread_flags, (*this).trusted_main_thread_flags);
        rt::check!(_cmp, v8_fatal, c"untrusted_main_thread_flags == trusted_main_thread_flags_");
        (*this).trusted_main_thread_flags = new_flags;
        (*BasePage::chunk(this as *mut BasePage)).untrusted_main_thread_flags = (*this).trusted_main_thread_flags;
    }

    #[inline(always)]
    pub unsafe fn set_flags_unlocked(
        this: *mut Self,
        flags: Flags<MemoryChunkFlag, usize>,
        mask: Flags<MemoryChunkFlag, usize>,
    ) {
        Self::raw_set_trusted_and_untrusted_flags(
            this,
            bitor(
                bitand_memory_chunk_flag((*this).trusted_main_thread_flags, mask.bitnot_memory_chunk_flag()),
                bitand_memory_chunk_flag(flags, mask),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn clear_flags_unlocked(this: *mut Self, flags: Flags<MemoryChunkFlag, usize>) {
        Self::raw_set_trusted_and_untrusted_flags(
            this,
            bitand_memory_chunk_flag((*this).trusted_main_thread_flags, flags.bitnot_memory_chunk_flag()),
        );
    }

    /// TODO(mlippautz): Replace those with non-executable or slow versions.
    #[inline(always)]
    pub unsafe fn set_flag_unlocked(this: *mut Self, flag: MemoryChunkFlag) {
        Self::raw_set_trusted_and_untrusted_flags(
            this,
            flags::bitor::<MemoryChunkFlag, usize>((*this).trusted_main_thread_flags, flag),
        );
    }

    #[inline(always)]
    pub unsafe fn clear_flag_unlocked(this: *mut Self, flag: MemoryChunkFlag) {
        Self::raw_set_trusted_and_untrusted_flags(
            this,
            <Flags<MemoryChunkFlag, usize>>::without(
                &raw const (*this).trusted_main_thread_flags,
                <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(flag),
            ),
        );
    }

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        page_size: PageSize,
        executability: Executability,
    ) {
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), reservation);
            BasePage::construct(
                this as *mut BasePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t.live(),
                executability,
            );
        }
        (*this).slot_set = [
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            std::ptr::null_mut::<slot_set::SlotSet>(),
        ];
        (*this).typed_slot_set = [
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
        ];
        (*this).marking_progress_tracker = MarkingProgressTracker::new();
        (*this).live_byte_count = AtomicIsize::from_d(0);
        (*this).concurrent_sweeping =
            atomic::<ConcurrentSweepingState, AtomicBaseConcurrentSweepingState>::from_d(ConcurrentSweepingState::Done);
        (*this).list_node = list::ListNode::<Self>::new();
        (*this).categories = std::ptr::null_mut::<FreeListCategory>();
        (*this).possibly_empty_buckets = PossiblyEmptyBuckets::new();
        (*this).active_system_pages = UniquePtrActiveSystemPages::new();
        (*this).allocated_lab_size = 0;
        (*this).age_in_new_space = 0;
        (*this).trusted_main_thread_flags =
            <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        MarkingBitmap::construct(&raw mut (*this).marking_bitmap);
        Mutex::construct(&raw mut (*this).mutex);
        Mutex::construct(&raw mut (*this).object_mutex);
        if matches!(page_size, PageSize::Regular) {
            UniquePtrActiveSystemPages::assign_move_unique_ptr_move_2(
                &raw mut (*this).active_system_pages,
                &mut rt::scoped(make_unique::<ActiveSystemPages>(ActiveSystemPages::new())).0,
            );
            ActiveSystemPages::init(
                (*this).active_system_pages.arrow(),
                size_of::<MemoryChunk>(),
                MemoryAllocator::get_commit_page_size_bits() as usize,
                BasePage::size(this as *const BasePage),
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
        let mut flags_to_set = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if matches!(marking_mode, MarkingMode::MajorMarking) {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign_memory_chunk_flag(
                &raw mut flags_to_set,
                flags::bitor::<MemoryChunkFlag, usize>(
                    memory_chunk::bitor(
                        MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
                        MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
                    ),
                    MemoryChunkFlag::INCREMENTAL_MARKING,
                ),
            );
        } else if is_any_writable_shared_space(space) {
            // We need to track pointers into the SHARED_SPACE for OLD_TO_SHARED.
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                &raw mut flags_to_set,
                MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
            );
        } else {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                &raw mut flags_to_set,
                MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
            );
            if matches!(marking_mode, MarkingMode::MinorMarking) {
                <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                    &raw mut flags_to_set,
                    MemoryChunkFlag::INCREMENTAL_MARKING,
                );
            }
        }
        flags_to_set
    }

    pub unsafe fn young_generation_page_flags(marking_mode: MarkingMode) -> Flags<MemoryChunkFlag, usize> {
        let mut flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(
            MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
        );
        if !matches!(marking_mode, MarkingMode::NoMarking) {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                &raw mut flags,
                MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
            );
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(&raw mut flags, MemoryChunkFlag::INCREMENTAL_MARKING);
        }
        flags
    }

    pub unsafe fn compute_initial_flags(this: *const Self, executable: Executability) -> Flags<MemoryChunkFlag, usize> {
        let space = BaseSpace::identity(Self::owner(this) as *const BaseSpace);
        let mut flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if is_any_new_space(space) {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign_memory_chunk_flag(
                &raw mut flags,
                Self::young_generation_page_flags(IncrementalMarking::marking_mode(Heap::incremental_marking(
                    BasePage::heap(this as *const BasePage),
                ))),
            );
        } else {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign_memory_chunk_flag(
                &raw mut flags,
                Self::old_generation_page_flags(
                    IncrementalMarking::marking_mode(Heap::incremental_marking(BasePage::heap(
                        this as *const BasePage,
                    ))),
                    space,
                ),
            );
            if !is_any_large_space(space)
                && IncrementalMarking::black_allocation(Heap::incremental_marking(BasePage::heap(
                    this as *const BasePage,
                )))
                && FlagValues::BLACK_ALLOCATED_PAGES.to_bool()
            {
                // Disable the write barrier for objects pointing to this page. We don't
                // need to trigger the barrier for pointers to old black-allocated pages,
                // since those are never considered for evacuation. However, we have to
                // keep the old->shared remembered set across multiple GCs, so those
                // pointers still need to be recorded.
                if !is_any_writable_shared_space(space) {
                    <Flags<MemoryChunkFlag, usize>>::bitand_assign_flags_memory_chunk_flag(
                        &raw mut flags,
                        bitnot(MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING),
                    );
                }
                // And mark the page as black allocated.
                <Flags<MemoryChunkFlag, usize>>::bitor_assign(&raw mut flags, MemoryChunkFlag::BLACK_ALLOCATED);
            }
        }
        // All pages of a shared heap need to be marked with this flag.
        if is_any_writable_shared_space(space) {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(&raw mut flags, MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE);
        }
        flags
    }

    pub unsafe fn set_old_generation_page_flags(this: *mut Self, marking_mode: MarkingMode) {
        let owner = BasePage::owner_identity(this as *const BasePage);
        let flags_to_set = Self::old_generation_page_flags(marking_mode, owner);
        let mut flags_to_clear =
            <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if !matches!(marking_mode, MarkingMode::MajorMarking) {
            if is_any_writable_shared_space(owner) {
                // No need to track OLD_TO_NEW or OLD_TO_SHARED within the shared space.
                <Flags<MemoryChunkFlag, usize>>::bitor_assign_memory_chunk_flag(
                    &raw mut flags_to_clear,
                    memory_chunk::bitor(
                        MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
                        MemoryChunkFlag::INCREMENTAL_MARKING,
                    ),
                );
            } else {
                <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                    &raw mut flags_to_clear,
                    MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING,
                );
                if !matches!(marking_mode, MarkingMode::MinorMarking) {
                    <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                        &raw mut flags_to_clear,
                        MemoryChunkFlag::INCREMENTAL_MARKING,
                    );
                }
            }
        }
        Self::set_flags_non_executable(this, flags_to_set, flags_to_set);
        Self::clear_flags_non_executable(this, flags_to_clear);
    }

    pub unsafe fn set_young_generation_page_flags(this: *mut Self, marking_mode: MarkingMode) {
        let flags_to_set = Self::young_generation_page_flags(marking_mode);
        let mut flags_to_clear =
            <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        if matches!(marking_mode, MarkingMode::NoMarking) {
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                &raw mut flags_to_clear,
                MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING,
            );
            <Flags<MemoryChunkFlag, usize>>::bitor_assign(
                &raw mut flags_to_clear,
                MemoryChunkFlag::INCREMENTAL_MARKING,
            );
        }
        Self::set_flags_non_executable(this, flags_to_set, flags_to_set);
        Self::clear_flags_non_executable(this, flags_to_clear);
    }

    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        if !OS::has_lazy_commits() || BasePage::is_large(this as *const BasePage) {
            return BasePage::size(this as *const BasePage);
        }
        ActiveSystemPages::size(
            (*this).active_system_pages.arrow(),
            MemoryAllocator::get_commit_page_size_bits() as usize,
        )
    }

    /// Release memory allocated by the chunk, except that which is needed by
    /// read-only space chunks.
    pub unsafe fn release_allocated_memory_needed_for_writable_chunk(this: *mut Self) {
        UniquePtrActiveSystemPages::reset_ptr(
            &raw mut (*this).active_system_pages,
            std::ptr::null_mut::<ActiveSystemPages>(),
        );
        PossiblyEmptyBuckets::release(&raw mut (*this).possibly_empty_buckets);
        Self::release_slot_set(this, RememberedSetType::OLD_TO_NEW);
        Self::release_slot_set(this, RememberedSetType::OLD_TO_NEW_BACKGROUND);
        Self::release_slot_set(this, RememberedSetType::OLD_TO_OLD);
        Self::release_slot_set(this, RememberedSetType::TRUSTED_TO_CODE);
        Self::release_slot_set(this, RememberedSetType::OLD_TO_SHARED);
        Self::release_slot_set(this, RememberedSetType::TRUSTED_TO_TRUSTED);
        Self::release_slot_set(this, RememberedSetType::TRUSTED_TO_SHARED_TRUSTED);
        Self::release_slot_set(this, RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER);
        Self::release_typed_slot_set(this, RememberedSetType::OLD_TO_NEW);
        Self::release_typed_slot_set(this, RememberedSetType::OLD_TO_OLD);
        Self::release_typed_slot_set(this, RememberedSetType::OLD_TO_SHARED);
        if !BasePage::is_large(this as *const BasePage) {
            let page = this as *mut NormalPage;
            NormalPage::release_free_list_categories(page);
        }
    }

    /// Release all memory allocated by the chunk. Should be called when memory
    /// chunk is about to be freed.
    pub unsafe fn release_all_allocated_memory(this: *mut Self) {
        Self::release_allocated_memory_needed_for_writable_chunk(this);
    }

    pub unsafe fn allocate_slot_set(this: *mut Self, type_: RememberedSetType) -> *mut slot_set::SlotSet {
        let mut new_slot_set = slot_set::SlotSet::allocate(Self::buckets_in_slot_set(this));
        let old_slot_set = AsAtomicImpl::<isize>::acquire_release_compare_and_swap::<
            *mut slot_set::SlotSet,
            AsAtomicImplCastHelperPtr<*mut slot_set::SlotSet>,
        >(
            (&raw mut (*this).slot_set as *mut *mut slot_set::SlotSet).offset(type_ as isize),
            std::ptr::null_mut::<slot_set::SlotSet>(),
            new_slot_set,
        );
        if !old_slot_set.is_null() {
            BasicSlotSet::<4>::delete(new_slot_set as *mut BasicSlotSet<4>);
            new_slot_set = old_slot_set;
        }
        new_slot_set
    }

    /// Not safe to be called concurrently.
    pub unsafe fn release_slot_set(this: *mut Self, type_: RememberedSetType) {
        let slot_set = *(&raw mut (*this).slot_set as *mut *mut slot_set::SlotSet).offset(type_ as isize);
        if !slot_set.is_null() {
            *(&raw mut (*this).slot_set as *mut *mut slot_set::SlotSet).offset(type_ as isize) =
                std::ptr::null_mut::<slot_set::SlotSet>();
            BasicSlotSet::<4>::delete(slot_set as *mut BasicSlotSet<4>);
        }
    }

    pub unsafe fn allocate_typed_slot_set(this: *mut Self, type_: RememberedSetType) -> *mut TypedSlotSet {
        let mut typed_slot_set = rt::new_at(
            rt::operator_new(size_of::<TypedSlotSet>()) as *mut TypedSlotSet,
            TypedSlotSet::new(BasePage::chunk_address(this as *const BasePage)),
        );
        let old_value = AsAtomicImpl::<isize>::release_compare_and_swap::<
            *mut TypedSlotSet,
            AsAtomicImplCastHelperPtr<*mut TypedSlotSet>,
        >(
            (&raw mut (*this).typed_slot_set as *mut *mut TypedSlotSet).offset(type_ as isize),
            std::ptr::null_mut::<TypedSlotSet>(),
            typed_slot_set,
        );
        if !old_value.is_null() {
            if !typed_slot_set.is_null() {
                ((**(typed_slot_set as *const *const TypedSlotSetVtable)).delete)(typed_slot_set);
            }
            typed_slot_set = old_value;
        }
        typed_slot_set
    }

    /// Not safe to be called concurrently.
    pub unsafe fn release_typed_slot_set(this: *mut Self, type_: RememberedSetType) {
        let typed_slot_set = *(&raw mut (*this).typed_slot_set as *mut *mut TypedSlotSet).offset(type_ as isize);
        if !typed_slot_set.is_null() {
            *(&raw mut (*this).typed_slot_set as *mut *mut TypedSlotSet).offset(type_ as isize) =
                std::ptr::null_mut::<TypedSlotSet>();
            if !typed_slot_set.is_null() {
                ((**(typed_slot_set as *const *const TypedSlotSetVtable)).delete)(typed_slot_set);
            }
        }
    }

    pub unsafe fn contains_any_slots(this: *const Self) -> bool {
        for rs_type in 0..RememberedSetType::NUMBER_OF_REMEMBERED_SET_TYPES as i32 {
            if !(*(&raw const (*this).slot_set as *const *mut slot_set::SlotSet).offset(rs_type as isize)).is_null()
                || !(*(&raw const (*this).typed_slot_set as *const *mut TypedSlotSet).offset(rs_type as isize))
                    .is_null()
            {
                return true;
            }
        }
        false
    }

    pub unsafe fn compute_free_lists_length(this: *mut Self) -> i32 {
        let mut length: i32 = 0;
        let mut cat = FIRST_CATEGORY;
        while cat <= FreeList::LAST_CATEGORY {
            length = length.wrapping_add(FreeListCategory::free_list_length((*this).categories.offset(cat as isize)));
            cat += 1;
        }
        length
    }

    pub unsafe fn is_liveness_clear(this: *const Self) -> bool {
        check_implies!(
            MarkingBitmap::is_clean(Self::marking_bitmap_const(this)),
            Self::live_bytes(this) == 0,
            c"marking_bitmap()->IsClean() implies live_bytes() == 0"
        );
        MarkingBitmap::is_clean(Self::marking_bitmap_const(this))
    }

    pub unsafe fn set_flag_maybe_executable(this: *mut Self, flag: MemoryChunkFlag) {
        if BasePage::is_executable(this as *const BasePage) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".as_ptr()));
            Self::set_flag_unlocked(this, flag);
        } else {
            Self::set_flag_unlocked(this, flag);
        }
    }

    pub unsafe fn clear_flag_maybe_executable(this: *mut Self, flag: MemoryChunkFlag) {
        if BasePage::is_executable(this as *const BasePage) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".as_ptr()));
            Self::clear_flag_unlocked(this, flag);
        } else {
            Self::clear_flag_unlocked(this, flag);
        }
    }

    pub unsafe fn mark_never_evacuate(this: *mut Self) { BasePage::set_never_evacuate(this as *mut BasePage); }
}
