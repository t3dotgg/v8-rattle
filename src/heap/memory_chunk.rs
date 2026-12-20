// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-inl.h, src/heap/memory-chunk.cc, src/heap/memory-chunk.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::{PTR_COMPR_CAGE_BASE_ALIGNMENT, PTR_COMPR_CAGE_RESERVATION_SIZE};
use crate::src::base::flags;
use crate::src::base::atomicops::seq_cst_memory_fence;
use crate::src::base::build_config::PAGE_SIZE_BITS;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashing::Call;
use crate::src::base::logging::{cmp_eq_impl_ptr_5, unreachable, v8_fatal};
use crate::src::common::globals::{CLEARED_WEAK_HEAP_OBJECT_LOWER32, CONTIGUOUS_READ_ONLY_SPACE_MASK};
use crate::src::common::ptr_compr::{TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::copies::base::flags::bitand_memory_chunk_flag;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::init::isolate_group::{BasePageTableEntry, IsolateGroup};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::utils::allocation::VirtualMemoryCage;
use rt::offset_of;

/// A chunk of memory of any size.
///
/// For the purpose of the V8 sandbox the chunk can reside in either trusted or
/// untrusted memory. Most information can actually be found on the corresponding
/// metadata object that can be retrieved via `metadata()` and its friends.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunk {
    /// Flags that are only mutable from the main thread when no concurrent
    /// component (e.g. marker, sweeper, compilation, allocation) is running.
    ///
    /// For the purpose of the V8 sandbox these flags can generally not be trusted.
    /// Only when the chunk is known to live in trusted space the flags are assumed
    /// to be safe from modification.
    pub untrusted_main_thread_flags: Flags<MemoryChunkFlag, usize>,
    pub metadata_index: u32,
}

/// Memory chunk flags that for sandbox builds can be corrupted. Users of these
/// flags need to assume that the flags are inconsistent. In practice, only
/// flags that are required for fast paths should be kept here. All other flags
/// should be placed on the trusted counterparts, e.g. `BasePage`.
///
/// TODO(429538831): Replace the flags in here with their trusted counterparts
/// as much as performance allows.
#[repr(u64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryChunkFlag {
    NO_FLAGS = 0,
    /// Chunk belongs to the writeable shared space.
    IN_WRITABLE_SHARED_SPACE = 1,
    /// These two flags are used in the write barrier to catch "interesting"
    /// references.
    POINTERS_TO_HERE_ARE_INTERESTING = 2,
    POINTERS_FROM_HERE_ARE_INTERESTING = 4,
    /// Chunk in the from-space or a young large page that was not scavenged
    /// yet.
    FROM_PAGE = 8,
    /// Chunk in the to-space or a young large page that was scavenged.
    TO_PAGE = 16,
    /// Indicates whether incremental marking is currently enabled.
    INCREMENTAL_MARKING = 32,
    /// Chunk was allocated during major incremental marking. Only contains old
    /// objects.
    BLACK_ALLOCATED = 64,
    /// The chunk represents a large chunk of non-uniform size.
    LARGE_PAGE = 128,
    /// The chunk was selected as evacuation candidate, meaning that objects on
    /// this chunk are being relocated.
    EVACUATION_CANDIDATE = 256,
    /// The chunk is in the new space of the young generation and already
    /// survived at least one garbage collection cycle.
    NEW_SPACE_BELOW_AGE_MARK = 512,
}

impl MemoryChunk {
    pub const ALL_FLAGS_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> { mask: usize::MAX, _of: PhantomData };

    pub const POINTERS_TO_HERE_ARE_INTERESTING_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> {
            mask: MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING as usize,
            _of: PhantomData,
        };

    pub const POINTERS_FROM_HERE_ARE_INTERESTING_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> {
            mask: MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING as usize,
            _of: PhantomData,
        };

    pub const EVACUATION_CANDIDATE_MASK: Flags<MemoryChunkFlag, usize> = Flags::<MemoryChunkFlag, usize, usize> {
        mask: MemoryChunkFlag::EVACUATION_CANDIDATE as usize,
        _of: PhantomData,
    };

    pub const IS_IN_YOUNG_GENERATION_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> { mask: 24, _of: PhantomData };

    pub const IS_LARGE_PAGE_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> { mask: MemoryChunkFlag::LARGE_PAGE as usize, _of: PhantomData };

    pub const IN_SHARED_HEAP: Flags<MemoryChunkFlag, usize> = Flags::<MemoryChunkFlag, usize, usize> {
        mask: MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize,
        _of: PhantomData,
    };

    pub const INCREMENTAL_MARKING: Flags<MemoryChunkFlag, usize> = Flags::<MemoryChunkFlag, usize, usize> {
        mask: MemoryChunkFlag::INCREMENTAL_MARKING as usize,
        _of: PhantomData,
    };

    pub const SKIP_EVACUATION_SLOTS_RECORDING_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> { mask: 280, _of: PhantomData };

    pub const IS_BLACK_ALLOCATED_OR_WRITEABLE_SHARED_MASK: Flags<MemoryChunkFlag, usize> =
        Flags::<MemoryChunkFlag, usize, usize> { mask: 65, _of: PhantomData };

    #[inline]
    pub unsafe fn base_address(a: usize) -> usize {
        // LINT.IfChange
        // If this changes, we also need to update
        // - CodeStubAssembler::memory_chunk_from_address
        // - MacroAssembler::memory_chunk_header_from_object
        // - AssemblerOpInterface::memory_chunk_from_address
        a & !Self::ALIGNMENT_MASK as usize
    }

    #[inline(always)]
    pub unsafe fn is_aligned(address: usize) -> bool { (address & Self::ALIGNMENT_MASK as usize) == 0 }

    #[inline]
    pub unsafe fn get_alignment_for_allocation() -> isize { Self::ALIGNMENT }

    /// The macro and code stub assemblers need access to the alignment mask to
    /// implement functionality from this class. In particular, this is used to
    /// implement the header lookups and to calculate the object offsets in the
    /// page.
    #[inline]
    pub unsafe fn get_alignment_mask_for_assembler() -> isize { Self::ALIGNMENT_MASK }

    #[inline]
    pub unsafe fn address_to_offset(address: usize) -> u32 { (address as u32 as isize & Self::ALIGNMENT_MASK) as u32 }

    #[inline(always)]
    pub unsafe fn from_address(addr: usize) -> *mut Self { Self::base_address(addr) as *mut Self }

    #[inline(always)]
    pub unsafe fn from_heap_object<HeapObject: Copy>(object: Tagged<HeapObject>) -> *mut Self {
        Self::from_address(object.base.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn from_heap_object_heap_object(object: TaggedHeapObject) -> *mut Self {
        Self::from_address(object.base.ptr())
    }

    #[inline(always)]
    pub unsafe fn address(this: *const Self) -> usize { this as usize }

    #[inline(always)]
    pub unsafe fn is_marking(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::INCREMENTAL_MARKING)
    }

    #[inline(always)]
    pub unsafe fn in_writable_shared_space(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE)
    }

    #[inline(always)]
    pub unsafe fn is_black_allocated(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::BLACK_ALLOCATED)
    }

    #[inline(always)]
    pub unsafe fn is_black_allocated_or_writable_shared(self) -> bool {
        bitand_memory_chunk_flag(self.get_flags(), Self::IS_BLACK_ALLOCATED_OR_WRITEABLE_SHARED_MASK).to_mask_type()
            != 0
    }

    #[inline(always)]
    pub unsafe fn contains_only_old_objects(self) -> bool { unreachable!() }

    #[inline(always)]
    pub unsafe fn in_young_generation(self) -> bool {
        let young_generation_mask = MemoryChunkFlag::FROM_PAGE as usize | MemoryChunkFlag::TO_PAGE as usize;
        (self.get_flags().to_mask_type() & young_generation_mask) != 0
    }

    /// Checks whether chunk is either in young gen or shared heap.
    #[inline(always)]
    pub unsafe fn is_young_or_shared_chunk(self) -> bool {
        let young_or_shared_chunk_mask = MemoryChunkFlag::FROM_PAGE as usize
            | MemoryChunkFlag::TO_PAGE as usize
            | MemoryChunkFlag::IN_WRITABLE_SHARED_SPACE as usize;
        (self.get_flags().to_mask_type() & young_or_shared_chunk_mask) != 0
    }

    #[inline]
    pub unsafe fn should_skip_evacuation_slot_recording(self) -> bool {
        bitand_memory_chunk_flag(self.get_flags(), Self::SKIP_EVACUATION_SLOTS_RECORDING_MASK).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn is_from_page(this: *const Self) -> bool { Self::is_flag_set(this, MemoryChunkFlag::FROM_PAGE) }

    #[inline]
    pub unsafe fn is_to_page(this: *const Self) -> bool { Self::is_flag_set(this, MemoryChunkFlag::TO_PAGE) }

    #[inline]
    pub unsafe fn is_large_page(this: *const Self) -> bool { Self::is_flag_set(this, MemoryChunkFlag::LARGE_PAGE) }

    #[inline]
    pub unsafe fn in_new_space(this: *const Self) -> bool {
        (*this).in_young_generation() && !Self::is_large_page(this)
    }

    #[inline]
    pub unsafe fn in_new_space_below_age_mark(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::NEW_SPACE_BELOW_AGE_MARK)
    }

    #[inline]
    pub unsafe fn in_new_large_object_space(this: *const Self) -> bool {
        (*this).in_young_generation() && Self::is_large_page(this)
    }

    #[inline]
    pub unsafe fn is_only_old_or_major_marking_on(self) -> bool { unreachable!() }

    #[inline]
    pub unsafe fn pointers_to_here_are_interesting(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::POINTERS_TO_HERE_ARE_INTERESTING)
    }

    #[inline]
    pub unsafe fn pointers_from_here_are_interesting(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::POINTERS_FROM_HERE_ARE_INTERESTING)
    }

    #[inline]
    pub unsafe fn offset(this: *const Self, addr: usize) -> usize { addr.wrapping_sub(Self::address(this)) }

    #[inline]
    pub unsafe fn offset_maybe_out_of_range(this: *const Self, addr: usize) -> usize { Self::offset(this, addr) }

    /// Keep offsets and masks private to only expose them with matching friend
    /// declarations.
    #[inline]
    pub unsafe fn flags_offset() -> isize { offset_of!(Self, untrusted_main_thread_flags) as isize }

    pub const ALIGNMENT: isize = (1usize << PAGE_SIZE_BITS) as isize;

    pub const ALIGNMENT_MASK: isize = Self::ALIGNMENT - 1;

    #[inline]
    pub unsafe fn metadata_index_offset() -> isize { offset_of!(Self, metadata_index) as isize }

    #[inline(always)]
    pub unsafe fn metadata_table_address() -> *mut BasePageTableEntry {
        IsolateGroup::metadata_pointer_table(IsolateGroup::current())
    }

    #[inline(always)]
    pub unsafe fn get_flags(self) -> Flags<MemoryChunkFlag, usize> { self.untrusted_main_thread_flags }

    #[inline(always)]
    pub unsafe fn is_flag_set(this: *const Self, flag: MemoryChunkFlag) -> bool {
        bitand_4((*this).untrusted_main_thread_flags, flag).to_mask_type() != 0
    }
}

#[inline]
pub unsafe fn bitor(lhs: MemoryChunkFlag, rhs: MemoryChunkFlag) -> Flags<MemoryChunkFlag, usize> {
    flags::bitor(<Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(lhs), rhs)
}

#[inline]
pub unsafe fn bitnot(val: MemoryChunkFlag) -> Flags<MemoryChunkFlag, usize> {
    <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(val).bitnot()
}

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g.
/// std::unordered_set<MemoryChunk*, base::hash<MemoryChunk*>
/// This hash function discards the trailing zero bits (chunk alignment).
/// Notice that, when pointer compression is enabled, it also discards the
/// cage base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashMemoryChunk {
    pub _empty: u8,
}

impl HashMemoryChunk {
    #[inline(always)]
    pub unsafe fn call(self, chunk: *const MemoryChunk) -> usize { (chunk as usize as u32 >> PAGE_SIZE_BITS) as usize }
}

rt::forward!(HashMemoryChunk as Call<*const MemoryChunk, ()>: call(this: Self, chunk: *const MemoryChunk) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashMemoryChunk_2 {
    pub _empty: u8,
}

impl HashMemoryChunk_2 {
    #[inline(always)]
    pub unsafe fn call(self, chunk: *mut MemoryChunk) -> usize { rt::zeroed!(HashMemoryChunk).call(chunk) }
}

impl MemoryChunk {
    // Include the non-inl header before the rest of the headers.

    /// LINT.IfChange(base_page_from_memory_chunk)
    pub unsafe fn metadata_impl_no_check_isolate(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        // DCHECK_LT(metadata_index, MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK);
        let metadata_pointer_table = IsolateGroup::metadata_pointer_table(IsolateGroup::current());
        let metadata_entry = *metadata_pointer_table
            .add((*this).metadata_index as usize & MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK);
        let metadata = metadata_entry.metadata();
        // Check that the Metadata belongs to this Chunk, since an attacker with write
        // inside the sandbox could've swapped the index. This should be a
        // `SBXCHECK_EQ()` which doesn't currently work as we don't allow nesting of
        // DisallowSandboxAccess in AllowSandboxAccess scopes. There's no sandbox
        // access in the condition so this replacement is fine.
        let _cmp = cmp_eq_impl_ptr_5(BasePage::chunk_mut(metadata), this);
        rt::check!(_cmp, v8_fatal, c"metadata->Chunk() == this");
        metadata
    }

    pub unsafe fn metadata_impl_check_isolate(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        // DCHECK_LT(metadata_index, MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK);
        let metadata_pointer_table = IsolateGroup::metadata_pointer_table(IsolateGroup::current());
        let metadata_entry = *metadata_pointer_table
            .add((*this).metadata_index as usize & MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE_MASK);
        metadata_entry.check_if_metadata_accessible_from_isolate(isolate);
        let metadata = metadata_entry.metadata();
        // Check that the Metadata belongs to this Chunk, since an attacker with write
        // inside the sandbox could've swapped the index. This should be a
        // `SBXCHECK_EQ()` which doesn't currently work as we don't allow nesting of
        // DisallowSandboxAccess in AllowSandboxAccess scopes. There's no sandbox
        // access in the condition so this replacement is fine.
        let _cmp = cmp_eq_impl_ptr_5(BasePage::chunk_mut(metadata), this);
        rt::check!(_cmp, v8_fatal, c"metadata->Chunk() == this");
        metadata
    }

    #[inline(always)]
    pub unsafe fn metadata_with_isolate_mut(this: *mut Self, isolate: *const Isolate) -> *mut BasePage {
        Self::metadata_impl_check_isolate(this, isolate)
    }

    #[inline(always)]
    pub unsafe fn metadata_with_isolate(this: *const Self, isolate: *const Isolate) -> *const BasePage {
        Self::metadata_with_isolate_mut(this as *mut Self, isolate)
    }

    #[inline(always)]
    pub unsafe fn metadata(this: *mut Self) -> *mut BasePage {
        Self::metadata_impl_check_isolate(this, Isolate::Current())
    }

    #[inline(always)]
    pub unsafe fn metadata_no_isolate_check_mut(this: *mut Self) -> *mut BasePage {
        Self::metadata_impl_no_check_isolate(this, ptr::null())
    }

    #[inline(always)]
    pub unsafe fn metadata_no_isolate_check(this: *const Self) -> *const BasePage {
        Self::metadata_impl_no_check_isolate(this as *mut Self, ptr::null())
    }

    #[inline(always)]
    pub unsafe fn is_evacuation_candidate(this: *const Self) -> bool {
        Self::is_flag_set(this, MemoryChunkFlag::EVACUATION_CANDIDATE)
    }

    #[inline(always)]
    pub unsafe fn in_read_only_space(this: *const Self) -> bool {
        // This is needed because TSAN does not process the memory fence
        // emitted after page initialization.
        let ro_via_address = (this as usize & CONTIGUOUS_READ_ONLY_SPACE_MASK) == 0;
        // DCHECK_IMPLIES(ro_via_address, metadata()->is_read_only_page());
        ro_via_address
    }
}

// This check is here to ensure that the lower 32 bits of any real heap object
// can't overlap with the lower 32 bits of cleared weak reference value and
// therefore it's enough to compare only the lower 32 bits of a
// Tagged<MaybeObject> in order to figure out if it's a cleared weak reference
// or not.
const _: () = assert!(CLEARED_WEAK_HEAP_OBJECT_LOWER32 > 0);

const _: () = assert!((CLEARED_WEAK_HEAP_OBJECT_LOWER32 as usize) < size_of::<MemoryChunk>());

impl MemoryChunk {
    pub unsafe fn construct(this: *mut Self, flags: Flags<MemoryChunkFlag, usize>, metadata: *mut BasePage) {
        (*this).untrusted_main_thread_flags = flags;
        let metadata_index = Self::metadata_table_index(Self::address(this));
        let metadata_pointer_table = Self::metadata_table_address();
        rt::dcheck!(
            !!(*metadata_pointer_table.offset(metadata_index as isize)).metadata().is_null()
                || (*metadata_pointer_table.offset(metadata_index as isize)).metadata() == metadata
        );
        BasePageTableEntry::set_metadata(
            metadata_pointer_table.offset(metadata_index as isize),
            metadata,
            Isolate::from_heap(BasePage::heap(metadata)),
        );
        (*this).metadata_index = metadata_index;
    }

    pub unsafe fn clear_metadata_pointer(metadata: *mut BasePage) {
        let metadata_index = Self::metadata_table_index(BasePage::chunk_address(metadata));
        let metadata_pointer_table = Self::metadata_table_address();
        let chunk_metadata = metadata_pointer_table.offset(metadata_index as isize);
        if (*chunk_metadata).metadata().is_null() {
            // DCHECK_EQ(chunk_metadata.isolate(), nullptr);
            return;
        }
        let _cmp = cmp_eq_impl_ptr_5((*chunk_metadata).metadata(), metadata);
        rt::check!(_cmp, v8_fatal, c"chunk_metadata.metadata() == metadata");
        BasePageTableEntry::set_metadata(
            metadata_pointer_table.offset(metadata_index as isize),
            ptr::null_mut(),
            ptr::null_mut(),
        );
    }

    pub unsafe fn metadata_table_index(chunk_address: usize) -> u32 {
        let index: u32 = if V8HeapCompressionScheme::get_ptr_compr_cage_base_address(chunk_address)
            == V8HeapCompressionScheme::base()
        {
            const { assert!(PTR_COMPR_CAGE_RESERVATION_SIZE == PTR_COMPR_CAGE_BASE_ALIGNMENT) };
            let offset = V8HeapCompressionScheme::compress_any(chunk_address);
            rt::dcheck!(((offset >> PAGE_SIZE_BITS) as usize) < MemoryChunkConstants::PAGES_IN_MAIN_CAGE);
            (MemoryChunkConstants::MAIN_CAGE_METADATA_OFFSET as u32).wrapping_add(offset >> PAGE_SIZE_BITS)
        } else if VirtualMemoryCage::region(IsolateGroup::get_trusted_ptr_compr_cage(IsolateGroup::current()))
            .contains(chunk_address)
        {
            let offset = TrustedSpaceCompressionScheme::compress_any(chunk_address);
            rt::dcheck!(((offset >> PAGE_SIZE_BITS) as usize) < MemoryChunkConstants::PAGES_IN_TRUSTED_CAGE);
            (MemoryChunkConstants::TRUSTED_SPACE_METADATA_OFFSET as u32).wrapping_add(offset >> PAGE_SIZE_BITS)
        } else {
            let code_range = IsolateGroup::get_code_range(IsolateGroup::current());
            rt::dcheck!(VirtualMemoryCage::region(code_range as *const VirtualMemoryCage).contains(chunk_address));
            let offset =
                chunk_address.wrapping_sub(VirtualMemoryCage::base(code_range as *const VirtualMemoryCage)) as u32;
            // DCHECK_LT(offset >> PAGE_SIZE_BITS, MemoryChunkConstants::kPagesInCodeCage);
            (MemoryChunkConstants::CODE_RANGE_METADATA_OFFSET as u32).wrapping_add(offset >> PAGE_SIZE_BITS)
        };
        rt::dcheck!((index as usize) < MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE);
        index
    }

    /// Flags are stored in the page header and are not safe to rely on for sandbox
    /// checks. This alternative version will check if the page is read-only
    /// without relying on the inline flag.
    pub unsafe fn sandbox_safe_in_read_only_space(this: *const Self) -> bool {
        // With contiguous read-only space the fact that memory is read-only is based
        // on its address and there's no way to corrupt that.
        Self::in_read_only_space(this)
    }

    /// Emits a memory barrier. For TSAN builds the other thread needs to perform
    /// MemoryChunk::SynchronizedLoad() to simulate the barrier.
    pub unsafe fn initialization_memory_fence(this: *mut Self) { seq_cst_memory_fence(); }
}
