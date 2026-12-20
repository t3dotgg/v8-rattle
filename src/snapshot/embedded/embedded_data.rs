// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-data-inl.h, src/snapshot/embedded/embedded-data.cc, src/snapshot/embedded/embedded-data.h

use crate::builtin_definitions::builtin;
use crate::imports::stderr;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::lib::algorithm::{sort_2, upper_bound_with_comp};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_3, check_not_null, check_with_msg, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::macros::{aligned_address, round_up_i32};
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{
    ALL_MODES_MASK, ICacheFlushMode, RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase,
};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::common::globals::{SIZET_SIZE, UINT32_SIZE};
use crate::src::copies::base::logging::{cmp_eq_impl_reloc_info_mode, cmp_ne_impl_u32};
use crate::src::copies::base::macros::round_up_value_u32;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::heap::Heap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged;
use crate::src::snapshot::snapshot_utils::checksum;
use crate::src::snapshot::sort_builtins::BuiltinsSorter;
use crate::src::utils::allocation::{allocate_pages, free_pages, get_platform_page_allocator, set_permissions_void};
use crate::src::utils::utils::{printf, zap_code};
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::PageAllocator;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::CODE_ALIGNMENT};

/// Wraps an off-heap instruction stream.
/// TODO(jgruber,v8:6666): Remove this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapInstructionStream {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedData {
    /// The code section contains instruction streams. It is guaranteed to have
    /// execute permissions, and may have read permissions.
    pub code: *const u8,
    pub code_size: u32,
    /// The data section contains both descriptions of the code section (hashes,
    /// offsets, sizes) and metadata describing InstructionStream objects (see
    /// InstructionStream::MetadataStart()). It is guaranteed to have read
    /// permissions.
    pub data: *const u8,
    pub data_size: u32,
}
const _: () = assert!(offset_of!(LayoutDescription, instruction_offset) == (0 * UINT32_SIZE) as usize);
const _: () = assert!(offset_of!(LayoutDescription, instruction_length) == (1 * UINT32_SIZE) as usize);
const _: () = assert!(offset_of!(LayoutDescription, metadata_offset) == (2 * UINT32_SIZE) as usize);
const _: () = assert!(offset_of!(BuiltinLookupEntry, end_offset) == (0 * UINT32_SIZE) as usize);
const _: () = assert!(offset_of!(BuiltinLookupEntry, builtin_id) == (1 * UINT32_SIZE) as usize);

/// Blob layout information for a single instruction stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LayoutDescription {
    /// The offset and (unpadded) length of this builtin's instruction area
    /// from the start of the embedded code section.
    pub instruction_offset: u32,
    pub instruction_length: u32,
    /// The offset of this builtin's metadata area from the start of the
    /// embedded data section.
    pub metadata_offset: u32,
}

/// The embedded code section stores builtins in the so-called
/// 'embedded snapshot order' which is usually different from the order
/// as defined by the Builtins enum ('builtin id order'), and determined
/// through an algorithm based on collected execution profiles. The
/// BuiltinLookupEntry struct maps from the 'embedded snapshot order' to
/// the 'builtin id order' and additionally keeps a copy of instruction_end for
/// each builtin since it is convenient for binary search.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinLookupEntry {
    /// The end offset (including padding) of builtin, the end_offset field
    /// should be in ascending order in the array in snapshot, because we will
    /// use it in try_lookup_code. It should be equal to
    /// LayoutDescription[builtin_id].instruction_offset +
    /// pad_and_align_code(length)
    pub end_offset: u32,
    /// The id of builtin.
    pub builtin_id: u32,
}

impl EmbeddedData {
    /// Returns the global embedded blob (usually physically located in .text and
    /// .rodata).
    #[inline]
    pub unsafe fn from_blob() -> Self {
        Self::new(
            Isolate::current_embedded_blob_code(),
            Isolate::current_embedded_blob_code_size(),
            Isolate::current_embedded_blob_data(),
            Isolate::current_embedded_blob_data_size(),
        )
    }

    /// Returns a potentially remapped embedded blob (see also
    /// maybe_remap_embedded_builtins_into_code_range).
    #[inline]
    pub unsafe fn from_blob_with_isolate(isolate: *mut Isolate) -> Self {
        Self::new(
            Isolate::embedded_blob_code(isolate),
            Isolate::embedded_blob_code_size(isolate),
            Isolate::embedded_blob_data(isolate),
            Isolate::embedded_blob_data_size(isolate),
        )
    }

    /// Returns a potentially remapped embedded blob (see also
    /// maybe_remap_embedded_builtins_into_code_range).
    #[inline]
    pub unsafe fn from_blob_with_code_range(code_range: *mut CodeRange) -> Self {
        Self::new(
            CodeRange::embedded_blob_code_copy(code_range),
            Isolate::current_embedded_blob_code_size(),
            Isolate::current_embedded_blob_data(),
            Isolate::current_embedded_blob_data_size(),
        )
    }

    /// When short builtin calls optimization is enabled for the Isolate, there
    /// will be two builtins instruction streams executed: the embedded one and
    /// the one un-embedded into the per-Isolate code range. In most of the cases,
    /// the per-Isolate instructions will be used but in some cases (like builtin
    /// calls from Wasm) the embedded instruction stream could be used.  If the
    /// requested PC belongs to the embedded code blob - it'll be returned, and
    /// the per-Isolate blob otherwise.
    /// See http://crbug.com/v8/11527 for details.
    #[inline]
    pub unsafe fn from_blob_for_pc(isolate: *mut Isolate, maybe_builtin_pc: usize) -> Self {
        let d = Self::from_blob_with_isolate(isolate);
        if Self::is_in_code_range(&raw const d, maybe_builtin_pc) {
            return d;
        }
        if Isolate::is_short_builtin_calls_enabled(isolate) {
            let global_d = Self::from_blob();
            // If the pc does not belong to the embedded code blob we should be using
            // the un-embedded one.
            if Self::is_in_code_range(&raw const global_d, maybe_builtin_pc) {
                return global_d;
            }
        }
        // When shared pointer compression cage is enabled and it has the embedded
        // code blob copy then it could have been used regardless of whether the
        // isolate uses it or knows about it or not (see
        // InstructionStream::OffHeapInstructionStart()).
        // So, this blob has to be checked too.
        let code_range = IsolateGroup::get_code_range(IsolateGroup::current());
        if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
            let remapped_d = Self::from_blob_with_code_range(code_range);
            // If the pc does not belong to the embedded code blob we should be
            // using the un-embedded one.
            if Self::is_in_code_range(&raw const remapped_d, maybe_builtin_pc) {
                return remapped_d;
            }
        }
        d
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *const u8 { (*this).code }

    #[inline]
    pub unsafe fn code_size(this: *const Self) -> u32 { (*this).code_size }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data }

    #[inline]
    pub unsafe fn data_size(this: *const Self) -> u32 { (*this).data_size }

    #[inline]
    pub unsafe fn is_in_code_range(this: *const Self, pc: usize) -> bool {
        let start = (*this).code as usize;
        start <= pc && pc < start.wrapping_add((*this).code_size as usize)
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if !((*this).code as *mut u8).is_null() {
            rt::operator_delete_array((*this).code as *mut rt::c_void);
        }
        (*this).code = ptr::null();
        if !((*this).data as *mut u8).is_null() {
            rt::operator_delete_array((*this).data as *mut rt::c_void);
        }
        (*this).data = ptr::null();
    }

    #[inline]
    pub unsafe fn address_for_hashing(this: *mut Self, addr: usize) -> u32 {
        rt::dcheck!(Self::is_in_code_range(this, addr));
        let start = (*this).code as usize;
        addr.wrapping_sub(start) as u32
    }

    // The layout of the blob is as follows:
    //
    // data:
    // [0] hash of the data section
    // [1] hash of the code section
    // [2] hash of embedded-blob-relevant heap objects
    // [3] layout description of builtin 0
    // ... layout descriptions (builtin id order)
    // [n] builtin lookup table where entries are sorted by offset_end in
    //     ascending order. (embedded snapshot order)
    // [x] metadata section of builtin 0
    // ... metadata sections (builtin id order)
    //
    // code:
    // [0] instruction section of builtin 0
    // ... instruction sections (embedded snapshot order)

    pub const TABLE_SIZE: u32 = crate::builtin_definitions::COUNT as u32;

    #[inline]
    pub unsafe fn embedded_blob_data_hash_offset() -> u32 { 0 }

    #[inline]
    pub unsafe fn embedded_blob_data_hash_size() -> u32 { SIZET_SIZE as u32 }

    #[inline]
    pub unsafe fn embedded_blob_code_hash_offset() -> u32 {
        Self::embedded_blob_data_hash_offset().wrapping_add(Self::embedded_blob_data_hash_size())
    }

    #[inline]
    pub unsafe fn embedded_blob_code_hash_size() -> u32 { SIZET_SIZE as u32 }

    #[inline]
    pub unsafe fn isolate_hash_offset() -> u32 {
        Self::embedded_blob_code_hash_offset().wrapping_add(Self::embedded_blob_code_hash_size())
    }

    #[inline]
    pub unsafe fn isolate_hash_size() -> u32 { SIZET_SIZE as u32 }

    #[inline]
    pub unsafe fn layout_description_table_offset() -> u32 {
        Self::isolate_hash_offset().wrapping_add(Self::isolate_hash_size())
    }

    #[inline]
    pub unsafe fn layout_description_table_size() -> u32 {
        (size_of::<LayoutDescription>() as u32).wrapping_mul(Self::TABLE_SIZE)
    }

    #[inline]
    pub unsafe fn builtin_lookup_entry_table_offset() -> u32 {
        Self::layout_description_table_offset().wrapping_add(Self::layout_description_table_size())
    }

    #[inline]
    pub unsafe fn builtin_lookup_entry_table_size() -> u32 {
        (size_of::<BuiltinLookupEntry>() as u32).wrapping_mul(Self::TABLE_SIZE)
    }

    #[inline]
    pub unsafe fn fixed_data_size() -> u32 {
        Self::builtin_lookup_entry_table_offset().wrapping_add(Self::builtin_lookup_entry_table_size())
    }

    /// The variable-size data section starts here.
    #[inline]
    pub unsafe fn raw_metadata_offset() -> u32 { Self::fixed_data_size() }

    /// Code is in its own dedicated section.
    #[inline]
    pub unsafe fn raw_code_offset() -> u32 { 0 }

    #[inline]
    // DCHECK_NOT_NULL(code);
    // DCHECK_LT(0, code_size);
    // DCHECK_NOT_NULL(data);
    // DCHECK_LT(0, data_size);
    pub unsafe fn new(code: *const u8, code_size: u32, data: *const u8, data_size: u32) -> Self {
        Self { code, code_size, data, data_size }
    }

    #[inline]
    pub unsafe fn raw_code(this: *const Self) -> *const u8 { (*this).code.offset(Self::raw_code_offset() as isize) }

    #[inline]
    pub unsafe fn layout_description(this: *const Self, builtin: Builtin) -> *const LayoutDescription {
        let descs = (*this).data.offset(Self::layout_description_table_offset() as isize) as *const LayoutDescription;
        descs.offset(builtin as isize)
    }

    #[inline]
    pub unsafe fn builtin_lookup_entry(this: *const Self, index: u32) -> *const BuiltinLookupEntry {
        let entries =
            (*this).data.offset(Self::builtin_lookup_entry_table_offset() as isize) as *const BuiltinLookupEntry;
        entries.offset(index as isize)
    }

    #[inline]
    pub unsafe fn raw_metadata(this: *const Self) -> *const u8 {
        (*this).data.offset(Self::raw_metadata_offset() as isize)
    }

    #[inline]
    pub unsafe fn pad_and_align_code(size: i32) -> i32 {
        // Ensure we have at least one byte trailing the actual builtin
        // instructions which we can later fill with int3.
        round_up_i32::<64, { -64 }>(size.wrapping_add(1))
    }

    #[inline]
    pub unsafe fn pad_and_align_data(size: i32) -> i32 {
        // Ensure we have at least one byte trailing the actual builtin
        // instructions which we can later fill with int3.
        round_up_i32::<4, { -4 }>(size)
    }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn instruction_start_of(this: *const Self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = Self::layout_description(this, builtin);
        let result = Self::raw_code(this).offset((*desc).instruction_offset as isize);
        rt::dcheck!(result < (*this).code.offset((*this).code_size as isize));
        result as usize
    }

    #[inline]
    pub unsafe fn instruction_size_of(this: *const Self, builtin: Builtin) -> u32 {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = Self::layout_description(this, builtin);
        (*desc).instruction_length
    }

    #[inline]
    pub unsafe fn metadata_start_of(this: *const Self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = Self::layout_description(this, builtin);
        let result = Self::raw_metadata(this).offset((*desc).metadata_offset as isize);
        rt::dcheck!((*desc).metadata_offset <= (*this).data_size);
        result as usize
    }

    #[inline]
    pub unsafe fn instruction_start_of_bytecode_handlers(this: *const Self) -> usize {
        Self::instruction_start_of(this, builtin::FirstBytecodeHandler)
    }

    #[inline]
    pub unsafe fn instruction_end_of_bytecode_handlers(this: *const Self) -> usize {
        // Note this also includes trailing padding, but that's fine for our purposes.
        (*this).code.offset((*this).code_size as isize) as usize
    }

    /// Padded with CODE_ALIGNMENT.
    #[inline]
    pub unsafe fn padded_instruction_size_of(this: *const Self, builtin: Builtin) -> u32 {
        let size = Self::instruction_size_of(this, builtin);
        let _cmp = cmp_ne_impl_u32(size, 0);
        rt::check!(_cmp, v8_fatal, c"size != 0");
        Self::pad_and_align_code(size as i32) as u32
    }

    pub unsafe fn try_lookup_code(this: *const Self, address: usize) -> Builtin {
        if !Self::is_in_code_range(this, address) {
            return builtin::NoBuiltinId;
        }
        // Note: Addresses within the padding section between builtins (i.e. within
        // start + size <= address < start + padded_size) are interpreted as belonging
        // to the preceding builtin.
        let offset = address.wrapping_sub(Self::raw_code(this) as usize) as u32;
        let start = Self::builtin_lookup_entry(this, 0);
        let end = start.offset(Self::TABLE_SIZE as isize);
        let desc = upper_bound_with_comp::<_, _, BuiltinLookupEntry>(
            start,
            end,
            &raw const offset,
            |o: u32, desc: BuiltinLookupEntry| o < desc.end_offset,
        );
        let builtin = (*desc).builtin_id as Builtin;
        rt::dcheck!(
            address
                < Self::instruction_start_of(this, builtin)
                    .wrapping_add(Self::padded_instruction_size_of(this, builtin) as usize)
        );
        rt::dcheck!(address >= Self::instruction_start_of(this, builtin));
        builtin
    }
}

impl OffHeapInstructionStream {
    /// Returns true, iff the given pc points into an off-heap instruction stream.
    pub unsafe fn pc_is_off_heap(isolate: *mut Isolate, pc: usize) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return false;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        if EmbeddedData::is_in_code_range(&EmbeddedData::from_blob_with_isolate(isolate), pc) {
            return true;
        }
        Isolate::is_short_builtin_calls_enabled(isolate)
            && EmbeddedData::is_in_code_range(&EmbeddedData::from_blob(), pc)
    }

    /// If the address belongs to the embedded code blob, predictably converts it
    /// to uint32 by calculating offset from the embedded code blob start and
    /// returns true, and false otherwise.
    pub unsafe fn try_get_address_for_hashing(
        isolate: *mut Isolate,
        address: usize,
        hashable_address: *mut u32,
    ) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return false;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        let mut d = EmbeddedData::from_blob_with_isolate(isolate);
        if EmbeddedData::is_in_code_range(&raw const d, address) {
            *hashable_address = EmbeddedData::address_for_hashing(&raw mut d, address);
            return true;
        }
        if Isolate::is_short_builtin_calls_enabled(isolate) {
            d = EmbeddedData::from_blob();
            if EmbeddedData::is_in_code_range(&raw const d, address) {
                *hashable_address = EmbeddedData::address_for_hashing(&raw mut d, address);
                return true;
            }
        }
        false
    }

    /// Returns the corresponding builtin ID if lookup succeeds, and kNoBuiltinId
    /// otherwise.
    pub unsafe fn try_lookup_code(isolate: *mut Isolate, address: usize) -> Builtin {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return builtin::NoBuiltinId;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        let mut builtin = EmbeddedData::try_lookup_code(&EmbeddedData::from_blob_with_isolate(isolate), address);
        if Isolate::is_short_builtin_calls_enabled(isolate) && !Builtins::IsBuiltinId(builtin) {
            builtin = EmbeddedData::try_lookup_code(&EmbeddedData::from_blob(), address);
        }
        if !Builtins::IsBuiltinId(builtin) {
            // When shared pointer compression cage is enabled and it has the embedded
            // code blob copy then it could have been used regardless of whether the
            // isolate uses it or knows about it or not (see
            // InstructionStream::OffHeapInstructionStart()).
            // So, this blob has to be checked too.
            let code_range = IsolateGroup::get_code_range(IsolateGroup::current());
            if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
                builtin = EmbeddedData::try_lookup_code(&EmbeddedData::from_blob_with_code_range(code_range), address);
            }
        }
        builtin
    }

    #[cfg(not(feature = "libv8.so"))]
    /// During snapshot creation, we first create an executable off-heap area
    /// containing all off-heap code. The area is guaranteed to be contiguous.
    /// Note that this only applies when building the snapshot, e.g. for
    /// mksnapshot. Otherwise, off-heap code is embedded directly into the binary.
    pub unsafe fn create_off_heap_off_heap_instruction_stream(
        isolate: *mut Isolate,
        code: *mut *mut u8,
        code_size: *mut u32,
        data: *mut *mut u8,
        data_size: *mut u32,
    ) {
        // Create the embedded blob from scratch using the current Isolate's heap.
        let mut d = EmbeddedData::new_from_isolate(isolate);
        // Allocate the backing store that will contain the embedded blob in this
        // Isolate. The backing store is on the native heap, *not* on V8's garbage-
        // collected heap.
        let page_allocator = get_platform_page_allocator();
        let alignment = PageAllocator::allocate_page_size(page_allocator) as u32;
        let requested_allocation_code_address =
            aligned_address(Heap::get_random_mmap_addr(Isolate::heap_mut(isolate)), alignment as usize);
        let allocation_code_size = round_up_value_u32(EmbeddedData::code_size(&raw const d), alignment as isize);
        let allocated_code_bytes = allocate_pages(
            page_allocator,
            allocation_code_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_code_address),
        ) as *mut u8;
        check_not_null!(allocated_code_bytes, c"(allocated_code_bytes) != nullptr");
        let requested_allocation_data_address =
            aligned_address(Heap::get_random_mmap_addr(Isolate::heap_mut(isolate)), alignment as usize);
        let allocation_data_size = round_up_value_u32(EmbeddedData::data_size(&raw const d), alignment as isize);
        let allocated_data_bytes = allocate_pages(
            page_allocator,
            allocation_data_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_data_address),
        ) as *mut u8;
        check_not_null!(allocated_data_bytes, c"(allocated_data_bytes) != nullptr");
        // Copy the embedded blob into the newly allocated backing store. Switch
        // permissions to read-execute since builtin code is immutable from now on
        // and must be executable in case any JS execution is triggered.
        //
        // Once this backing store is set as the current_embedded_blob, V8 cannot tell
        // the difference between a 'real' embedded build (where the blob is embedded
        // in the binary) and what we are currently setting up here (where the blob is
        // on the native heap).
        rt::memcpy(
            allocated_code_bytes as *mut rt::c_void,
            EmbeddedData::code(&raw const d) as *const rt::c_void,
            EmbeddedData::code_size(&raw const d) as usize,
        );
        if V8_FLAGS.experimental_flush_embedded_blob_icache.to_value() {
            flush_instruction_cache_void(
                allocated_code_bytes as *mut rt::c_void,
                EmbeddedData::code_size(&raw const d) as usize,
            );
        }
        check!(
            set_permissions_void(
                page_allocator,
                allocated_code_bytes as *mut rt::c_void,
                allocation_code_size as usize,
                PageAllocatorPermission::ReadExecute
            ),
            c"SetPermissions(page_allocator, allocated_code_bytes, allocation_code_size, PageAllocator::kReadExecute)"
        );
        rt::memcpy(
            allocated_data_bytes as *mut rt::c_void,
            EmbeddedData::data(&raw const d) as *const rt::c_void,
            EmbeddedData::data_size(&raw const d) as usize,
        );
        check!(
            set_permissions_void(
                page_allocator,
                allocated_data_bytes as *mut rt::c_void,
                allocation_data_size as usize,
                PageAllocatorPermission::Read
            ),
            c"SetPermissions(page_allocator, allocated_data_bytes, allocation_data_size, PageAllocator::kRead)"
        );
        *code = allocated_code_bytes;
        *code_size = EmbeddedData::code_size(&raw const d);
        *data = allocated_data_bytes;
        *data_size = EmbeddedData::data_size(&raw const d);
        EmbeddedData::dispose(&raw mut d);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_off_heap_off_heap_instruction_stream(
        code: *mut u8,
        code_size: u32,
        data: *mut u8,
        data_size: u32,
    ) {
        let page_allocator = get_platform_page_allocator();
        let page_size = PageAllocator::allocate_page_size(page_allocator) as u32;
        free_pages(page_allocator, code as *mut rt::c_void, round_up_value_u32(code_size, page_size as isize) as usize);
        free_pages(page_allocator, data as *mut rt::c_void, round_up_value_u32(data_size, page_size as isize) as usize);
    }
}

pub unsafe fn finalize_embedded_code_targets(isolate: *mut Isolate, blob: *mut EmbeddedData) {
    const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    let mut builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        {
            let code = Builtins::code(Isolate::builtins(isolate), builtin);
            rt::local!(on_heap_it = RelocIterator::construct_with_code(code, RELOC_MASK));
            rt::local!(off_heap_it = RelocIterator::construct_with_embedded_data(blob, code, RELOC_MASK));
            // On these platforms we emit relative builtin-to-builtin
            // jumps for isolate independent builtins in the snapshot. This fixes up the
            // relative jumps to the right offsets in the snapshot.
            // See also: InstructionStream::is_isolate_independent.
            while !RelocIteratorBase::done(on_heap_it as *const RelocIteratorBase<RelocInfo>) {
                // DCHECK(!off_heap_it.done());
                let rinfo = RelocIteratorBase::rinfo(on_heap_it as *mut RelocIteratorBase<RelocInfo>);
                // DCHECK_EQ(rinfo->rmode(), off_heap_it.rinfo()->rmode());
                let target_code = Code::from_target_address(RelocInfo::target_address(rinfo));
                check!(
                    Builtins::IsIsolateIndependentBuiltin(target_code),
                    c"Builtins::IsIsolateIndependentBuiltin(target_code)"
                );
                // Do not emit write-barrier for off-heap writes.
                RelocInfo::set_off_heap_target_address(
                    RelocIteratorBase::rinfo(off_heap_it as *mut RelocIteratorBase<RelocInfo>),
                    EmbeddedData::instruction_start_of(blob, Code::builtin_id(target_code.arrow())),
                    ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
                );
                RelocIteratorBase::next(on_heap_it as *mut RelocIteratorBase<RelocInfo>);
                RelocIteratorBase::next(off_heap_it as *mut RelocIteratorBase<RelocInfo>);
            }
            // DCHECK(off_heap_it.done());
        }
        inc(&raw mut builtin);
    }
}

pub const RELOC_MASK: i32 =
    (1 << RelocInfoMode::CODE_TARGET as i32) | (1 << RelocInfoMode::RELATIVE_CODE_TARGET as i32);

pub unsafe fn ensure_relocatable(code: Tagged<Code>) {
    if Code::relocation_size(code.arrow()) == 0 {
        return;
    }
    // On some architectures (arm) the builtin might have a non-empty reloc
    // info containing a CONST_POOL entry. These entries don't have to be
    // updated when InstructionStream object is relocated, so it's safe to drop
    // the reloc info alltogether. If it wasn't the case then we'd have to store
    // it in the metadata.
    {
        rt::local!(it = RelocIterator::construct_with_code(code, ALL_MODES_MASK));
        while !RelocIteratorBase::done(it as *const RelocIteratorBase<RelocInfo>) {
            let _cmp = cmp_eq_impl_reloc_info_mode(
                RelocInfo::rmode(RelocIteratorBase::rinfo(it as *mut RelocIteratorBase<RelocInfo>)),
                RelocInfoMode::CONST_POOL,
            );
            rt::check!(_cmp, v8_fatal, c"it.rinfo()->rmode() == RelocInfo::CONST_POOL");
            RelocIteratorBase::next(it as *mut RelocIteratorBase<RelocInfo>);
        }
    }
}

impl EmbeddedData {
    /// Create the embedded blob from the given Isolate's heap state.
    pub unsafe fn new_from_isolate(isolate: *mut Isolate) -> Self {
        let builtins = Isolate::builtins(isolate);
        // Store instruction stream lengths and offsets.
        rt::scoped!(vector<LayoutDescription, allocator<LayoutDescription>>, layout_descriptions = vector::<LayoutDescription, allocator<LayoutDescription>>::with_n(Self::TABLE_SIZE as usize));
        rt::scoped!(vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>, offset_descriptions = vector::<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>::with_n(Self::TABLE_SIZE as usize));
        let mut saw_unsafe_builtin = false;
        let mut raw_code_size: u32 = 0;
        let mut raw_data_size: u32 = 0;
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        rt::scoped!(vector<i32, allocator<i32>>, reordered_builtins = vector::<i32, allocator<i32>>::new());
        if V8_FLAGS.reorder_builtins.to_value() && BuiltinsCallGraph::all_hash_matched(BuiltinsCallGraph::get()) {
            // DCHECK(v8_flags.turbo_profiling_input.value());
            // TODO(ishell, v8:13938): avoid the binary size overhead for non-mksnapshot
            // binaries.
            rt::object!(sorter = BuiltinsSorter::construct());
            rt::scoped!(vector<u32, allocator<u32>>, builtin_sizes = vector::<u32, allocator<u32>>::new());
            let mut i = Builtins::kFirst;
            while i <= Builtins::kLast {
                let code = Builtins::code(builtins, i);
                let instruction_size = Code::instruction_size(code.arrow()) as u32;
                let padding_size = Self::pad_and_align_code(instruction_size as i32) as u32;
                vector::<u32, allocator<u32>>::push_back_copy_u32(&raw mut builtin_sizes, padding_size);
                inc(&raw mut i);
            }
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                BuiltinsSorter::sort_builtins(
                    t.p(),
                    sorter,
                    V8_FLAGS.turbo_profiling_input.value(),
                    &raw const builtin_sizes,
                );
                vector::assign_move(&raw mut reordered_builtins, t.live());
            }
            let _cmp =
                cmp_eq_impl_i32_lhs(vector::size(&raw const reordered_builtins), crate::builtin_definitions::COUNT);
            rt::check!(_cmp, v8_fatal, c"reordered_builtins.size() == Builtins::kBuiltinCount");
        }
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let mut builtin: Builtin = if vector::empty(&raw const reordered_builtins) {
                embedded_index as Builtin
            } else {
                *vector::index_mut(&raw mut reordered_builtins, embedded_index as usize)
            };
            let code = Builtins::code(builtins, builtin);
            // Sanity-check that the given builtin is isolate-independent.
            if !Code::is_isolate_independent(code.arrow(), isolate) {
                saw_unsafe_builtin = true;
                rt::fprintf(
                    *stderr.p(),
                    c"%s is not isolate-independent.\n".as_ptr(),
                    rt::va!(Builtins::name(builtin)),
                );
            }
            let instruction_size = Code::instruction_size(code.arrow()) as u32;
            rt::dcheck!(0 == raw_code_size as isize % CODE_ALIGNMENT);
            // We use builtin id as index in layout_descriptions.
            let builtin_id = builtin;
            let layout_desc = vector::index_mut(&raw mut layout_descriptions, builtin_id as usize);
            (*layout_desc).instruction_offset = raw_code_size;
            (*layout_desc).instruction_length = instruction_size;
            (*layout_desc).metadata_offset = raw_data_size;
            // Align the start of each section.
            raw_code_size = raw_code_size.wrapping_add(Self::pad_and_align_code(instruction_size as i32) as u32);
            raw_data_size =
                raw_data_size.wrapping_add(Self::pad_and_align_data(Code::metadata_size(code.arrow())) as u32);
            // We use embedded index as index in offset_descriptions.
            let offset_desc = vector::index_mut(&raw mut offset_descriptions, embedded_index as usize);
            (*offset_desc).end_offset = raw_code_size;
            (*offset_desc).builtin_id = builtin as u32;
        }
        check_with_msg!(!saw_unsafe_builtin, c"One or more builtins marked as isolate-independent either contains isolate-dependent code or aliases the off-heap trampoline register. If in doubt, ask jgruber@");
        // Allocate space for the code section, value-initialized to 0.
        let blob_code_size = Self::raw_code_offset().wrapping_add(raw_code_size);
        let blob_code = rt::operator_new_array(rt::array_size::<u8>(blob_code_size as usize, 0)) as *mut u8;
        blob_code.write_bytes(0, blob_code_size as usize);
        // Allocate space for the data section, value-initialized to 0.
        let blob_data_size = Self::fixed_data_size().wrapping_add(raw_data_size);
        let blob_data = rt::operator_new_array(rt::array_size::<u8>(blob_data_size as usize, 0)) as *mut u8;
        blob_data.write_bytes(0, blob_data_size as usize);
        // Initially zap the entire blob, effectively padding the alignment area
        // between two builtins with int3's (on x64/ia32).
        zap_code(blob_code as usize, blob_code_size as usize);
        // Hash relevant parts of the Isolate's heap and store the result.
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let hash = Isolate::hash_isolate_for_embedded_blob(isolate);
        (blob_data.offset(Self::isolate_hash_offset() as isize) as *mut usize).write_unaligned(hash);
        // Write the layout_descriptions tables.
        // DCHECK_EQ(layout_description_table_size(), sizeof(layout_descriptions[0]) * layout_descriptions.size());
        rt::memcpy_inline(
            blob_data.offset(Self::layout_description_table_offset() as isize) as *mut rt::c_void,
            vector::data_mut(&raw mut layout_descriptions) as *const rt::c_void,
            Self::layout_description_table_size() as usize,
        );
        // Write the builtin_offset_descriptions tables.
        // DCHECK_EQ(builtin_lookup_entry_table_size(), sizeof(offset_descriptions[0]) * offset_descriptions.size());
        rt::memcpy_inline(
            blob_data.offset(Self::builtin_lookup_entry_table_offset() as isize) as *mut rt::c_void,
            vector::data_mut(&raw mut offset_descriptions) as *const rt::c_void,
            Self::builtin_lookup_entry_table_size() as usize,
        );
        // .. and the variable-size data section.
        let raw_metadata_start = blob_data.offset(Self::raw_metadata_offset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(builtins, builtin);
            let offset = (*vector::index_mut(&raw mut layout_descriptions, builtin as usize)).metadata_offset;
            let dst = raw_metadata_start.offset(offset as isize);
            // DCHECK_LE(raw_metadata_offset() + offset + code->metadata_size(), blob_data_size);
            rt::memcpy(
                dst as *mut rt::c_void,
                Code::metadata_start(code.arrow()) as *mut u8 as *const rt::c_void,
                Code::metadata_size(code.arrow()) as usize,
            );
            inc(&raw mut builtin);
        }
        rt::check!(MAX_PC_RELATIVE_CODE_RANGE_IN_MB == 0 || raw_code_size as usize <= MAX_PC_RELATIVE_CODE_RANGE_IN_MB * MB as usize, v8_fatal, c"kMaxPCRelativeCodeRangeInMB implies static_cast<size_t>(raw_code_size) <= kMaxPCRelativeCodeRangeInMB * MB");
        // .. and the variable-size code section.
        let raw_code_start = blob_code.offset(Self::raw_code_offset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(builtins, builtin);
            let offset = (*vector::index_mut(&raw mut layout_descriptions, builtin as usize)).instruction_offset;
            let dst = raw_code_start.offset(offset as isize);
            // DCHECK_LE(raw_code_offset() + offset + code->instruction_size(), blob_code_size);
            rt::memcpy(
                dst as *mut rt::c_void,
                Code::instruction_start(code.arrow()) as *mut u8 as *const rt::c_void,
                Code::instruction_size(code.arrow()) as usize,
            );
            inc(&raw mut builtin);
        }
        let mut d = Self::new(blob_code, blob_code_size, blob_data, blob_data_size);
        // Fix up call targets that point to other embedded builtins.
        finalize_embedded_code_targets(isolate, &raw mut d);
        // Hash the blob and store the result.
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let data_hash = Self::create_embedded_blob_data_hash(&raw const d);
        (blob_data.offset(Self::embedded_blob_data_hash_offset() as isize) as *mut usize).write_unaligned(data_hash);
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let code_hash = Self::create_embedded_blob_code_hash(&raw const d);
        (blob_data.offset(Self::embedded_blob_code_hash_offset() as isize) as *mut usize).write_unaligned(code_hash);
        rt::dcheck!(data_hash == Self::create_embedded_blob_data_hash(&raw const d));
        // DCHECK_EQ(data_hash, d.EmbeddedBlobDataHash());
        rt::dcheck!(code_hash == Self::create_embedded_blob_code_hash(&raw const d));
        // DCHECK_EQ(code_hash, d.EmbeddedBlobCodeHash());
        // Ensure that InterpreterEntryTrampolineForProfiling is relocatable.
        // See v8_flags.interpreted_frames_native_stack for details.
        ensure_relocatable(Builtins::code(builtins, builtin::InterpreterEntryTrampolineForProfiling));
        if V8_FLAGS.serialization_statistics.to_value() {
            Self::print_statistics(&raw const d);
        }
        d
    }

    pub unsafe fn create_embedded_blob_data_hash(this: *const Self) -> usize {
        // Hash the entire data section except the embedded blob hash fields
        // themselves.
        let payload = ConstVector::with_data(
            (*this).data.offset(FIRST_HASHED_DATA_OFFSET as isize),
            (*this).data_size.wrapping_sub(FIRST_HASHED_DATA_OFFSET) as usize,
        );
        checksum(payload) as usize
    }
}

pub const FIRST_HASHED_DATA_OFFSET: u32 = 16;

impl EmbeddedData {
    pub unsafe fn create_embedded_blob_code_hash(this: *const Self) -> usize {
        check_3!(V8_FLAGS.text_is_readable, c"v8_flags.text_is_readable");
        let payload = ConstVector::with_data((*this).code, (*this).code_size as usize);
        checksum(payload) as usize
    }

    pub unsafe fn get_builtin_id(this: *const Self, embedded_index: u32) -> Builtin {
        let builtin = Builtins::FromInt((*Self::builtin_lookup_entry(this, embedded_index)).builtin_id as i32);
        builtin
    }

    pub unsafe fn print_statistics(this: *const Self) {
        // DCHECK(v8_flags.serialization_statistics);
        let count = crate::builtin_definitions::COUNT;
        rt::local!(sizes, [i32; crate::builtin_definitions::COUNT as usize]);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for i in 0..count {
            *(sizes as *mut i32).offset(i as isize) = Self::instruction_size_of(this, Builtins::FromInt(i)) as i32;
        }
        // Sort for percentiles.
        sort_2(&raw mut (*sizes)[0], (sizes as *mut i32).offset(count as isize));
        printf(c"EmbeddedData:\n".as_ptr(), rt::va!());
        printf(
            c"  Total size:                  %d\n".as_ptr(),
            rt::va!(Self::code_size(this).wrapping_add(Self::data_size(this)) as i32),
        );
        printf(c"  Data size:                   %d\n".as_ptr(), rt::va!(Self::data_size(this) as i32));
        printf(c"  Code size:                   %d\n".as_ptr(), rt::va!(Self::code_size(this) as i32));
        printf(c"  Instruction size (50th percentile): %d\n".as_ptr(), rt::va!((*sizes)[1268]));
        printf(c"  Instruction size (75th percentile): %d\n".as_ptr(), rt::va!((*sizes)[1902]));
        printf(c"  Instruction size (90th percentile): %d\n".as_ptr(), rt::va!((*sizes)[2283]));
        printf(c"  Instruction size (99th percentile): %d\n".as_ptr(), rt::va!((*sizes)[2511]));
        printf(c"\n".as_ptr(), rt::va!());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/snapshot/embedded/embedded_data.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
