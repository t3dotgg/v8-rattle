// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mutable-page-inl.h, src/heap/mutable-page.cc, src/heap/mutable-page.h

use crate::include::v8_platform::{PageAllocator, PageAllocator_Permission};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_isize_0, __atomic_base_isize_1, atomic_isize};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::src::base::atomic_utils::AsAtomicWord;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{
    AllocationSpace, Executability, IsAnyLargeSpace, IsAnyNewSpace, IsAnyWritableSharedSpace, PageSize, access_mode,
    page_size,
};
use crate::src::copies::base::flags::{
    Flags_Flag_usize, op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref, op_or_Flags_Flag_usize_ref_Flag,
    op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref,
};
use crate::src::copies::base::logging::CmpEQImpl_395b;
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_ConcurrentSweepingState_0, atomic_ConcurrentSweepingState};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_ActiveSystemPages_0, unique_ptr_ActiveSystemPages};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base::basic_slot_set::BasicSlotSet_4;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeListCategory, kFirstCategory};
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::list::ListNode_MutablePage;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunk_Flag, op_not, op_or};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::slot_set::{PossiblyEmptyBuckets, SlotSet, TypedSlotSet, TypedSlotSet_vtable};
use crate::src::heap::spaces::Space;
use crate::src::objects::casting::SbxCast_MutablePage_BasePage;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::VirtualMemory;
use std::mem::offset_of;

impl MutablePage {
    // static
    #[inline(always)]
    pub unsafe fn FromAddress(i: *const Isolate, a: usize) -> *mut Self {
        SbxCast_MutablePage_BasePage(BasePage::FromAddress_Isolate_ptr(i, a), SourceLocation::CurrentIfDebug())
    }

    // static
    #[inline(always)]
    pub unsafe fn FromHeapObject(i: *const Isolate, o: Tagged_HeapObject) -> *mut Self {
        SbxCast_MutablePage_BasePage(BasePage::FromHeapObject_Isolate_ptr(i, o), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn ClearLiveness_1(this: *mut Self) {
        MarkingBitmap::Clear_1(Self::marking_bitmap(this));
        Self::SetLiveBytes(this, 0);
    }

    #[inline(always)]
    pub unsafe fn SetMajorGCInProgress(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline(always)]
    pub unsafe fn ResetMajorGCInProgress(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline(always)]
    pub unsafe fn ClearFlagsNonExecutable(this: *mut Self, flags: Flags_Flag_usize) {
        Self::ClearFlagsUnlocked(this, flags);
    }

    #[inline(always)]
    pub unsafe fn SetFlagsNonExecutable(this: *mut Self, flags: Flags_Flag_usize, mask: Flags_Flag_usize) {
        Self::SetFlagsUnlocked(this, flags, mask);
    }

    #[inline(always)]
    pub unsafe fn ClearFlagNonExecutable(this: *mut Self, flag: MemoryChunk_Flag) {
        Self::ClearFlagUnlocked(this, flag);
    }

    #[inline(always)]
    pub unsafe fn SetFlagNonExecutable(this: *mut Self, flag: MemoryChunk_Flag) { Self::SetFlagUnlocked(this, flag); }

    #[inline(always)]
    pub unsafe fn RawSetTrustedAndUntrustedFlags(this: *mut Self, new_flags: Flags_Flag_usize) {
        // Must copy out as the SBXCHECK() macros are not allowed to access the
        // sandbox as that's racy. Copying out is okay as we merely want to shrink the
        // time window here.
        let untrusted_main_thread_flags = (*BasePage::Chunk(this as *mut BasePage)).untrusted_main_thread_flags_;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_395b(untrusted_main_thread_flags, (*this).trusted_main_thread_flags_);
        rt::check!(_cmp, V8_Fatal, c"untrusted_main_thread_flags == trusted_main_thread_flags_");
        (*this).trusted_main_thread_flags_ = new_flags;
        (*BasePage::Chunk(this as *mut BasePage)).untrusted_main_thread_flags_ = (*this).trusted_main_thread_flags_;
    }

    #[inline(always)]
    pub unsafe fn SetFlagsUnlocked(this: *mut Self, flags: Flags_Flag_usize, mask: Flags_Flag_usize) {
        Self::RawSetTrustedAndUntrustedFlags(
            this,
            op_or_Flags_Flag_usize_ref_Flags_Flag_usize_ref(
                op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref((*this).trusted_main_thread_flags_, mask.op_not()),
                op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref(flags, mask),
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn ClearFlagsUnlocked(this: *mut Self, flags: Flags_Flag_usize) {
        Self::RawSetTrustedAndUntrustedFlags(
            this,
            op_and_Flags_Flag_usize_ref_Flags_Flag_usize_ref((*this).trusted_main_thread_flags_, flags.op_not()),
        );
    }

    #[inline(always)]
    pub unsafe fn SetFlagUnlocked(this: *mut Self, flag: MemoryChunk_Flag) {
        Self::RawSetTrustedAndUntrustedFlags(
            this,
            op_or_Flags_Flag_usize_ref_Flag((*this).trusted_main_thread_flags_, flag),
        );
    }

    #[inline(always)]
    pub unsafe fn ClearFlagUnlocked(this: *mut Self, flag: MemoryChunk_Flag) {
        Self::RawSetTrustedAndUntrustedFlags(
            this,
            Flags_Flag_usize::without(&raw const (*this).trusted_main_thread_flags_, Flags_Flag_usize::new_Flag(flag)),
        );
    }

    pub unsafe fn ctor(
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
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), reservation);
            BasePage::ctor(
                this as *mut BasePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t_1.live(),
                executability,
            );
        }
        (*this).slot_set_ = [
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
            std::ptr::null_mut::<SlotSet>(),
        ];
        (*this).typed_slot_set_ = [
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
            std::ptr::null_mut::<TypedSlotSet>(),
        ];
        (*this).marking_progress_tracker_ = MarkingProgressTracker::new();
        (*this).live_byte_count_ = atomic_isize::new(0);
        (*this).concurrent_sweeping_ =
            atomic_ConcurrentSweepingState::new(mutable_page_concurrent_sweeping_state::kDone);
        (*this).list_node_ = ListNode_MutablePage::new();
        (*this).categories_ = std::ptr::null_mut::<FreeListCategory>();
        (*this).possibly_empty_buckets_ = PossiblyEmptyBuckets::new();
        (*this).active_system_pages_ = unique_ptr_ActiveSystemPages::new_eca0();
        (*this).allocated_lab_size_ = 0;
        (*this).age_in_new_space_ = 0;
        (*this).trusted_main_thread_flags_ = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        MarkingBitmap::ctor(&raw mut (*this).marking_bitmap_);
        Mutex::ctor(&raw mut (*this).mutex_);
        Mutex::ctor(&raw mut (*this).object_mutex_);
        if page_size == page_size::kRegular {
            unique_ptr_ActiveSystemPages::op_assign(
                &raw mut (*this).active_system_pages_,
                &mut rt::scoped(make_unique_ActiveSystemPages_0()).0,
            );
            ActiveSystemPages::Init(
                (*this).active_system_pages_.op_arrow(),
                size_of::<MemoryChunk>(),
                MemoryAllocator::GetCommitPageSizeBits() as usize,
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

    // static
    pub unsafe fn OldGenerationPageFlags(marking_mode: MarkingMode, space: AllocationSpace) -> Flags_Flag_usize {
        let mut flags_to_set = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        if marking_mode == marking_mode::kMajorMarking {
            Flags_Flag_usize::op_or_assign_Flags_Flag_usize_ref(
                &raw mut flags_to_set,
                op_or_Flags_Flag_usize_ref_Flag(
                    op_or(
                        MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING,
                        MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING,
                    ),
                    MemoryChunk::INCREMENTAL_MARKING,
                ),
            );
        } else if IsAnyWritableSharedSpace(space) {
            // We need to track pointers into the SHARED_SPACE for OLD_TO_SHARED.
            Flags_Flag_usize::op_or_assign(&raw mut flags_to_set, MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING);
        } else {
            Flags_Flag_usize::op_or_assign(&raw mut flags_to_set, MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING);
            if marking_mode == marking_mode::kMinorMarking {
                Flags_Flag_usize::op_or_assign(&raw mut flags_to_set, MemoryChunk::INCREMENTAL_MARKING);
            }
        }
        flags_to_set
    }

    // static
    pub unsafe fn YoungGenerationPageFlags(marking_mode: MarkingMode) -> Flags_Flag_usize {
        let mut flags = Flags_Flag_usize::new_Flag(MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING);
        if marking_mode != marking_mode::kNoMarking {
            Flags_Flag_usize::op_or_assign(&raw mut flags, MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING);
            Flags_Flag_usize::op_or_assign(&raw mut flags, MemoryChunk::INCREMENTAL_MARKING);
        }
        flags
    }

    pub unsafe fn ComputeInitialFlags(this: *const Self, executable: Executability) -> Flags_Flag_usize {
        let space = BaseSpace::identity(Self::owner(this) as *const BaseSpace);
        let mut flags = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        if IsAnyNewSpace(space) {
            Flags_Flag_usize::op_or_assign_Flags_Flag_usize_ref(
                &raw mut flags,
                Self::YoungGenerationPageFlags(IncrementalMarking::marking_mode(Heap::incremental_marking(
                    BasePage::heap(this as *const BasePage),
                ))),
            );
        } else {
            Flags_Flag_usize::op_or_assign_Flags_Flag_usize_ref(
                &raw mut flags,
                Self::OldGenerationPageFlags(
                    IncrementalMarking::marking_mode(Heap::incremental_marking(BasePage::heap(
                        this as *const BasePage,
                    ))),
                    space,
                ),
            );
            if !IsAnyLargeSpace(space)
                && IncrementalMarking::black_allocation(Heap::incremental_marking(BasePage::heap(
                    this as *const BasePage,
                )))
                && FlagValues::black_allocated_pages.to_bool()
            {
                // Disable the write barrier for objects pointing to this page. We don't
                // need to trigger the barrier for pointers to old black-allocated pages,
                // since those are never considered for evacuation. However, we have to
                // keep the old->shared remembered set across multiple GCs, so those
                // pointers still need to be recorded.
                if !IsAnyWritableSharedSpace(space) {
                    Flags_Flag_usize::op_and_assign(
                        &raw mut flags,
                        op_not(MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING),
                    );
                }
                // And mark the page as black allocated.
                Flags_Flag_usize::op_or_assign(&raw mut flags, MemoryChunk::BLACK_ALLOCATED);
            }
        }
        // All pages of a shared heap need to be marked with this flag.
        if IsAnyWritableSharedSpace(space) {
            Flags_Flag_usize::op_or_assign(&raw mut flags, MemoryChunk::IN_WRITABLE_SHARED_SPACE);
        }
        flags
    }

    pub unsafe fn SetOldGenerationPageFlags(this: *mut Self, marking_mode: MarkingMode) {
        let owner = BasePage::owner_identity(this as *const BasePage);
        let flags_to_set = Self::OldGenerationPageFlags(marking_mode, owner);
        let mut flags_to_clear = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        if marking_mode != marking_mode::kMajorMarking {
            if IsAnyWritableSharedSpace(owner) {
                // No need to track OLD_TO_NEW or OLD_TO_SHARED within the shared space.
                Flags_Flag_usize::op_or_assign_Flags_Flag_usize_ref(
                    &raw mut flags_to_clear,
                    op_or(MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING, MemoryChunk::INCREMENTAL_MARKING),
                );
            } else {
                Flags_Flag_usize::op_or_assign(&raw mut flags_to_clear, MemoryChunk::POINTERS_TO_HERE_ARE_INTERESTING);
                if marking_mode != marking_mode::kMinorMarking {
                    Flags_Flag_usize::op_or_assign(&raw mut flags_to_clear, MemoryChunk::INCREMENTAL_MARKING);
                }
            }
        }
        Self::SetFlagsNonExecutable(this, flags_to_set, flags_to_set);
        Self::ClearFlagsNonExecutable(this, flags_to_clear);
    }

    pub unsafe fn SetYoungGenerationPageFlags(this: *mut Self, marking_mode: MarkingMode) {
        let flags_to_set = Self::YoungGenerationPageFlags(marking_mode);
        let mut flags_to_clear = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        if marking_mode == marking_mode::kNoMarking {
            Flags_Flag_usize::op_or_assign(&raw mut flags_to_clear, MemoryChunk::POINTERS_FROM_HERE_ARE_INTERESTING);
            Flags_Flag_usize::op_or_assign(&raw mut flags_to_clear, MemoryChunk::INCREMENTAL_MARKING);
        }
        Self::SetFlagsNonExecutable(this, flags_to_set, flags_to_set);
        Self::ClearFlagsNonExecutable(this, flags_to_clear);
    }

    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        if !OS::HasLazyCommits() || BasePage::is_large(this as *const BasePage) {
            return BasePage::size(this as *const BasePage);
        }
        ActiveSystemPages::Size(
            (*this).active_system_pages_.op_arrow(),
            MemoryAllocator::GetCommitPageSizeBits() as usize,
        )
    }

    pub unsafe fn ReleaseAllocatedMemoryNeededForWritableChunk(this: *mut Self) {
        unique_ptr_ActiveSystemPages::reset(
            &raw mut (*this).active_system_pages_,
            std::ptr::null_mut::<ActiveSystemPages>(),
        );
        PossiblyEmptyBuckets::Release(&raw mut (*this).possibly_empty_buckets_);
        Self::ReleaseSlotSet(this, OLD_TO_NEW);
        Self::ReleaseSlotSet(this, OLD_TO_NEW_BACKGROUND);
        Self::ReleaseSlotSet(this, OLD_TO_OLD);
        Self::ReleaseSlotSet(this, TRUSTED_TO_CODE);
        Self::ReleaseSlotSet(this, OLD_TO_SHARED);
        Self::ReleaseSlotSet(this, TRUSTED_TO_TRUSTED);
        Self::ReleaseSlotSet(this, TRUSTED_TO_SHARED_TRUSTED);
        Self::ReleaseSlotSet(this, SURVIVOR_TO_EXTERNAL_POINTER);
        Self::ReleaseTypedSlotSet(this, OLD_TO_NEW);
        Self::ReleaseTypedSlotSet(this, OLD_TO_OLD);
        Self::ReleaseTypedSlotSet(this, OLD_TO_SHARED);
        if !BasePage::is_large(this as *const BasePage) {
            let page = this as *mut NormalPage;
            NormalPage::ReleaseFreeListCategories(page);
        }
    }

    pub unsafe fn ReleaseAllAllocatedMemory(this: *mut Self) {
        Self::ReleaseAllocatedMemoryNeededForWritableChunk(this);
    }

    pub unsafe fn AllocateSlotSet(this: *mut Self, type_: RememberedSetType) -> *mut SlotSet {
        let mut new_slot_set = SlotSet::Allocate(Self::BucketsInSlotSet(this));
        let old_slot_set = AsAtomicWord::AcquireRelease_CompareAndSwap_SlotSet_ptr(
            (&raw mut (*this).slot_set_ as *mut *mut SlotSet).offset(type_ as isize),
            std::ptr::null_mut::<SlotSet>(),
            new_slot_set,
        );
        if !old_slot_set.is_null() {
            BasicSlotSet_4::Delete(new_slot_set as *mut BasicSlotSet_4);
            new_slot_set = old_slot_set;
        }
        new_slot_set
    }

    pub unsafe fn ReleaseSlotSet(this: *mut Self, type_: RememberedSetType) {
        let slot_set = *(&raw mut (*this).slot_set_ as *mut *mut SlotSet).offset(type_ as isize);
        if !slot_set.is_null() {
            *(&raw mut (*this).slot_set_ as *mut *mut SlotSet).offset(type_ as isize) = std::ptr::null_mut::<SlotSet>();
            BasicSlotSet_4::Delete(slot_set as *mut BasicSlotSet_4);
        }
    }

    pub unsafe fn AllocateTypedSlotSet(this: *mut Self, type_: RememberedSetType) -> *mut TypedSlotSet {
        let mut typed_slot_set: *mut TypedSlotSet = rt::new_at(
            rt::operator_new(size_of::<TypedSlotSet>()) as *mut TypedSlotSet,
            TypedSlotSet::new(BasePage::ChunkAddress(this as *const BasePage)),
        );
        let old_value = AsAtomicWord::Release_CompareAndSwap_TypedSlotSet_ptr(
            (&raw mut (*this).typed_slot_set_ as *mut *mut TypedSlotSet).offset(type_ as isize),
            std::ptr::null_mut::<TypedSlotSet>(),
            typed_slot_set,
        );
        if !old_value.is_null() {
            if !typed_slot_set.is_null() {
                ((**(typed_slot_set as *const *const TypedSlotSet_vtable)).delete)(typed_slot_set);
            }
            typed_slot_set = old_value;
        }
        typed_slot_set
    }

    pub unsafe fn ReleaseTypedSlotSet(this: *mut Self, type_: RememberedSetType) {
        let typed_slot_set = *(&raw mut (*this).typed_slot_set_ as *mut *mut TypedSlotSet).offset(type_ as isize);
        if !typed_slot_set.is_null() {
            *(&raw mut (*this).typed_slot_set_ as *mut *mut TypedSlotSet).offset(type_ as isize) =
                std::ptr::null_mut::<TypedSlotSet>();
            if !typed_slot_set.is_null() {
                ((**(typed_slot_set as *const *const TypedSlotSet_vtable)).delete)(typed_slot_set);
            }
        }
    }

    pub unsafe fn ContainsAnySlots(this: *const Self) -> bool {
        for rs_type in 0..NUMBER_OF_REMEMBERED_SET_TYPES as i32 {
            if !(*(&raw const (*this).slot_set_ as *const *mut SlotSet).offset(rs_type as isize)).is_null()
                || !(*(&raw const (*this).typed_slot_set_ as *const *mut TypedSlotSet).offset(rs_type as isize))
                    .is_null()
            {
                return true;
            }
        }
        false
    }

    pub unsafe fn ComputeFreeListsLength(this: *mut Self) -> i32 {
        let mut length: i32 = 0;
        let mut cat: i32 = kFirstCategory;
        while cat <= FreeList::kLastCategory {
            length = length.wrapping_add(FreeListCategory::FreeListLength((*this).categories_.offset(cat as isize)));
            cat = cat.wrapping_add(1);
        }
        length
    }

    pub unsafe fn IsLivenessClear(this: *const Self) -> bool {
        rt::check!(
            !MarkingBitmap::IsClean(Self::marking_bitmap_const(this)) || Self::live_bytes(this) == 0,
            V8_Fatal,
            c"marking_bitmap()->IsClean() implies live_bytes() == 0"
        );
        MarkingBitmap::IsClean(Self::marking_bitmap_const(this))
    }

    pub unsafe fn SetFlagMaybeExecutable(this: *mut Self, flag: MemoryChunk_Flag) {
        if BasePage::is_executable(this as *const BasePage) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".as_ptr()));
            Self::SetFlagUnlocked(this, flag);
        } else {
            Self::SetFlagUnlocked(this, flag);
        }
    }

    pub unsafe fn ClearFlagMaybeExecutable(this: *mut Self, flag: MemoryChunk_Flag) {
        if BasePage::is_executable(this as *const BasePage) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Set a MemoryChunk flag in executable memory.".as_ptr()));
            Self::ClearFlagUnlocked(this, flag);
        } else {
            Self::ClearFlagUnlocked(this, flag);
        }
    }

    pub unsafe fn MarkNeverEvacuate(this: *mut Self) { BasePage::set_never_evacuate(this as *mut BasePage); }
}

pub type MarkingMode = i32;
pub mod marking_mode {
    pub const kNoMarking: i32 = 0;
    pub const kMinorMarking: i32 = 1;
    pub const kMajorMarking: i32 = 2;
}

pub type RememberedSetType = u32;
pub const OLD_TO_NEW: RememberedSetType = 0;
pub const OLD_TO_NEW_BACKGROUND: RememberedSetType = 1;
pub const OLD_TO_OLD: RememberedSetType = 2;
pub const OLD_TO_SHARED: RememberedSetType = 3;
pub const TRUSTED_TO_CODE: RememberedSetType = 4;
pub const TRUSTED_TO_TRUSTED: RememberedSetType = 5;
pub const TRUSTED_TO_SHARED_TRUSTED: RememberedSetType = 6;
pub const SURVIVOR_TO_EXTERNAL_POINTER: RememberedSetType = 7;
pub const NUMBER_OF_REMEMBERED_SET_TYPES: RememberedSetType = 8;

// A mutable page that represents a memory region owned by a specific space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutablePage {
    pub base: BasePage,
    // A single slot set for small pages (of size kPageSize) or an array of slot
    // set for large pages. In the latter case the number of entries in the array
    // is ceil(size() / kPageSize).
    pub slot_set_: [*mut SlotSet; 8],
    // A single slot set for small pages (of size kPageSize) or an array of slot
    // set for large pages. In the latter case the number of entries in the array
    // is ceil(size() / kPageSize).
    pub typed_slot_set_: [*mut TypedSlotSet; 8],
    // Used by the marker to keep track of the scanning progress in large objects
    // that have a progress tracker and are scanned in increments and
    // concurrently.
    pub marking_progress_tracker_: MarkingProgressTracker,
    // Count of bytes marked black on page. With sticky mark-bits, the counter
    // represents the size of the old objects allocated on the page. This is
    // handy, since this counter is then used when starting sweeping to set the
    // approximate allocated size on the space (before it gets refined due to
    // right/left-trimming or slack tracking).
    pub live_byte_count_: atomic_isize,
    pub concurrent_sweeping_: atomic_ConcurrentSweepingState,
    pub list_node_: ListNode_MutablePage,
    pub categories_: *mut FreeListCategory,
    pub possibly_empty_buckets_: PossiblyEmptyBuckets,
    // This also serves as indicator for whether a page is large. See constructor.
    pub active_system_pages_: unique_ptr_ActiveSystemPages,
    // Counts overall allocated LAB size on the page since the last GC. Used
    // only for new space pages.
    pub allocated_lab_size_: usize,
    // Counts the number of young gen GCs that a page survived in new space. This
    // counter is reset to 0 whenever the page is empty.
    pub age_in_new_space_: usize,
    pub trusted_main_thread_flags_: Flags_Flag_usize,
    pub marking_bitmap_: MarkingBitmap,
    pub mutex_: Mutex,
    pub object_mutex_: Mutex,
}

impl MutablePage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).object_mutex_);
        Mutex::dtor(&raw mut (*this).mutex_);
        unique_ptr_ActiveSystemPages::dtor(&raw mut (*this).active_system_pages_);
        PossiblyEmptyBuckets::dtor(&raw mut (*this).possibly_empty_buckets_);
        BasePage::dtor(this as *mut BasePage);
    }
}

pub type MutablePage_ConcurrentSweepingState = isize;
pub mod mutable_page_concurrent_sweeping_state {
    pub const kDone: isize = 0;
    pub const kPendingSweeping: isize = 1;
    pub const kPendingIteration: isize = 2;
    pub const kInProgress: isize = 3;
}

impl MutablePage {
    #[inline]
    pub unsafe fn GetCodeModificationPermission() -> PageAllocator_Permission {
        if (*v8_flags.p()).jitless.to_bool() { PageAllocator::kReadWrite } else { PageAllocator::kReadWriteExecute }
    }

    #[inline]
    pub unsafe fn IsOnlyOldOrMajorMarkingOn(this: *const Self) -> bool { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn BucketsInSlotSet(this: *const Self) -> usize {
        BasicSlotSet_4::BucketsForSize(BasePage::size(this as *const BasePage))
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex_ }

    #[inline]
    pub unsafe fn object_mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).object_mutex_ }

    #[inline]
    pub unsafe fn set_concurrent_sweeping_state(this: *mut Self, state: MutablePage_ConcurrentSweepingState) {
        atomic_ConcurrentSweepingState::op_assign(&raw mut (*this).concurrent_sweeping_, state);
    }

    #[inline]
    pub unsafe fn concurrent_sweeping_state(this: *mut Self) -> MutablePage_ConcurrentSweepingState {
        __atomic_base_ConcurrentSweepingState_0::load(
            &raw const (*this).concurrent_sweeping_.base,
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn SweepingDone(this: *const Self) -> bool {
        __atomic_base_ConcurrentSweepingState_0::to_ConcurrentSweepingState(
            &raw const (*this).concurrent_sweeping_.base,
        ) == mutable_page_concurrent_sweeping_state::kDone
    }

    #[inline]
    pub unsafe fn slot_set_0_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[0])
    }

    #[inline]
    pub unsafe fn slot_set_0_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[0] }

    #[inline]
    pub unsafe fn slot_set_1_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[1])
    }

    #[inline]
    pub unsafe fn slot_set_1_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[1] }

    #[inline]
    pub unsafe fn slot_set_2_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[2])
    }

    #[inline]
    pub unsafe fn slot_set_2_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[2] }

    #[inline]
    pub unsafe fn slot_set_3_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[3])
    }

    #[inline]
    pub unsafe fn slot_set_3_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[3] }

    #[inline]
    pub unsafe fn slot_set_7_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[7])
    }

    #[inline]
    pub unsafe fn slot_set_4_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[4])
    }

    #[inline]
    pub unsafe fn slot_set_4_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[4] }

    #[inline]
    pub unsafe fn slot_set_6_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[6])
    }

    #[inline]
    pub unsafe fn slot_set_6_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[6] }

    #[inline]
    pub unsafe fn slot_set_5_0(this: *mut Self) -> *mut SlotSet {
        AsAtomicWord::Acquire_Load_SlotSet_ptr(&raw mut (*this).slot_set_[5])
    }

    #[inline]
    pub unsafe fn slot_set_5_1(this: *mut Self) -> *mut SlotSet { (*this).slot_set_[5] }

    #[inline]
    pub unsafe fn typed_slot_set_0_0(this: *mut Self) -> *mut TypedSlotSet {
        AsAtomicWord::Acquire_Load_TypedSlotSet_ptr(&raw mut (*this).typed_slot_set_[0])
    }

    #[inline]
    pub unsafe fn typed_slot_set_0_1(this: *mut Self) -> *mut TypedSlotSet { (*this).typed_slot_set_[0] }

    #[inline]
    pub unsafe fn typed_slot_set_2_0(this: *mut Self) -> *mut TypedSlotSet {
        AsAtomicWord::Acquire_Load_TypedSlotSet_ptr(&raw mut (*this).typed_slot_set_[2])
    }

    #[inline]
    pub unsafe fn typed_slot_set_2_1(this: *mut Self) -> *mut TypedSlotSet { (*this).typed_slot_set_[2] }

    #[inline]
    pub unsafe fn typed_slot_set_3_0(this: *mut Self) -> *mut TypedSlotSet {
        AsAtomicWord::Acquire_Load_TypedSlotSet_ptr(&raw mut (*this).typed_slot_set_[3])
    }

    #[inline]
    pub unsafe fn ExtractSlotSet_0(this: *mut Self) -> *mut SlotSet {
        let slot_set: *mut SlotSet = (*this).slot_set_[0];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !slot_set.is_null() {
            (*this).slot_set_[0] = std::ptr::null_mut::<SlotSet>();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn ExtractSlotSet_1(this: *mut Self) -> *mut SlotSet {
        let slot_set: *mut SlotSet = (*this).slot_set_[1];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !slot_set.is_null() {
            (*this).slot_set_[1] = std::ptr::null_mut::<SlotSet>();
        }
        slot_set
    }

    #[inline]
    pub unsafe fn ExtractTypedSlotSet_0(this: *mut Self) -> *mut TypedSlotSet {
        let typed_slot_set: *mut TypedSlotSet = (*this).typed_slot_set_[0];
        // Conditionally reset to nullptr (instead of e.g. using std::exchange) to
        // avoid data races when transitioning from nullptr to nullptr.
        if !typed_slot_set.is_null() {
            (*this).typed_slot_set_[0] = std::ptr::null_mut::<TypedSlotSet>();
        }
        typed_slot_set
    }

    #[inline]
    pub unsafe fn marking_progress_tracker(this: *mut Self) -> *mut MarkingProgressTracker {
        &raw mut (*this).marking_progress_tracker_
    }

    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut Space { BasePage::owner(this as *const BasePage) as *mut Space }

    #[inline]
    pub unsafe fn list_node(this: *mut Self) -> *mut ListNode_MutablePage { &raw mut (*this).list_node_ }

    #[inline]
    pub unsafe fn possibly_empty_buckets(this: *mut Self) -> *mut PossiblyEmptyBuckets {
        &raw mut (*this).possibly_empty_buckets_
    }

    #[inline]
    pub unsafe fn IncreaseAllocatedLabSize(this: *mut Self, bytes: usize) {
        (*this).allocated_lab_size_ = (*this).allocated_lab_size_.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn DecreaseAllocatedLabSize(this: *mut Self, bytes: usize) {
        (*this).allocated_lab_size_ = (*this).allocated_lab_size_.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn AllocatedLabSize(this: *const Self) -> usize { (*this).allocated_lab_size_ }

    #[inline]
    pub unsafe fn IncrementAgeInNewSpace(this: *mut Self) {
        (*this).age_in_new_space_ = (*this).age_in_new_space_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn ResetAgeInNewSpace(this: *mut Self) { (*this).age_in_new_space_ = 0; }

    #[inline]
    pub unsafe fn AgeInNewSpace(this: *const Self) -> usize { (*this).age_in_new_space_ }

    #[inline]
    pub unsafe fn ResetAllocationStatistics(this: *mut Self) {
        BasePage::ResetAllocationStatistics(this as *mut BasePage);
        (*this).allocated_lab_size_ = 0;
    }

    #[inline]
    pub unsafe fn ResetAllocationStatisticsForPromotedPage(this: *mut Self) {
        (*this).base.allocated_bytes_ = Self::live_bytes(this);
        (*this).base.wasted_memory_ =
            BasePage::area_size(this as *const BasePage).wrapping_sub((*this).base.allocated_bytes_);
        (*this).allocated_lab_size_ = 0;
    }

    #[inline]
    pub unsafe fn marking_bitmap(this: *mut Self) -> *mut MarkingBitmap { &raw mut (*this).marking_bitmap_ }

    #[inline]
    pub unsafe fn marking_bitmap_const(this: *const Self) -> *const MarkingBitmap { &raw const (*this).marking_bitmap_ }

    #[inline]
    pub unsafe fn live_bytes(this: *const Self) -> usize {
        __atomic_base_isize_0::load(&raw const (*this).live_byte_count_.base.base, memory_order_relaxed) as usize
    }

    #[inline]
    pub unsafe fn SetLiveBytes(this: *mut Self, value: usize) {
        __atomic_base_isize_0::store(&raw mut (*this).live_byte_count_.base.base, value as isize, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn IncrementLiveBytesAtomically(this: *mut Self, diff: isize) {
        __atomic_base_isize_1::fetch_add(&raw mut (*this).live_byte_count_.base, diff, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn set_slot_set_0_1(this: *mut Self, slot_set: *mut SlotSet) {
        if 1 == access_mode::ATOMIC {
            AsAtomicWord::Release_Store_SlotSet_ptr(&raw mut (*this).slot_set_[0], slot_set);
            return;
        }
        (*this).slot_set_[0] = slot_set;
    }

    #[inline]
    pub unsafe fn set_slot_set_1_1(this: *mut Self, slot_set: *mut SlotSet) {
        if 1 == access_mode::ATOMIC {
            AsAtomicWord::Release_Store_SlotSet_ptr(&raw mut (*this).slot_set_[1], slot_set);
            return;
        }
        (*this).slot_set_[1] = slot_set;
    }

    #[inline]
    pub unsafe fn set_typed_slot_set_0_1(this: *mut Self, typed_slot_set: *mut TypedSlotSet) {
        if 1 == access_mode::ATOMIC {
            AsAtomicWord::Release_Store_TypedSlotSet_ptr(&raw mut (*this).typed_slot_set_[0], typed_slot_set);
            return;
        }
        (*this).typed_slot_set_[0] = typed_slot_set;
    }

    #[inline]
    pub unsafe fn MarkingBitmapOffset() -> isize { offset_of!(Self, marking_bitmap_) as isize }

    #[inline]
    pub unsafe fn SlotSetOffset(remembered_set_type: RememberedSetType) -> isize {
        offset_of!(Self, slot_set_)
            .wrapping_add(size_of::<*mut rt::c_void>().wrapping_mul(remembered_set_type as usize)) as isize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_MutablePage {
    pub _empty: u8,
}

impl CastTraits_MutablePage {
    #[inline]
    pub unsafe fn AllowFrom(page: *const BasePage) -> bool { BasePage::IsMutablePage(page) }
}

// Define special hash function for chunk pointers, to be used with std data
// structures, e.g. std::unordered_set<MutablePage*, base::hash<MutablePage*>
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MutablePage_ptr {
    pub _empty: u8,
}
