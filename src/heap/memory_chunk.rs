// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-inl.h, src/heap/memory-chunk.cc, src/heap/memory-chunk.h

use crate::include::v8_internal::{kPtrComprCageBaseAlignment, kPtrComprCageReservationSize};
use crate::src::base::atomicops::SeqCst_MemoryFence;
use crate::src::base::build_config::kPageSizeBits;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_5d25d, base_CmpEQImpl_T_T_424_ff5e1};
use crate::src::common::globals::{kClearedWeakHeapObjectLower32, kContiguousReadOnlySpaceMask};
use crate::src::common::ptr_compr::{MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::flags::{op_and, op_and_Flags_Flag_usize_ref};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::init::isolate_group::{IsolateGroup, IsolateGroup_BasePageTableEntry};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::allocation::VirtualMemoryCage;
use rt::offset_of;

impl MemoryChunk {
    // Include the non-inl header before the rest of the headers.

    /// LINT.IfChange(BasePageFromMemoryChunk)
    pub unsafe fn MetadataImpl_0(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        let metadata_pointer_table = IsolateGroup::metadata_pointer_table(IsolateGroup::current());
        let metadata_entry = *metadata_pointer_table
            .add((*this).metadata_index_ as usize & MemoryChunkConstants::kMetadataPointerTableSizeMask);
        let metadata = metadata_entry.metadata();
        // Check that the Metadata belongs to this Chunk, since an attacker with write
        // inside the sandbox could've swapped the index. This should be a
        // `SBXCHECK_EQ()` which doesn't currently work as we don't allow nesting of
        // DisallowSandboxAccess in AllowSandboxAccess scopes. There's no sandbox
        // access in the condition so this replacement is fine.
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Self>(BasePage::Chunk(metadata), this);
        rt::check!(_cmp, V8_Fatal, c"metadata->Chunk() == this");
        metadata
    }

    pub unsafe fn MetadataImpl_1(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        let metadata_pointer_table = IsolateGroup::metadata_pointer_table(IsolateGroup::current());
        let metadata_entry = *metadata_pointer_table
            .add((*this).metadata_index_ as usize & MemoryChunkConstants::kMetadataPointerTableSizeMask);
        metadata_entry.CheckIfMetadataAccessibleFromIsolate(isolate);
        let metadata = metadata_entry.metadata();
        // Check that the Metadata belongs to this Chunk, since an attacker with write
        // inside the sandbox could've swapped the index. This should be a
        // `SBXCHECK_EQ()` which doesn't currently work as we don't allow nesting of
        // DisallowSandboxAccess in AllowSandboxAccess scopes. There's no sandbox
        // access in the condition so this replacement is fine.
        let _cmp = base_CmpEQImpl_T_T_424_5d25d::<Self>(BasePage::Chunk(metadata), this);
        rt::check!(_cmp, V8_Fatal, c"metadata->Chunk() == this");
        metadata
    }

    #[inline(always)]
    pub unsafe fn Metadata_Isolate_ptr(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        Self::MetadataImpl_1(this, isolate)
    }

    #[inline(always)]
    pub unsafe fn Metadata_Isolate_ptr_const(this: *const Self, isolate: *const Isolate) -> *const BasePage {
        Self::Metadata_Isolate_ptr(this as *mut Self, isolate)
    }

    #[inline(always)]
    pub unsafe fn Metadata(this: *mut Self) -> *mut BasePage { Self::MetadataImpl_1(this, Isolate::Current()) }

    #[inline(always)]
    pub unsafe fn MetadataNoIsolateCheck(this: *mut Self) -> *mut BasePage {
        Self::MetadataImpl_0(this, std::ptr::null::<Isolate>())
    }

    #[inline(always)]
    pub unsafe fn MetadataNoIsolateCheck_const(this: *const Self) -> *const BasePage {
        Self::MetadataImpl_0(this as *mut Self, std::ptr::null::<Isolate>())
    }

    #[inline(always)]
    pub unsafe fn IsEvacuationCandidate(this: *const Self) -> bool { Self::IsFlagSet(this, Self::EVACUATION_CANDIDATE) }

    #[inline(always)]
    pub unsafe fn InReadOnlySpace(this: *const Self) -> bool {
        // This is needed because TSAN does not process the memory fence
        // emitted after page initialization.
        let ro_via_address = (this as usize & kContiguousReadOnlySpaceMask) == 0;
        ro_via_address
    }
}

// This check is here to ensure that the lower 32 bits of any real heap object
// can't overlap with the lower 32 bits of cleared weak reference value and
// therefore it's enough to compare only the lower 32 bits of a
// Tagged<MaybeObject> in order to figure out if it's a cleared weak reference
// or not.
const _: () = assert!(kClearedWeakHeapObjectLower32 > 0);

const _: () = assert!((kClearedWeakHeapObjectLower32 as usize) < size_of::<MemoryChunk>());

impl MemoryChunk {
    pub unsafe fn ctor(this: *mut Self, flags: Flags<MemoryChunk_Flag>, metadata: *mut BasePage) {
        (*this).untrusted_main_thread_flags_ = flags;
        let metadata_index = Self::MetadataTableIndex(Self::address(this));
        let metadata_pointer_table = Self::MetadataTableAddress();
        IsolateGroup_BasePageTableEntry::SetMetadata(
            metadata_pointer_table.offset(metadata_index as isize),
            metadata,
            Isolate::FromHeap(BasePage::heap(metadata)),
        );
        (*this).metadata_index_ = metadata_index;
    }

    pub unsafe fn ClearMetadataPointer(metadata: *mut BasePage) {
        let metadata_index = Self::MetadataTableIndex(BasePage::ChunkAddress(metadata));
        let metadata_pointer_table = Self::MetadataTableAddress();
        let chunk_metadata = metadata_pointer_table.offset(metadata_index as isize);
        if (*chunk_metadata).metadata().is_null() {
            return;
        }
        let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<BasePage>((*chunk_metadata).metadata(), metadata);
        rt::check!(_cmp, V8_Fatal, c"chunk_metadata.metadata() == metadata");
        IsolateGroup_BasePageTableEntry::SetMetadata(
            metadata_pointer_table.offset(metadata_index as isize),
            std::ptr::null_mut::<BasePage>(),
            std::ptr::null_mut::<Isolate>(),
        );
    }

    pub unsafe fn MetadataTableIndex(chunk_address: usize) -> u32 {
        let index: u32 = if V8HeapCompressionSchemeImpl::<MainCage>::GetPtrComprCageBaseAddress(chunk_address)
            == V8HeapCompressionSchemeImpl::<MainCage>::internal_base_690a9()
        {
            const { assert!(kPtrComprCageReservationSize == kPtrComprCageBaseAlignment) };
            let offset = V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(chunk_address);
            (MemoryChunkConstants::kMainCageMetadataOffset as u32).wrapping_add(offset >> kPageSizeBits)
        } else if VirtualMemoryCage::region(IsolateGroup::GetTrustedPtrComprCage(IsolateGroup::current()))
            .contains(chunk_address)
        {
            let offset = V8HeapCompressionSchemeImpl::<TrustedCage>::CompressAny(chunk_address);
            (MemoryChunkConstants::kTrustedSpaceMetadataOffset as u32).wrapping_add(offset >> kPageSizeBits)
        } else {
            let code_range = IsolateGroup::GetCodeRange(IsolateGroup::current());
            let offset =
                chunk_address.wrapping_sub(VirtualMemoryCage::base(code_range as *const VirtualMemoryCage)) as u32;
            (MemoryChunkConstants::kCodeRangeMetadataOffset as u32).wrapping_add(offset >> kPageSizeBits)
        };
        index
    }

    /// Flags are stored in the page header and are not safe to rely on for sandbox
    /// checks. This alternative version will check if the page is read-only
    /// without relying on the inline flag.
    pub unsafe fn SandboxSafeInReadOnlySpace(this: *const Self) -> bool {
        // With contiguous read-only space the fact that memory is read-only is based
        // on its address and there's no way to corrupt that.
        Self::InReadOnlySpace(this)
    }

    /// Emits a memory barrier. For TSAN builds the other thread needs to perform
    /// MemoryChunk::SynchronizedLoad() to simulate the barrier.
    pub unsafe fn InitializationMemoryFence(this: *mut Self) { SeqCst_MemoryFence(); }
}

/// A chunk of memory of any size.
///
/// For the purpose of the V8 sandbox the chunk can reside in either trusted or
/// untrusted memory. Most information can actually be found on the corresponding
/// metadata object that can be retrieved via `Metadata()` and its friends.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunk {
    /// Flags that are only mutable from the main thread when no concurrent
    /// component (e.g. marker, sweeper, compilation, allocation) is running.
    ///
    /// For the purpose of the V8 sandbox these flags can generally not be trusted.
    /// Only when the chunk is known to live in trusted space the flags are assumed
    /// to be safe from modification.
    pub untrusted_main_thread_flags_: Flags<MemoryChunk_Flag>,
    pub metadata_index_: u32,
}

/// Memory chunk flags that for sandbox builds can be corrupted. Users of these
/// flags need to assume that the flags are inconsistent. In practice, only
/// flags that are required for fast paths should be kept here. All other flags
/// should be placed on the trusted counterparts, e.g. `BasePage`.
///
/// TODO(429538831): Replace the flags in here with their trusted counterparts
/// as much as performance allows.
pub type MemoryChunk_Flag = usize;
impl MemoryChunk {
    pub const NO_FLAGS: MemoryChunk_Flag = 0;
    /// Chunk belongs to the writeable shared space.
    pub const IN_WRITABLE_SHARED_SPACE: MemoryChunk_Flag = 1 << 0;
    /// These two flags are used in the write barrier to catch "interesting"
    /// references.
    pub const POINTERS_TO_HERE_ARE_INTERESTING: MemoryChunk_Flag = 1 << 1;
    pub const POINTERS_FROM_HERE_ARE_INTERESTING: MemoryChunk_Flag = 1 << 2;
    /// Chunk in the from-space or a young large page that was not scavenged
    /// yet.
    pub const FROM_PAGE: MemoryChunk_Flag = 1 << 3;
    /// Chunk in the to-space or a young large page that was scavenged.
    pub const TO_PAGE: MemoryChunk_Flag = 1 << 4;
    /// Indicates whether incremental marking is currently enabled.
    pub const INCREMENTAL_MARKING: MemoryChunk_Flag = 1 << 5;
    /// Chunk was allocated during major incremental marking. Only contains old
    /// objects.
    pub const BLACK_ALLOCATED: MemoryChunk_Flag = 1 << 6;
    /// The chunk represents a large chunk of non-uniform size.
    pub const LARGE_PAGE: MemoryChunk_Flag = 1 << 7;
    /// The chunk was selected as evacuation candidate, meaning that objects on
    /// this chunk are being relocated.
    pub const EVACUATION_CANDIDATE: MemoryChunk_Flag = 1 << 8;
    /// The chunk is in the new space of the young generation and already
    /// survived at least one garbage collection cycle.
    pub const NEW_SPACE_BELOW_AGE_MARK: MemoryChunk_Flag = 1 << 9;

    pub const kAllFlagsMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: usize::MAX, _of: std::marker::PhantomData };

    pub const kPointersToHereAreInterestingMask: Flags<MemoryChunk_Flag> = Flags::<MemoryChunk_Flag, usize> {
        mask_: Self::POINTERS_TO_HERE_ARE_INTERESTING,
        _of: std::marker::PhantomData,
    };

    pub const kPointersFromHereAreInterestingMask: Flags<MemoryChunk_Flag> = Flags::<MemoryChunk_Flag, usize> {
        mask_: Self::POINTERS_FROM_HERE_ARE_INTERESTING,
        _of: std::marker::PhantomData,
    };

    pub const kEvacuationCandidateMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: Self::EVACUATION_CANDIDATE, _of: std::marker::PhantomData };

    pub const kIsInYoungGenerationMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: 24, _of: std::marker::PhantomData };

    pub const kIsLargePageMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: Self::LARGE_PAGE, _of: std::marker::PhantomData };

    pub const kInSharedHeap: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: Self::IN_WRITABLE_SHARED_SPACE, _of: std::marker::PhantomData };

    pub const kIncrementalMarking: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: Self::INCREMENTAL_MARKING, _of: std::marker::PhantomData };

    pub const kSkipEvacuationSlotsRecordingMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: 280, _of: std::marker::PhantomData };

    pub const kIsBlackAllocatedOrWriteableSharedMask: Flags<MemoryChunk_Flag> =
        Flags::<MemoryChunk_Flag, usize> { mask_: 65, _of: std::marker::PhantomData };

    #[inline]
    pub unsafe fn BaseAddress(a: usize) -> usize {
        // LINT.IfChange
        // If this changes, we also need to update
        // - CodeStubAssembler::MemoryChunkFromAddress
        // - MacroAssembler::MemoryChunkHeaderFromObject
        // - AssemblerOpInterface::MemoryChunkFromAddress
        a & !Self::kAlignmentMask as usize
    }

    #[inline(always)]
    pub unsafe fn IsAligned(address: usize) -> bool { (address & Self::kAlignmentMask as usize) == 0 }

    #[inline]
    pub unsafe fn GetAlignmentForAllocation() -> isize { Self::kAlignment }

    /// The macro and code stub assemblers need access to the alignment mask to
    /// implement functionality from this class. In particular, this is used to
    /// implement the header lookups and to calculate the object offsets in the
    /// page.
    #[inline]
    pub unsafe fn GetAlignmentMaskForAssembler() -> isize { Self::kAlignmentMask }

    #[inline]
    pub unsafe fn AddressToOffset(address: usize) -> u32 { (address as u32 as isize & Self::kAlignmentMask) as u32 }

    #[inline(always)]
    pub unsafe fn FromAddress(addr: usize) -> *mut Self { Self::BaseAddress(addr) as *mut Self }

    #[inline(always)]
    pub unsafe fn FromHeapObject<HeapObject: Copy>(object: internal_Tagged_c3d49<HeapObject>) -> *mut Self {
        Self::FromAddress(object.base.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn FromHeapObject_HeapObject(object: Tagged_HeapObject) -> *mut Self {
        Self::FromAddress(object.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn address(this: *const Self) -> usize { this as usize }

    #[inline(always)]
    pub unsafe fn IsMarking(this: *const Self) -> bool { Self::IsFlagSet(this, Self::INCREMENTAL_MARKING) }

    #[inline(always)]
    pub unsafe fn InWritableSharedSpace(this: *const Self) -> bool {
        Self::IsFlagSet(this, Self::IN_WRITABLE_SHARED_SPACE)
    }

    #[inline(always)]
    pub unsafe fn IsBlackAllocated(this: *const Self) -> bool { Self::IsFlagSet(this, Self::BLACK_ALLOCATED) }

    #[inline(always)]
    pub unsafe fn IsBlackAllocatedOrWritableShared(self) -> bool {
        op_and_Flags_Flag_usize_ref(self.GetFlags(), Self::kIsBlackAllocatedOrWriteableSharedMask).to_usize() != 0
    }

    #[inline(always)]
    pub unsafe fn ContainsOnlyOldObjects(self) -> bool { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline(always)]
    pub unsafe fn InYoungGeneration(self) -> bool {
        let kYoungGenerationMask = Self::FROM_PAGE | Self::TO_PAGE;
        (self.GetFlags().to_usize() & kYoungGenerationMask) != 0
    }

    /// Checks whether chunk is either in young gen or shared heap.
    #[inline(always)]
    pub unsafe fn IsYoungOrSharedChunk(self) -> bool {
        let kYoungOrSharedChunkMask = Self::FROM_PAGE | Self::TO_PAGE | Self::IN_WRITABLE_SHARED_SPACE;
        (self.GetFlags().to_usize() & kYoungOrSharedChunkMask) != 0
    }

    #[inline]
    pub unsafe fn ShouldSkipEvacuationSlotRecording(self) -> bool {
        op_and_Flags_Flag_usize_ref(self.GetFlags(), Self::kSkipEvacuationSlotsRecordingMask).to_usize() != 0
    }

    #[inline]
    pub unsafe fn IsFromPage(this: *const Self) -> bool { Self::IsFlagSet(this, Self::FROM_PAGE) }

    #[inline]
    pub unsafe fn IsToPage(this: *const Self) -> bool { Self::IsFlagSet(this, Self::TO_PAGE) }

    #[inline]
    pub unsafe fn IsLargePage(this: *const Self) -> bool { Self::IsFlagSet(this, Self::LARGE_PAGE) }

    #[inline]
    pub unsafe fn InNewSpace(this: *const Self) -> bool { (*this).InYoungGeneration() && !Self::IsLargePage(this) }

    #[inline]
    pub unsafe fn InNewSpaceBelowAgeMark(this: *const Self) -> bool {
        Self::IsFlagSet(this, Self::NEW_SPACE_BELOW_AGE_MARK)
    }

    #[inline]
    pub unsafe fn InNewLargeObjectSpace(this: *const Self) -> bool {
        (*this).InYoungGeneration() && Self::IsLargePage(this)
    }

    #[inline]
    pub unsafe fn IsOnlyOldOrMajorMarkingOn(self) -> bool { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn PointersToHereAreInteresting(this: *const Self) -> bool {
        Self::IsFlagSet(this, Self::POINTERS_TO_HERE_ARE_INTERESTING)
    }

    #[inline]
    pub unsafe fn PointersFromHereAreInteresting(this: *const Self) -> bool {
        Self::IsFlagSet(this, Self::POINTERS_FROM_HERE_ARE_INTERESTING)
    }

    #[inline]
    pub unsafe fn Offset(this: *const Self, addr: usize) -> usize { addr.wrapping_sub(Self::address(this)) }

    #[inline]
    pub unsafe fn OffsetMaybeOutOfRange(this: *const Self, addr: usize) -> usize { Self::Offset(this, addr) }

    /// Keep offsets and masks private to only expose them with matching friend
    /// declarations.
    #[inline]
    pub unsafe fn FlagsOffset() -> isize { offset_of!(Self, untrusted_main_thread_flags_) as isize }

    pub const kAlignment: isize = (1usize << kPageSizeBits) as isize;

    pub const kAlignmentMask: isize = Self::kAlignment - 1;

    #[inline]
    pub unsafe fn MetadataIndexOffset() -> isize { offset_of!(Self, metadata_index_) as isize }

    #[inline(always)]
    pub unsafe fn MetadataTableAddress() -> *mut IsolateGroup_BasePageTableEntry {
        IsolateGroup::metadata_pointer_table(IsolateGroup::current())
    }

    #[inline(always)]
    pub unsafe fn GetFlags(self) -> Flags<MemoryChunk_Flag> { self.untrusted_main_thread_flags_ }

    #[inline(always)]
    pub unsafe fn IsFlagSet(this: *const Self, flag: MemoryChunk_Flag) -> bool {
        op_and((*this).untrusted_main_thread_flags_, flag).to_usize() != 0
    }
}

#[inline]
pub unsafe fn op_or(lhs: MemoryChunk_Flag, rhs: MemoryChunk_Flag) -> Flags<MemoryChunk_Flag> {
    crate::src::copies::base::flags::op_or(<Flags<MemoryChunk_Flag>>::base_new_T_a7beb(lhs), rhs)
}

#[inline]
pub unsafe fn op_not(val: MemoryChunk_Flag) -> Flags<MemoryChunk_Flag> {
    <Flags<MemoryChunk_Flag>>::base_new_T_a7beb(val).base_op_not_const_9e93c()
}

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g.
/// std::unordered_set<MemoryChunk*, base::hash<MemoryChunk*>
/// This hash function discards the trailing zero bits (chunk alignment).
/// Notice that, when pointer compression is enabled, it also discards the
/// cage base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_MemoryChunk_ptr {
    pub _empty: u8,
}

impl hash_const_MemoryChunk_ptr {
    #[inline(always)]
    pub unsafe fn call(self, chunk: *const MemoryChunk) -> usize { (chunk as usize as u32 >> kPageSizeBits) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_MemoryChunk_ptr {
    pub _empty: u8,
}

impl hash_MemoryChunk_ptr {
    #[inline(always)]
    pub unsafe fn call(self, chunk: *mut MemoryChunk) -> usize { rt::zeroed!(hash_const_MemoryChunk_ptr).call(chunk) }
}
