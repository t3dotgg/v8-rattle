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
use crate::lib::algorithm::{sort_2, upper_bound};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_3, check_not_null, check_with_msg, cmp_eq_impl_i32_lhs, v8_fatal};
use crate::src::base::macros::{aligned_address, round_up_i32};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::{Builtin, Builtins, inc};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache_void;
use crate::src::codegen::reloc_info::{ALL_MODES_MASK, ICacheFlushMode, RelocInfoMode, RelocIterator};
use crate::src::codegen::x64::constants_x64::MAX_PC_RELATIVE_CODE_RANGE_IN_MB;
use crate::src::common::globals::{SIZET_SIZE, UINT32_SIZE};
use crate::src::copies::base::logging::cmp_ne_impl_u32;
use crate::src::copies::base::macros::round_up_value_u32;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::code_range::CodeRange;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged;
use crate::src::snapshot::snapshot_utils::checksum;
use crate::src::snapshot::sort_builtins::BuiltinsSorter;
use crate::src::utils::allocation::{allocate_pages, free_pages, get_platform_page_allocator, set_permissions_void};
use crate::src::utils::utils::{printf, zap_code};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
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
    pub code: Ptr<u8>,
    pub code_size: u32,
    /// The data section contains both descriptions of the code section (hashes,
    /// offsets, sizes) and metadata describing InstructionStream objects (see
    /// InstructionStream::MetadataStart()). It is guaranteed to have read
    /// permissions.
    pub data: Ptr<u8>,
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
    pub unsafe fn from_blob_with_isolate(isolate: Ptr<Isolate>) -> Self {
        Self::new(
            isolate.embedded_blob_code(),
            isolate.embedded_blob_code_size(),
            isolate.embedded_blob_data(),
            isolate.embedded_blob_data_size(),
        )
    }

    /// Returns a potentially remapped embedded blob (see also
    /// maybe_remap_embedded_builtins_into_code_range).
    #[inline]
    pub unsafe fn from_blob_with_code_range(code_range: Ptr<CodeRange>) -> Self {
        Self::new(
            code_range.embedded_blob_code_copy(),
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
    pub unsafe fn from_blob_for_pc(isolate: Ptr<Isolate>, maybe_builtin_pc: usize) -> Self {
        let d = Self::from_blob_with_isolate(isolate);
        if d.is_in_code_range(maybe_builtin_pc) {
            return d;
        }
        if isolate.is_short_builtin_calls_enabled() {
            let global_d = Self::from_blob();
            // If the pc does not belong to the embedded code blob we should be using
            // the un-embedded one.
            if global_d.is_in_code_range(maybe_builtin_pc) {
                return global_d;
            }
        }
        // When shared pointer compression cage is enabled and it has the embedded
        // code blob copy then it could have been used regardless of whether the
        // isolate uses it or knows about it or not (see
        // InstructionStream::OffHeapInstructionStart()).
        // So, this blob has to be checked too.
        let code_range = IsolateGroup::current().get_code_range();
        if !code_range.is_null() && !code_range.embedded_blob_code_copy().is_null() {
            let remapped_d = Self::from_blob_with_code_range(code_range);
            // If the pc does not belong to the embedded code blob we should be
            // using the un-embedded one.
            if remapped_d.is_in_code_range(maybe_builtin_pc) {
                return remapped_d;
            }
        }
        d
    }

    #[inline]
    pub unsafe fn code(&self) -> Ptr<u8> { self.code }

    #[inline]
    pub unsafe fn code_size(&self) -> u32 { self.code_size }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data }

    #[inline]
    pub unsafe fn data_size(&self) -> u32 { self.data_size }

    #[inline]
    pub unsafe fn is_in_code_range(&self, pc: usize) -> bool {
        let start = self.code.raw() as usize;
        start <= pc && pc < start.wrapping_add(self.code_size as usize)
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if !self.code.is_null() {
            rt::operator_delete_array(self.code.cast::<rt::c_void>());
        }
        self.m().code = Ptr::null();
        if !self.data.is_null() {
            rt::operator_delete_array(self.data.cast::<rt::c_void>());
        }
        self.m().data = Ptr::null();
    }

    #[inline]
    pub unsafe fn address_for_hashing(&self, addr: usize) -> u32 {
        rt::dcheck!(self.is_in_code_range(addr));
        let start = self.code.raw() as usize;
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
    pub unsafe fn new(code: Ptr<u8>, code_size: u32, data: Ptr<u8>, data_size: u32) -> Self {
        Self { code, code_size, data, data_size }
    }

    #[inline]
    pub unsafe fn raw_code(&self) -> Ptr<u8> { self.code.offset(Self::raw_code_offset() as isize) }

    #[inline]
    pub unsafe fn layout_description(&self, builtin: Builtin) -> Ptr<LayoutDescription> {
        let descs = self.data.offset(Self::layout_description_table_offset() as isize).cast::<LayoutDescription>();
        descs.offset(builtin as isize)
    }

    #[inline]
    pub unsafe fn builtin_lookup_entry(&self, index: u32) -> Ptr<BuiltinLookupEntry> {
        let entries = self.data.offset(Self::builtin_lookup_entry_table_offset() as isize).cast::<BuiltinLookupEntry>();
        entries.offset(index as isize)
    }

    #[inline]
    pub unsafe fn raw_metadata(&self) -> Ptr<u8> { self.data.offset(Self::raw_metadata_offset() as isize) }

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
    pub unsafe fn instruction_start_of(&self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = self.layout_description(builtin);
        let result = self.raw_code().offset(desc.instruction_offset as isize);
        rt::dcheck!(result < self.code.offset(self.code_size as isize));
        result.raw() as usize
    }

    #[inline]
    pub unsafe fn instruction_size_of(&self, builtin: Builtin) -> u32 {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = self.layout_description(builtin);
        desc.instruction_length
    }

    #[inline]
    pub unsafe fn metadata_start_of(&self, builtin: Builtin) -> usize {
        rt::dcheck!(Builtins::IsBuiltinId(builtin));
        let desc = self.layout_description(builtin);
        let result = self.raw_metadata().offset(desc.metadata_offset as isize);
        rt::dcheck!(desc.metadata_offset <= self.data_size);
        result.raw() as usize
    }

    #[inline]
    pub unsafe fn instruction_start_of_bytecode_handlers(&self) -> usize {
        self.instruction_start_of(builtin::FirstBytecodeHandler)
    }

    #[inline]
    pub unsafe fn instruction_end_of_bytecode_handlers(&self) -> usize {
        // Note this also includes trailing padding, but that's fine for our purposes.
        self.code.offset(self.code_size as isize).raw() as usize
    }

    /// Padded with CODE_ALIGNMENT.
    #[inline]
    pub unsafe fn padded_instruction_size_of(&self, builtin: Builtin) -> u32 {
        let size = self.instruction_size_of(builtin);
        let _cmp = cmp_ne_impl_u32(size, 0);
        rt::check!(_cmp, v8_fatal, c"size != 0");
        Self::pad_and_align_code(size as i32) as u32
    }

    pub unsafe fn try_lookup_code(&self, address: usize) -> Builtin {
        if !self.is_in_code_range(address) {
            return builtin::NoBuiltinId;
        }
        // Note: Addresses within the padding section between builtins (i.e. within
        // start + size <= address < start + padded_size) are interpreted as belonging
        // to the preceding builtin.
        let offset = address.wrapping_sub(self.raw_code().raw() as usize) as u32;
        let start = self.builtin_lookup_entry(0);
        let end = start.offset(Self::TABLE_SIZE as isize);
        let desc = upper_bound(start, end, offset.p(), |o: u32, desc: BuiltinLookupEntry| o < desc.end_offset);
        let builtin = desc.builtin_id as Builtin;
        rt::dcheck!(
            address
                < self.instruction_start_of(builtin).wrapping_add(self.padded_instruction_size_of(builtin) as usize)
        );
        rt::dcheck!(address >= self.instruction_start_of(builtin));
        builtin
    }
}

impl OffHeapInstructionStream {
    /// Returns true, iff the given pc points into an off-heap instruction stream.
    pub unsafe fn pc_is_off_heap(isolate: Ptr<Isolate>, pc: usize) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if isolate.embedded_blob_code().is_null() {
            return false;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        if EmbeddedData::from_blob_with_isolate(isolate).is_in_code_range(pc) {
            return true;
        }
        isolate.is_short_builtin_calls_enabled() && EmbeddedData::from_blob().is_in_code_range(pc)
    }

    /// If the address belongs to the embedded code blob, predictably converts it
    /// to uint32 by calculating offset from the embedded code blob start and
    /// returns true, and false otherwise.
    pub unsafe fn try_get_address_for_hashing(
        isolate: Ptr<Isolate>,
        address: usize,
        hashable_address: Ptr<u32>,
    ) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if isolate.embedded_blob_code().is_null() {
            return false;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        let mut d = EmbeddedData::from_blob_with_isolate(isolate);
        if d.is_in_code_range(address) {
            *hashable_address.m() = d.address_for_hashing(address);
            return true;
        }
        if isolate.is_short_builtin_calls_enabled() {
            d = EmbeddedData::from_blob();
            if d.is_in_code_range(address) {
                *hashable_address.m() = d.address_for_hashing(address);
                return true;
            }
        }
        false
    }

    /// Returns the corresponding builtin ID if lookup succeeds, and kNoBuiltinId
    /// otherwise.
    pub unsafe fn try_lookup_code(isolate: Ptr<Isolate>, address: usize) -> Builtin {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if isolate.embedded_blob_code().is_null() {
            return builtin::NoBuiltinId;
        }
        rt::dcheck!(!Isolate::current_embedded_blob_code().is_null());
        let mut builtin = EmbeddedData::from_blob_with_isolate(isolate).try_lookup_code(address);
        if isolate.is_short_builtin_calls_enabled() && !Builtins::IsBuiltinId(builtin) {
            builtin = EmbeddedData::from_blob().try_lookup_code(address);
        }
        if !Builtins::IsBuiltinId(builtin) {
            // When shared pointer compression cage is enabled and it has the embedded
            // code blob copy then it could have been used regardless of whether the
            // isolate uses it or knows about it or not (see
            // InstructionStream::OffHeapInstructionStart()).
            // So, this blob has to be checked too.
            let code_range = IsolateGroup::current().get_code_range();
            if !code_range.is_null() && !code_range.embedded_blob_code_copy().is_null() {
                builtin = EmbeddedData::from_blob_with_code_range(code_range).try_lookup_code(address);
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
        isolate: Ptr<Isolate>,
        code: Ptr<Ptr<u8>>,
        code_size: Ptr<u32>,
        data: Ptr<Ptr<u8>>,
        data_size: Ptr<u32>,
    ) {
        // Create the embedded blob from scratch using the current Isolate's heap.
        let d = EmbeddedData::new_from_isolate(isolate);
        // Allocate the backing store that will contain the embedded blob in this
        // Isolate. The backing store is on the native heap, *not* on V8's garbage-
        // collected heap.
        let page_allocator = get_platform_page_allocator();
        let alignment = page_allocator.allocate_page_size() as u32;
        let requested_allocation_code_address =
            aligned_address(isolate.heap_mut().get_random_mmap_addr(), alignment as usize);
        let allocation_code_size = round_up_value_u32(d.code_size(), alignment as isize);
        let allocated_code_bytes = allocate_pages(
            page_allocator,
            allocation_code_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_code_address),
        )
        .cast::<u8>();
        check_not_null!(allocated_code_bytes, c"(allocated_code_bytes) != nullptr");
        let requested_allocation_data_address =
            aligned_address(isolate.heap_mut().get_random_mmap_addr(), alignment as usize);
        let allocation_data_size = round_up_value_u32(d.data_size(), alignment as isize);
        let allocated_data_bytes = allocate_pages(
            page_allocator,
            allocation_data_size as usize,
            alignment as usize,
            PageAllocatorPermission::ReadWrite,
            PageAllocatorAllocationHint::new().with_address(requested_allocation_data_address),
        )
        .cast::<u8>();
        check_not_null!(allocated_data_bytes, c"(allocated_data_bytes) != nullptr");
        // Copy the embedded blob into the newly allocated backing store. Switch
        // permissions to read-execute since builtin code is immutable from now on
        // and must be executable in case any JS execution is triggered.
        //
        // Once this backing store is set as the current_embedded_blob, V8 cannot tell
        // the difference between a 'real' embedded build (where the blob is embedded
        // in the binary) and what we are currently setting up here (where the blob is
        // on the native heap).
        rt::memcpy(allocated_code_bytes.cast::<rt::c_void>(), d.code().cast::<rt::c_void>(), d.code_size() as usize);
        if V8_FLAGS.experimental_flush_embedded_blob_icache.to_value() {
            flush_instruction_cache_void(allocated_code_bytes.cast(), d.code_size() as usize);
        }
        check!(
            set_permissions_void(
                page_allocator,
                allocated_code_bytes.cast(),
                allocation_code_size as usize,
                PageAllocatorPermission::ReadExecute
            ),
            c"SetPermissions(page_allocator, allocated_code_bytes, allocation_code_size, PageAllocator::kReadExecute)"
        );
        rt::memcpy(allocated_data_bytes.cast::<rt::c_void>(), d.data().cast::<rt::c_void>(), d.data_size() as usize);
        check!(
            set_permissions_void(
                page_allocator,
                allocated_data_bytes.cast(),
                allocation_data_size as usize,
                PageAllocatorPermission::Read
            ),
            c"SetPermissions(page_allocator, allocated_data_bytes, allocation_data_size, PageAllocator::kRead)"
        );
        *code.m() = allocated_code_bytes;
        *code_size.m() = d.code_size();
        *data.m() = allocated_data_bytes;
        *data_size.m() = d.data_size();
        d.dispose();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_off_heap_off_heap_instruction_stream(
        code: Ptr<u8>,
        code_size: u32,
        data: Ptr<u8>,
        data_size: u32,
    ) {
        let page_allocator = get_platform_page_allocator();
        let page_size = page_allocator.allocate_page_size() as u32;
        free_pages(page_allocator, code.cast(), round_up_value_u32(code_size, page_size as isize) as usize);
        free_pages(page_allocator, data.cast(), round_up_value_u32(data_size, page_size as isize) as usize);
    }
}

pub unsafe fn finalize_embedded_code_targets(isolate: Ptr<Isolate>, blob: Ptr<EmbeddedData>) {
    const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    let mut builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        {
            let code = isolate.builtins().code(builtin);
            rt::local!(on_heap_it = RelocIterator::construct_with_code(code, RELOC_MASK));
            rt::local!(off_heap_it = RelocIterator::construct_with_embedded_data(blob, code, RELOC_MASK));
            // On these platforms we emit relative builtin-to-builtin
            // jumps for isolate independent builtins in the snapshot. This fixes up the
            // relative jumps to the right offsets in the snapshot.
            // See also: InstructionStream::is_isolate_independent.
            while !on_heap_it.done() {
                // DCHECK(!off_heap_it.done());
                let rinfo = on_heap_it.rinfo();
                // DCHECK_EQ(rinfo->rmode(), off_heap_it.rinfo()->rmode());
                let target_code = Code::from_target_address(rinfo.target_address());
                check!(
                    Builtins::IsIsolateIndependentBuiltin(target_code),
                    c"Builtins::IsIsolateIndependentBuiltin(target_code)"
                );
                // Do not emit write-barrier for off-heap writes.
                off_heap_it.rinfo().set_off_heap_target_address(
                    blob.instruction_start_of(target_code.builtin_id()),
                    ICacheFlushMode::FLUSH_ICACHE_IF_NEEDED,
                );
                on_heap_it.next();
                off_heap_it.next();
            }
            // DCHECK(off_heap_it.done());
        }
        inc(builtin.p());
    }
}

pub const RELOC_MASK: i32 =
    (1 << RelocInfoMode::CODE_TARGET as i32) | (1 << RelocInfoMode::RELATIVE_CODE_TARGET as i32);

pub unsafe fn ensure_relocatable(code: Tagged<Code>) {
    if code.relocation_size() == 0 {
        return;
    }
    // On some architectures (arm) the builtin might have a non-empty reloc
    // info containing a CONST_POOL entry. These entries don't have to be
    // updated when InstructionStream object is relocated, so it's safe to drop
    // the reloc info alltogether. If it wasn't the case then we'd have to store
    // it in the metadata.
    rt::local!(it = RelocIterator::construct_with_code(code, ALL_MODES_MASK));
    while !it.done() {
        let _cmp = matches!(it.rinfo().rmode(), RelocInfoMode::CONST_POOL);
        rt::check!(_cmp, v8_fatal, c"it.rinfo()->rmode() == RelocInfo::CONST_POOL");
        it.next();
    }
}

impl EmbeddedData {
    /// Create the embedded blob from the given Isolate's heap state.
    pub unsafe fn new_from_isolate(isolate: Ptr<Isolate>) -> Self {
        let builtins = isolate.builtins();
        // Store instruction stream lengths and offsets.
        rt::scoped!(vector<LayoutDescription, allocator<LayoutDescription>>, layout_descriptions = vector::<LayoutDescription, allocator<LayoutDescription>>::with_n(Self::TABLE_SIZE as usize));
        rt::scoped!(vector<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>, offset_descriptions = vector::<BuiltinLookupEntry, allocator<BuiltinLookupEntry>>::with_n(Self::TABLE_SIZE as usize));
        let mut saw_unsafe_builtin = false;
        let mut raw_code_size: u32 = 0;
        let mut raw_data_size: u32 = 0;
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        rt::scoped!(vector<i32, allocator<i32>>, reordered_builtins = vector::<i32, allocator<i32>>::new());
        if V8_FLAGS.reorder_builtins.to_value() && BuiltinsCallGraph::get().all_hash_matched() {
            // DCHECK(v8_flags.turbo_profiling_input.value());
            // TODO(ishell, v8:13938): avoid the binary size overhead for non-mksnapshot
            // binaries.
            rt::object!(sorter = BuiltinsSorter::construct());
            rt::scoped!(vector<u32, allocator<u32>>, builtin_sizes = vector::<u32, allocator<u32>>::new());
            let mut i = Builtins::kFirst;
            while i <= Builtins::kLast {
                let code = builtins.code(i);
                let instruction_size = code.instruction_size() as u32;
                let padding_size = Self::pad_and_align_code(instruction_size as i32) as u32;
                builtin_sizes.push_back_copy(padding_size);
                inc(i.p());
            }
            {
                rt::object!(vector<i32, allocator<i32>>, t = sorter.sort_builtins(V8_FLAGS.turbo_profiling_input.value(), builtin_sizes.p()));
                reordered_builtins.assign_move(t);
            }
            let _cmp = cmp_eq_impl_i32_lhs(reordered_builtins.size(), crate::builtin_definitions::COUNT);
            rt::check!(_cmp, v8_fatal, c"reordered_builtins.size() == Builtins::kBuiltinCount");
        }
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let mut builtin: Builtin = if reordered_builtins.empty() {
                embedded_index as Builtin
            } else {
                *reordered_builtins.index_mut(embedded_index as usize)
            };
            let code = builtins.code(builtin);
            // Sanity-check that the given builtin is isolate-independent.
            if !code.is_isolate_independent(isolate) {
                saw_unsafe_builtin = true;
                rt::fprintf(*stderr.p(), c"%s is not isolate-independent.\n".p(), rt::va!(Builtins::name(builtin)));
            }
            let instruction_size = code.instruction_size() as u32;
            rt::dcheck!(0 == raw_code_size as isize % CODE_ALIGNMENT);
            // We use builtin id as index in layout_descriptions.
            let builtin_id = builtin;
            let layout_desc = layout_descriptions.index_mut(builtin_id as usize);
            layout_desc.m().instruction_offset = raw_code_size;
            layout_desc.m().instruction_length = instruction_size;
            layout_desc.m().metadata_offset = raw_data_size;
            // Align the start of each section.
            raw_code_size = raw_code_size.wrapping_add(Self::pad_and_align_code(instruction_size as i32) as u32);
            raw_data_size = raw_data_size.wrapping_add(Self::pad_and_align_data(code.metadata_size()) as u32);
            // We use embedded index as index in offset_descriptions.
            let offset_desc = offset_descriptions.index_mut(embedded_index as usize);
            offset_desc.m().end_offset = raw_code_size;
            offset_desc.m().builtin_id = builtin as u32;
        }
        check_with_msg!(!saw_unsafe_builtin, c"One or more builtins marked as isolate-independent either contains isolate-dependent code or aliases the off-heap trampoline register. If in doubt, ask jgruber@");
        // Allocate space for the code section, value-initialized to 0.
        let blob_code_size = Self::raw_code_offset().wrapping_add(raw_code_size);
        let blob_code = rt::operator_new_array(rt::array_size::<u8>(blob_code_size as usize, 0)).cast::<u8>();
        blob_code.write_bytes(0, blob_code_size as usize);
        // Allocate space for the data section, value-initialized to 0.
        let blob_data_size = Self::fixed_data_size().wrapping_add(raw_data_size);
        let blob_data = rt::operator_new_array(rt::array_size::<u8>(blob_data_size as usize, 0)).cast::<u8>();
        blob_data.write_bytes(0, blob_data_size as usize);
        // Initially zap the entire blob, effectively padding the alignment area
        // between two builtins with int3's (on x64/ia32).
        zap_code(blob_code.raw() as usize, blob_code_size as usize);
        // Hash relevant parts of the Isolate's heap and store the result.
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let hash = isolate.hash_isolate_for_embedded_blob();
        blob_data.offset(Self::isolate_hash_offset() as isize).cast::<usize>().write_unaligned(hash);
        // Write the layout_descriptions tables.
        // DCHECK_EQ(layout_description_table_size(), sizeof(layout_descriptions[0]) * layout_descriptions.size());
        rt::memcpy_inline(
            blob_data.offset(Self::layout_description_table_offset() as isize).cast::<rt::c_void>(),
            layout_descriptions.data_mut().cast::<rt::c_void>(),
            Self::layout_description_table_size() as usize,
        );
        // Write the builtin_offset_descriptions tables.
        // DCHECK_EQ(builtin_lookup_entry_table_size(), sizeof(offset_descriptions[0]) * offset_descriptions.size());
        rt::memcpy_inline(
            blob_data.offset(Self::builtin_lookup_entry_table_offset() as isize).cast::<rt::c_void>(),
            offset_descriptions.data_mut().cast::<rt::c_void>(),
            Self::builtin_lookup_entry_table_size() as usize,
        );
        // .. and the variable-size data section.
        let raw_metadata_start = blob_data.offset(Self::raw_metadata_offset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = builtins.code(builtin);
            let offset = layout_descriptions.index_mut(builtin as usize).metadata_offset;
            let dst = raw_metadata_start.offset(offset as isize);
            // DCHECK_LE(raw_metadata_offset() + offset + code->metadata_size(), blob_data_size);
            rt::memcpy(
                dst.cast::<rt::c_void>(),
                Ptr::new(code.metadata_start() as *mut u8).cast::<rt::c_void>(),
                code.metadata_size() as usize,
            );
            inc(builtin.p());
        }
        rt::check!(MAX_PC_RELATIVE_CODE_RANGE_IN_MB == 0 || raw_code_size as usize <= MAX_PC_RELATIVE_CODE_RANGE_IN_MB * MB as usize, v8_fatal, c"kMaxPCRelativeCodeRangeInMB implies static_cast<size_t>(raw_code_size) <= kMaxPCRelativeCodeRangeInMB * MB");
        // .. and the variable-size code section.
        let raw_code_start = blob_code.offset(Self::raw_code_offset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = builtins.code(builtin);
            let offset = layout_descriptions.index_mut(builtin as usize).instruction_offset;
            let dst = raw_code_start.offset(offset as isize);
            // DCHECK_LE(raw_code_offset() + offset + code->instruction_size(), blob_code_size);
            rt::memcpy(
                dst.cast::<rt::c_void>(),
                Ptr::new(code.instruction_start() as *mut u8).cast::<rt::c_void>(),
                code.instruction_size() as usize,
            );
            inc(builtin.p());
        }
        let mut d = Self::new(blob_code, blob_code_size, blob_data, blob_data_size);
        // Fix up call targets that point to other embedded builtins.
        finalize_embedded_code_targets(isolate, d.p());
        // Hash the blob and store the result.
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let data_hash = d.create_embedded_blob_data_hash();
        blob_data.offset(Self::embedded_blob_data_hash_offset() as isize).cast::<usize>().write_unaligned(data_hash);
        const { assert!(SIZET_SIZE as u32 == SIZET_SIZE as u32) };
        let code_hash = d.create_embedded_blob_code_hash();
        blob_data.offset(Self::embedded_blob_code_hash_offset() as isize).cast::<usize>().write_unaligned(code_hash);
        rt::dcheck!(data_hash == d.create_embedded_blob_data_hash());
        // DCHECK_EQ(data_hash, d.EmbeddedBlobDataHash());
        rt::dcheck!(code_hash == d.create_embedded_blob_code_hash());
        // DCHECK_EQ(code_hash, d.EmbeddedBlobCodeHash());
        // Ensure that InterpreterEntryTrampolineForProfiling is relocatable.
        // See v8_flags.interpreted_frames_native_stack for details.
        ensure_relocatable(builtins.code(builtin::InterpreterEntryTrampolineForProfiling));
        if V8_FLAGS.serialization_statistics.to_value() {
            d.print_statistics();
        }
        d
    }

    pub unsafe fn create_embedded_blob_data_hash(&self) -> usize {
        // Hash the entire data section except the embedded blob hash fields
        // themselves.
        let payload = Vector::with_data(
            self.data.offset(FIRST_HASHED_DATA_OFFSET as isize),
            self.data_size.wrapping_sub(FIRST_HASHED_DATA_OFFSET) as usize,
        );
        checksum(payload) as usize
    }
}

pub const FIRST_HASHED_DATA_OFFSET: u32 = 16;

impl EmbeddedData {
    pub unsafe fn create_embedded_blob_code_hash(&self) -> usize {
        check_3!(V8_FLAGS.text_is_readable, c"v8_flags.text_is_readable");
        let payload = Vector::with_data(self.code, self.code_size as usize);
        checksum(payload) as usize
    }

    pub unsafe fn get_builtin_id(&self, embedded_index: u32) -> Builtin {
        let builtin = Builtins::FromInt(self.builtin_lookup_entry(embedded_index).builtin_id as i32);
        builtin
    }

    pub unsafe fn print_statistics(&self) {
        // DCHECK(v8_flags.serialization_statistics);
        let count = crate::builtin_definitions::COUNT;
        rt::local!(sizes, [i32; crate::builtin_definitions::COUNT as usize]);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for i in 0..count {
            *sizes.cast::<i32>().offset(i as isize).m() = self.instruction_size_of(Builtins::FromInt(i)) as i32;
        }
        // Sort for percentiles.
        sort_2(sizes[0].p(), sizes.cast::<i32>().offset(count as isize));
        printf(c"EmbeddedData:\n".p(), rt::va!());
        printf(
            c"  Total size:                  %d\n".p(),
            rt::va!(self.code_size().wrapping_add(self.data_size()) as i32),
        );
        printf(c"  Data size:                   %d\n".p(), rt::va!(self.data_size() as i32));
        printf(c"  Code size:                   %d\n".p(), rt::va!(self.code_size() as i32));
        printf(c"  Instruction size (50th percentile): %d\n".p(), rt::va!(sizes[1272]));
        printf(c"  Instruction size (75th percentile): %d\n".p(), rt::va!(sizes[1908]));
        printf(c"  Instruction size (90th percentile): %d\n".p(), rt::va!(sizes[2290]));
        printf(c"  Instruction size (99th percentile): %d\n".p(), rt::va!(sizes[2519]));
        printf(c"\n".p(), rt::va!());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/snapshot/embedded/embedded_data.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
