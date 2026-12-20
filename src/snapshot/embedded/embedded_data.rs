// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/embedded/embedded-data-inl.h, src/snapshot/embedded/embedded-data.cc, src/snapshot/embedded/embedded-data.h

use crate::builtin_definitions::builtin;
use crate::imports::stderr;
use crate::include::v8_internal::MB;
use crate::include::v8_platform::{PageAllocator, PageAllocator_AllocationHint, PageAllocator_vtable};
use crate::lib::__algorithm::sort::sort_i32_ptr;
use crate::lib::__algorithm::upper_bound::upper_bound_1435;
use crate::lib::__vector::vector::{vector_BigO, vector_BuiltinLookupEntry, vector_LayoutDescription, vector_i32};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_d2581};
use crate::src::base::macros::{AlignedAddress_void, RoundUp};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::{Builtin, Builtins, op_inc};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache_void_ptr;
use crate::src::codegen::reloc_info::{FLUSH_ICACHE_IF_NEEDED, RelocInfo, RelocIterator, RelocIteratorBase, kAllModesMask};
use crate::src::codegen::x64::constants_x64::kMaxPCRelativeCodeRangeInMB;
use crate::src::common::globals::{kSizetSize, kUInt32Size};
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpNEImpl_u32_i32};
use crate::src::copies::base::macros::RoundUp_u32;
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::heap::Heap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::snapshot::snapshot_utils::Checksum;
use crate::src::snapshot::sort_builtins::BuiltinsSorter;
use crate::src::utils::allocation::{AllocatePages, FreePages, GetPlatformPageAllocator, SetPermissions_void_ptr};
use crate::src::utils::utils::{PrintF, ZapCode};
use rt::offset_of;

impl EmbeddedData {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn InstructionStartOf(this: *const Self, builtin: Builtin) -> usize {
        let desc = Self::LayoutDescription(this, builtin);
        let result = Self::RawCode(this).offset((*desc).instruction_offset as isize);
        result as usize
    }

    #[inline]
    pub unsafe fn InstructionSizeOf(this: *const Self, builtin: Builtin) -> u32 {
        let desc = Self::LayoutDescription(this, builtin);
        (*desc).instruction_length
    }

    #[inline]
    pub unsafe fn MetadataStartOf(this: *const Self, builtin: Builtin) -> usize {
        let desc = Self::LayoutDescription(this, builtin);
        let result = Self::RawMetadata(this).offset((*desc).metadata_offset as isize);
        result as usize
    }

    #[inline]
    pub unsafe fn InstructionStartOfBytecodeHandlers(this: *const Self) -> usize {
        Self::InstructionStartOf(this, builtin::FirstBytecodeHandler)
    }

    #[inline]
    pub unsafe fn InstructionEndOfBytecodeHandlers(this: *const Self) -> usize {
        // Note this also includes trailing padding, but that's fine for our purposes.
        (*this).code_.offset((*this).code_size_ as isize) as usize
    }

    /// Padded with kCodeAlignment.
    #[inline]
    pub unsafe fn PaddedInstructionSizeOf(this: *const Self, builtin: Builtin) -> u32 {
        let size = Self::InstructionSizeOf(this, builtin);
        let _cmp = CmpNEImpl_u32_i32(size, 0);
        rt::check!(_cmp, V8_Fatal, c"size != 0");
        Self::PadAndAlignCode(size as i32) as u32
    }

    pub unsafe fn TryLookupCode(this: *const Self, address: usize) -> Builtin {
        if !Self::IsInCodeRange(this, address) {
            return builtin::NoBuiltinId;
        }
        // Note: Addresses within the padding section between builtins (i.e. within
        // start + size <= address < start + padded_size) are interpreted as belonging
        // to the preceding builtin.
        let offset = address.wrapping_sub(Self::RawCode(this) as usize) as u32;
        let start = Self::BuiltinLookupEntry(this, 0);
        let end = start.offset(Self::kTableSize as isize);
        let desc = upper_bound_1435(start, end, &raw const offset, EmbeddedData_TryLookupCode_Lambda { _empty: 0 });
        let builtin = (*desc).builtin_id as Builtin;
        builtin
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedData_TryLookupCode_Lambda {
    pub _empty: u8,
}

impl EmbeddedData_TryLookupCode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, o: u32, desc: EmbeddedData_BuiltinLookupEntry) -> bool { o < desc.end_offset }
}

impl OffHeapInstructionStream {
    /// Returns true, iff the given pc points into an off-heap instruction stream.
    pub unsafe fn PcIsOffHeap(isolate: *mut Isolate, pc: usize) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return false;
        }
        if EmbeddedData::IsInCodeRange(&EmbeddedData::FromBlob_Isolate_ptr(isolate), pc) {
            return true;
        }
        Isolate::is_short_builtin_calls_enabled(isolate) && EmbeddedData::IsInCodeRange(&EmbeddedData::FromBlob(), pc)
    }

    /// If the address belongs to the embedded code blob, predictably converts it
    /// to uint32 by calculating offset from the embedded code blob start and
    /// returns true, and false otherwise.
    pub unsafe fn TryGetAddressForHashing(isolate: *mut Isolate, address: usize, hashable_address: *mut u32) -> bool {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return false;
        }
        let mut d = EmbeddedData::FromBlob_Isolate_ptr(isolate);
        if EmbeddedData::IsInCodeRange(&raw const d, address) {
            *hashable_address = EmbeddedData::AddressForHashing(&raw mut d, address);
            return true;
        }
        if Isolate::is_short_builtin_calls_enabled(isolate) {
            d = EmbeddedData::FromBlob();
            if EmbeddedData::IsInCodeRange(&raw const d, address) {
                *hashable_address = EmbeddedData::AddressForHashing(&raw mut d, address);
                return true;
            }
        }
        false
    }

    /// Returns the corresponding builtin ID if lookup succeeds, and kNoBuiltinId
    /// otherwise.
    pub unsafe fn TryLookupCode(isolate: *mut Isolate, address: usize) -> Builtin {
        // Mksnapshot calls this while the embedded blob is not available yet.
        if Isolate::embedded_blob_code(isolate).is_null() {
            return builtin::NoBuiltinId;
        }
        let mut builtin = EmbeddedData::TryLookupCode(&EmbeddedData::FromBlob_Isolate_ptr(isolate), address);
        if Isolate::is_short_builtin_calls_enabled(isolate) && !Builtins::IsBuiltinId_Builtin(builtin) {
            builtin = EmbeddedData::TryLookupCode(&EmbeddedData::FromBlob(), address);
        }
        if !Builtins::IsBuiltinId_Builtin(builtin) {
            // When shared pointer compression cage is enabled and it has the embedded
            // code blob copy then it could have been used regardless of whether the
            // isolate uses it or knows about it or not (see
            // InstructionStream::OffHeapInstructionStart()).
            // So, this blob has to be checked too.
            let code_range = IsolateGroup::GetCodeRange(IsolateGroup::current());
            if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
                builtin = EmbeddedData::TryLookupCode(&EmbeddedData::FromBlob_CodeRange_ptr(code_range), address);
            }
        }
        builtin
    }

    /// During snapshot creation, we first create an executable off-heap area
    /// containing all off-heap code. The area is guaranteed to be contiguous.
    /// Note that this only applies when building the snapshot, e.g. for
    /// mksnapshot. Otherwise, off-heap code is embedded directly into the binary.
    pub unsafe fn CreateOffHeapOffHeapInstructionStream(
        isolate: *mut Isolate,
        code: *mut *mut u8,
        code_size: *mut u32,
        data: *mut *mut u8,
        data_size: *mut u32,
    ) {
        // Create the embedded blob from scratch using the current Isolate's heap.
        let mut d = EmbeddedData::NewFromIsolate(isolate);
        // Allocate the backing store that will contain the embedded blob in this
        // Isolate. The backing store is on the native heap, *not* on V8's garbage-
        // collected heap.
        let page_allocator = GetPlatformPageAllocator();
        let alignment =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator) as u32;
        let requested_allocation_code_address =
            AlignedAddress_void(Heap::GetRandomMmapAddr(Isolate::heap(isolate)), alignment as usize);
        let allocation_code_size = RoundUp_u32(EmbeddedData::code_size(&raw const d), alignment as isize);
        let allocated_code_bytes = AllocatePages(
            page_allocator,
            allocation_code_size as usize,
            alignment as usize,
            PageAllocator::kReadWrite,
            PageAllocator_AllocationHint::new().WithAddress(requested_allocation_code_address),
        ) as *mut u8;
        rt::check!(!allocated_code_bytes.is_null(), V8_Fatal, c"(allocated_code_bytes) != nullptr");
        let requested_allocation_data_address =
            AlignedAddress_void(Heap::GetRandomMmapAddr(Isolate::heap(isolate)), alignment as usize);
        let allocation_data_size = RoundUp_u32(EmbeddedData::data_size(&raw const d), alignment as isize);
        let allocated_data_bytes = AllocatePages(
            page_allocator,
            allocation_data_size as usize,
            alignment as usize,
            PageAllocator::kReadWrite,
            PageAllocator_AllocationHint::new().WithAddress(requested_allocation_data_address),
        ) as *mut u8;
        rt::check!(!allocated_data_bytes.is_null(), V8_Fatal, c"(allocated_data_bytes) != nullptr");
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
        if (*v8_flags.p()).experimental_flush_embedded_blob_icache.to_bool() {
            FlushInstructionCache_void_ptr(
                allocated_code_bytes as *mut rt::c_void,
                EmbeddedData::code_size(&raw const d) as usize,
            );
        }
        rt::check!(
            SetPermissions_void_ptr(
                page_allocator,
                allocated_code_bytes as *mut rt::c_void,
                allocation_code_size as usize,
                PageAllocator::kReadExecute
            ),
            V8_Fatal,
            c"SetPermissions(page_allocator, allocated_code_bytes, allocation_code_size, PageAllocator::kReadExecute)"
        );
        rt::memcpy(
            allocated_data_bytes as *mut rt::c_void,
            EmbeddedData::data(&raw const d) as *const rt::c_void,
            EmbeddedData::data_size(&raw const d) as usize,
        );
        rt::check!(
            SetPermissions_void_ptr(
                page_allocator,
                allocated_data_bytes as *mut rt::c_void,
                allocation_data_size as usize,
                PageAllocator::kRead
            ),
            V8_Fatal,
            c"SetPermissions(page_allocator, allocated_data_bytes, allocation_data_size, PageAllocator::kRead)"
        );
        *code = allocated_code_bytes;
        *code_size = EmbeddedData::code_size(&raw const d);
        *data = allocated_data_bytes;
        *data_size = EmbeddedData::data_size(&raw const d);
        EmbeddedData::Dispose(&raw mut d);
    }

    pub unsafe fn FreeOffHeapOffHeapInstructionStream(code: *mut u8, code_size: u32, data: *mut u8, data_size: u32) {
        let page_allocator = GetPlatformPageAllocator();
        let page_size =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator) as u32;
        FreePages(page_allocator, code as *mut rt::c_void, RoundUp_u32(code_size, page_size as isize) as usize);
        FreePages(page_allocator, data as *mut rt::c_void, RoundUp_u32(data_size, page_size as isize) as usize);
    }
}

pub unsafe fn FinalizeEmbeddedCodeTargets(isolate: *mut Isolate, blob: *mut EmbeddedData) {
    const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
    let mut builtin = Builtins::kFirst;
    while builtin <= Builtins::kLast {
        {
            let code = Builtins::code(Isolate::builtins(isolate), builtin);
            rt::local!(on_heap_it, RelocIterator);
            RelocIterator::ctor_Tagged_Code(on_heap_it, code, FinalizeEmbeddedCodeTargets_kRelocMask);
            rt::local!(off_heap_it, RelocIterator);
            RelocIterator::ctor_EmbeddedData_ptr(off_heap_it, blob, code, FinalizeEmbeddedCodeTargets_kRelocMask);
            // On these platforms we emit relative builtin-to-builtin
            // jumps for isolate independent builtins in the snapshot. This fixes up the
            // relative jumps to the right offsets in the snapshot.
            // See also: InstructionStream::IsIsolateIndependent.
            while !RelocIteratorBase::<RelocInfo>::done(on_heap_it as *const RelocIteratorBase<RelocInfo>) {
                let rinfo = RelocIteratorBase::<RelocInfo>::rinfo(on_heap_it as *mut RelocIteratorBase<RelocInfo>);
                let target_code = Code::FromTargetAddress(RelocInfo::target_address(rinfo));
                rt::check!(
                    Builtins::IsIsolateIndependentBuiltin(target_code),
                    V8_Fatal,
                    c"Builtins::IsIsolateIndependentBuiltin(target_code)"
                );
                // Do not emit write-barrier for off-heap writes.
                RelocInfo::set_off_heap_target_address(
                    RelocIteratorBase::<RelocInfo>::rinfo(off_heap_it as *mut RelocIteratorBase<RelocInfo>),
                    EmbeddedData::InstructionStartOf(blob, Code::builtin_id(target_code.op_arrow())),
                    FLUSH_ICACHE_IF_NEEDED,
                );
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(on_heap_it as *mut RelocIteratorBase<RelocInfo>);
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(off_heap_it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
        op_inc(&raw mut builtin);
    }
}

pub const FinalizeEmbeddedCodeTargets_kRelocMask: i32 = 6;

pub unsafe fn EnsureRelocatable(code: internal_Tagged_c3d49<Code>) {
    if Code::relocation_size(code.op_arrow()) == 0 {
        return;
    }
    // On some architectures (arm) the builtin might have a non-empty reloc
    // info containing a CONST_POOL entry. These entries don't have to be
    // updated when InstructionStream object is relocated, so it's safe to drop
    // the reloc info alltogether. If it wasn't the case then we'd have to store
    // it in the metadata.
    {
        rt::local!(it, RelocIterator);
        RelocIterator::ctor_Tagged_Code(it, code, kAllModesMask);
        while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
            let _cmp = base_CmpEQImpl_T_T_424_d2581(
                RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>)),
                RelocInfo::CONST_POOL,
            );
            rt::check!(_cmp, V8_Fatal, c"it.rinfo()->rmode() == RelocInfo::CONST_POOL");
            RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
        }
    }
}

impl EmbeddedData {
    /// Create the embedded blob from the given Isolate's heap state.
    pub unsafe fn NewFromIsolate(isolate: *mut Isolate) -> Self {
        let builtins = Isolate::builtins(isolate);
        // Store instruction stream lengths and offsets.
        rt::local!(layout_descriptions, vector_LayoutDescription);
        vector_LayoutDescription::__Cr_ctor_usize_7e17f(layout_descriptions, Self::kTableSize as usize);
        let _layout_descriptions = rt::guard(layout_descriptions);
        rt::local!(offset_descriptions, vector_BuiltinLookupEntry);
        vector_BuiltinLookupEntry::__Cr_ctor_usize_7e17f(offset_descriptions, Self::kTableSize as usize);
        let _offset_descriptions = rt::guard(offset_descriptions);
        let mut saw_unsafe_builtin = false;
        let mut raw_code_size: u32 = 0;
        let mut raw_data_size: u32 = 0;
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut reordered_builtins = vector_i32::new();
        let _reordered_builtins = rt::guard(&raw mut reordered_builtins);
        if (*v8_flags.p()).reorder_builtins.to_bool() && BuiltinsCallGraph::all_hash_matched(BuiltinsCallGraph::Get()) {
            // TODO(ishell, v8:13938): avoid the binary size overhead for non-mksnapshot
            // binaries.
            rt::local!(sorter, BuiltinsSorter);
            BuiltinsSorter::ctor(sorter);
            let _sorter = rt::guard(sorter);
            let mut builtin_sizes = vector_BigO::new();
            let _builtin_sizes = rt::guard(&raw mut builtin_sizes);
            let mut i = Builtins::kFirst;
            while i <= Builtins::kLast {
                let code = Builtins::code(builtins, i);
                let instruction_size = Code::instruction_size(code.op_arrow()) as u32;
                let padding_size = Self::PadAndAlignCode(instruction_size as i32) as u32;
                vector_BigO::__Cr_push_back_T_7444b(&raw mut builtin_sizes, padding_size);
                op_inc(&raw mut i);
            }
            {
                rt::temp!(t_1, vector_i32);
                BuiltinsSorter::SortBuiltins(
                    t_1.p(),
                    sorter,
                    (*v8_flags.p()).turbo_profiling_input.value(),
                    &raw const builtin_sizes,
                );
                vector_i32::__Cr_op_assign_T_3184f(&raw mut reordered_builtins, t_1.live());
            }
            let _cmp =
                CmpEQImpl_usize_i32(vector_i32::size(&raw const reordered_builtins), crate::builtin_definitions::COUNT);
            rt::check!(_cmp, V8_Fatal, c"reordered_builtins.size() == Builtins::kBuiltinCount");
        }
        for embedded_index in 0..crate::builtin_definitions::COUNT as u32 {
            let mut builtin: Builtin = if vector_i32::empty(&raw const reordered_builtins) {
                embedded_index as Builtin
            } else {
                *vector_i32::op_index(&raw mut reordered_builtins, embedded_index as usize)
            };
            let code = Builtins::code(builtins, builtin);
            // Sanity-check that the given builtin is isolate-independent.
            if !Code::IsIsolateIndependent(code.op_arrow(), isolate) {
                saw_unsafe_builtin = true;
                rt::fprintf(
                    *stderr.p(),
                    c"%s is not isolate-independent.\n".as_ptr(),
                    rt::va!(Builtins::name(builtin)),
                );
            }
            let instruction_size = Code::instruction_size(code.op_arrow()) as u32;
            // We use builtin id as index in layout_descriptions.
            let builtin_id = builtin;
            let layout_desc = vector_LayoutDescription::op_index(layout_descriptions, builtin_id as usize);
            (*layout_desc).instruction_offset = raw_code_size;
            (*layout_desc).instruction_length = instruction_size;
            (*layout_desc).metadata_offset = raw_data_size;
            // Align the start of each section.
            raw_code_size = raw_code_size.wrapping_add(Self::PadAndAlignCode(instruction_size as i32) as u32);
            raw_data_size =
                raw_data_size.wrapping_add(Self::PadAndAlignData(Code::metadata_size(code.op_arrow())) as u32);
            // We use embedded index as index in offset_descriptions.
            let offset_desc = vector_BuiltinLookupEntry::op_index(offset_descriptions, embedded_index as usize);
            (*offset_desc).end_offset = raw_code_size;
            (*offset_desc).builtin_id = builtin as u32;
        }
        rt::check!(!saw_unsafe_builtin, V8_Fatal, c"One or more builtins marked as isolate-independent either contains isolate-dependent code or aliases the off-heap trampoline register. If in doubt, ask jgruber@");
        // Allocate space for the code section, value-initialized to 0.
        let blob_code_size = Self::RawCodeOffset().wrapping_add(raw_code_size);
        let blob_code = rt::operator_new(rt::array_size::<u8>(blob_code_size as usize, 0)) as *mut u8;
        blob_code.write_bytes(0, blob_code_size as usize);
        // Allocate space for the data section, value-initialized to 0.
        let blob_data_size = Self::FixedDataSize().wrapping_add(raw_data_size);
        let blob_data = rt::operator_new(rt::array_size::<u8>(blob_data_size as usize, 0)) as *mut u8;
        blob_data.write_bytes(0, blob_data_size as usize);
        // Initially zap the entire blob, effectively padding the alignment area
        // between two builtins with int3's (on x64/ia32).
        ZapCode(blob_code as usize, blob_code_size as usize);
        // Hash relevant parts of the Isolate's heap and store the result.
        let hash = Isolate::HashIsolateForEmbeddedBlob(isolate);
        (blob_data.offset(Self::IsolateHashOffset() as isize) as *mut usize).write_unaligned(hash);
        // Write the layout_descriptions tables.
        rt::memcpy_inline(
            blob_data.offset(Self::LayoutDescriptionTableOffset() as isize) as *mut rt::c_void,
            vector_LayoutDescription::data(layout_descriptions) as *const rt::c_void,
            Self::LayoutDescriptionTableSize() as usize,
        );
        // Write the builtin_offset_descriptions tables.
        rt::memcpy_inline(
            blob_data.offset(Self::BuiltinLookupEntryTableOffset() as isize) as *mut rt::c_void,
            vector_BuiltinLookupEntry::data(offset_descriptions) as *const rt::c_void,
            Self::BuiltinLookupEntryTableSize() as usize,
        );
        // .. and the variable-size data section.
        let raw_metadata_start = blob_data.offset(Self::RawMetadataOffset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(builtins, builtin);
            let offset = (*vector_LayoutDescription::op_index(layout_descriptions, builtin as usize)).metadata_offset;
            let dst = raw_metadata_start.offset(offset as isize);
            rt::memcpy(
                dst as *mut rt::c_void,
                Code::metadata_start(code.op_arrow()) as *mut u8 as *const rt::c_void,
                Code::metadata_size(code.op_arrow()) as usize,
            );
            op_inc(&raw mut builtin);
        }
        rt::check!(kMaxPCRelativeCodeRangeInMB == 0 || raw_code_size as usize <= kMaxPCRelativeCodeRangeInMB * MB as usize, V8_Fatal, c"kMaxPCRelativeCodeRangeInMB implies static_cast<size_t>(raw_code_size) <= kMaxPCRelativeCodeRangeInMB * MB");
        // .. and the variable-size code section.
        let raw_code_start = blob_code.offset(Self::RawCodeOffset() as isize);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            let code = Builtins::code(builtins, builtin);
            let offset =
                (*vector_LayoutDescription::op_index(layout_descriptions, builtin as usize)).instruction_offset;
            let dst = raw_code_start.offset(offset as isize);
            rt::memcpy(
                dst as *mut rt::c_void,
                Code::instruction_start(code.op_arrow()) as *mut u8 as *const rt::c_void,
                Code::instruction_size(code.op_arrow()) as usize,
            );
            op_inc(&raw mut builtin);
        }
        let mut d = Self::new(blob_code, blob_code_size, blob_data, blob_data_size);
        // Fix up call targets that point to other embedded builtins.
        FinalizeEmbeddedCodeTargets(isolate, &raw mut d);
        // Hash the blob and store the result.
        let data_hash = Self::CreateEmbeddedBlobDataHash(&raw const d);
        (blob_data.offset(Self::EmbeddedBlobDataHashOffset() as isize) as *mut usize).write_unaligned(data_hash);
        let code_hash = Self::CreateEmbeddedBlobCodeHash(&raw const d);
        (blob_data.offset(Self::EmbeddedBlobCodeHashOffset() as isize) as *mut usize).write_unaligned(code_hash);
        // Ensure that InterpreterEntryTrampolineForProfiling is relocatable.
        // See v8_flags.interpreted_frames_native_stack for details.
        EnsureRelocatable(Builtins::code(builtins, builtin::InterpreterEntryTrampolineForProfiling));
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            Self::PrintStatistics(&raw const d);
        }
        d
    }

    pub unsafe fn CreateEmbeddedBlobDataHash(this: *const Self) -> usize {
        // Hash the entire data section except the embedded blob hash fields
        // themselves.
        let payload = base_Vector_d161b::<u8>::new_T_usize(
            (*this).data_.offset(EmbeddedData_CreateEmbeddedBlobDataHash_kFirstHashedDataOffset as isize),
            (*this).data_size_.wrapping_sub(EmbeddedData_CreateEmbeddedBlobDataHash_kFirstHashedDataOffset) as usize,
        );
        Checksum(payload) as usize
    }
}

pub const EmbeddedData_CreateEmbeddedBlobDataHash_kFirstHashedDataOffset: u32 = 16;

impl EmbeddedData {
    pub unsafe fn CreateEmbeddedBlobCodeHash(this: *const Self) -> usize {
        rt::check!((*v8_flags.p()).text_is_readable.to_bool(), V8_Fatal, c"v8_flags.text_is_readable");
        let payload = base_Vector_d161b::<u8>::new_T_usize((*this).code_, (*this).code_size_ as usize);
        Checksum(payload) as usize
    }

    pub unsafe fn GetBuiltinId(this: *const Self, embedded_index: u32) -> Builtin {
        let builtin = Builtins::FromInt((*Self::BuiltinLookupEntry(this, embedded_index)).builtin_id as i32);
        builtin
    }

    pub unsafe fn PrintStatistics(this: *const Self) {
        let kCount = crate::builtin_definitions::COUNT;
        rt::local!(sizes, [i32; crate::builtin_definitions::COUNT as usize]);
        const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
        for i in 0..kCount {
            *(sizes as *mut i32).offset(i as isize) = Self::InstructionSizeOf(this, Builtins::FromInt(i)) as i32;
        }
        // Sort for percentiles.
        sort_i32_ptr(&raw mut (*sizes)[0], (sizes as *mut i32).offset(kCount as isize));
        PrintF(c"EmbeddedData:\n".as_ptr(), rt::va!());
        PrintF(
            c"  Total size:                  %d\n".as_ptr(),
            rt::va!(Self::code_size(this).wrapping_add(Self::data_size(this)) as i32),
        );
        PrintF(c"  Data size:                   %d\n".as_ptr(), rt::va!(Self::data_size(this) as i32));
        PrintF(c"  Code size:                   %d\n".as_ptr(), rt::va!(Self::code_size(this) as i32));
        PrintF(c"  Instruction size (50th percentile): %d\n".as_ptr(), rt::va!((*sizes)[1268]));
        PrintF(c"  Instruction size (75th percentile): %d\n".as_ptr(), rt::va!((*sizes)[1902]));
        PrintF(c"  Instruction size (90th percentile): %d\n".as_ptr(), rt::va!((*sizes)[2283]));
        PrintF(c"  Instruction size (99th percentile): %d\n".as_ptr(), rt::va!((*sizes)[2511]));
        PrintF(c"\n".as_ptr(), rt::va!());
    }
}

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
    pub code_: *const u8,
    pub code_size_: u32,
    /// The data section contains both descriptions of the code section (hashes,
    /// offsets, sizes) and metadata describing InstructionStream objects (see
    /// InstructionStream::MetadataStart()). It is guaranteed to have read
    /// permissions.
    pub data_: *const u8,
    pub data_size_: u32,
}
const _: () = assert!(offset_of!(EmbeddedData_LayoutDescription, instruction_offset) == (0 * kUInt32Size) as usize);
const _: () = assert!(offset_of!(EmbeddedData_LayoutDescription, instruction_length) == (1 * kUInt32Size) as usize);
const _: () = assert!(offset_of!(EmbeddedData_LayoutDescription, metadata_offset) == (2 * kUInt32Size) as usize);
const _: () = assert!(offset_of!(EmbeddedData_BuiltinLookupEntry, end_offset) == (0 * kUInt32Size) as usize);
const _: () = assert!(offset_of!(EmbeddedData_BuiltinLookupEntry, builtin_id) == (1 * kUInt32Size) as usize);

impl EmbeddedData {
    /// Returns the global embedded blob (usually physically located in .text and
    /// .rodata).
    #[inline]
    pub unsafe fn FromBlob() -> Self {
        Self::new(
            Isolate::CurrentEmbeddedBlobCode(),
            Isolate::CurrentEmbeddedBlobCodeSize(),
            Isolate::CurrentEmbeddedBlobData(),
            Isolate::CurrentEmbeddedBlobDataSize(),
        )
    }

    /// Returns a potentially remapped embedded blob (see also
    /// MaybeRemapEmbeddedBuiltinsIntoCodeRange).
    #[inline]
    pub unsafe fn FromBlob_Isolate_ptr(isolate: *mut Isolate) -> Self {
        Self::new(
            Isolate::embedded_blob_code(isolate),
            Isolate::embedded_blob_code_size(isolate),
            Isolate::embedded_blob_data(isolate),
            Isolate::embedded_blob_data_size(isolate),
        )
    }

    /// Returns a potentially remapped embedded blob (see also
    /// MaybeRemapEmbeddedBuiltinsIntoCodeRange).
    #[inline]
    pub unsafe fn FromBlob_CodeRange_ptr(code_range: *mut CodeRange) -> Self {
        Self::new(
            CodeRange::embedded_blob_code_copy(code_range),
            Isolate::CurrentEmbeddedBlobCodeSize(),
            Isolate::CurrentEmbeddedBlobData(),
            Isolate::CurrentEmbeddedBlobDataSize(),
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
    pub unsafe fn FromBlobForPc(isolate: *mut Isolate, maybe_builtin_pc: usize) -> Self {
        let d = Self::FromBlob_Isolate_ptr(isolate);
        if Self::IsInCodeRange(&raw const d, maybe_builtin_pc) {
            return d;
        }
        if Isolate::is_short_builtin_calls_enabled(isolate) {
            let global_d = Self::FromBlob();
            // If the pc does not belong to the embedded code blob we should be using
            // the un-embedded one.
            if Self::IsInCodeRange(&raw const global_d, maybe_builtin_pc) {
                return global_d;
            }
        }
        // When shared pointer compression cage is enabled and it has the embedded
        // code blob copy then it could have been used regardless of whether the
        // isolate uses it or knows about it or not (see
        // InstructionStream::OffHeapInstructionStart()).
        // So, this blob has to be checked too.
        let code_range = IsolateGroup::GetCodeRange(IsolateGroup::current());
        if !code_range.is_null() && !CodeRange::embedded_blob_code_copy(code_range).is_null() {
            let remapped_d = Self::FromBlob_CodeRange_ptr(code_range);
            // If the pc does not belong to the embedded code blob we should be
            // using the un-embedded one.
            if Self::IsInCodeRange(&raw const remapped_d, maybe_builtin_pc) {
                return remapped_d;
            }
        }
        d
    }

    #[inline]
    pub unsafe fn code(this: *const Self) -> *const u8 { (*this).code_ }

    #[inline]
    pub unsafe fn code_size(this: *const Self) -> u32 { (*this).code_size_ }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data_ }

    #[inline]
    pub unsafe fn data_size(this: *const Self) -> u32 { (*this).data_size_ }

    #[inline]
    pub unsafe fn IsInCodeRange(this: *const Self, pc: usize) -> bool {
        let start = (*this).code_ as usize;
        start <= pc && pc < start.wrapping_add((*this).code_size_ as usize)
    }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {
        if !((*this).code_ as *mut u8).is_null() {
            rt::operator_delete((*this).code_ as *mut rt::c_void);
        }
        (*this).code_ = std::ptr::null::<u8>();
        if !((*this).data_ as *mut u8).is_null() {
            rt::operator_delete((*this).data_ as *mut rt::c_void);
        }
        (*this).data_ = std::ptr::null::<u8>();
    }

    #[inline]
    pub unsafe fn AddressForHashing(this: *mut Self, addr: usize) -> u32 {
        let start = (*this).code_ as usize;
        addr.wrapping_sub(start) as u32
    }
}

/// Blob layout information for a single instruction stream.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedData_LayoutDescription {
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
pub struct EmbeddedData_BuiltinLookupEntry {
    /// The end offset (including padding) of builtin, the end_offset field
    /// should be in ascending order in the array in snapshot, because we will
    /// use it in TryLookupCode. It should be equal to
    /// LayoutDescription[builtin_id].instruction_offset +
    /// PadAndAlignCode(length)
    pub end_offset: u32,
    /// The id of builtin.
    pub builtin_id: u32,
}

impl EmbeddedData {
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

    pub const kTableSize: u32 = crate::builtin_definitions::COUNT as u32;

    #[inline]
    pub unsafe fn EmbeddedBlobDataHashOffset() -> u32 { 0 }

    #[inline]
    pub unsafe fn EmbeddedBlobDataHashSize() -> u32 { kSizetSize as u32 }

    #[inline]
    pub unsafe fn EmbeddedBlobCodeHashOffset() -> u32 {
        Self::EmbeddedBlobDataHashOffset().wrapping_add(Self::EmbeddedBlobDataHashSize())
    }

    #[inline]
    pub unsafe fn EmbeddedBlobCodeHashSize() -> u32 { kSizetSize as u32 }

    #[inline]
    pub unsafe fn IsolateHashOffset() -> u32 {
        Self::EmbeddedBlobCodeHashOffset().wrapping_add(Self::EmbeddedBlobCodeHashSize())
    }

    #[inline]
    pub unsafe fn IsolateHashSize() -> u32 { kSizetSize as u32 }

    #[inline]
    pub unsafe fn LayoutDescriptionTableOffset() -> u32 {
        Self::IsolateHashOffset().wrapping_add(Self::IsolateHashSize())
    }

    #[inline]
    pub unsafe fn LayoutDescriptionTableSize() -> u32 {
        (size_of::<EmbeddedData_LayoutDescription>() as u32).wrapping_mul(Self::kTableSize)
    }

    #[inline]
    pub unsafe fn BuiltinLookupEntryTableOffset() -> u32 {
        Self::LayoutDescriptionTableOffset().wrapping_add(Self::LayoutDescriptionTableSize())
    }

    #[inline]
    pub unsafe fn BuiltinLookupEntryTableSize() -> u32 {
        (size_of::<EmbeddedData_BuiltinLookupEntry>() as u32).wrapping_mul(Self::kTableSize)
    }

    #[inline]
    pub unsafe fn FixedDataSize() -> u32 {
        Self::BuiltinLookupEntryTableOffset().wrapping_add(Self::BuiltinLookupEntryTableSize())
    }

    /// The variable-size data section starts here.
    #[inline]
    pub unsafe fn RawMetadataOffset() -> u32 { Self::FixedDataSize() }

    /// Code is in its own dedicated section.
    #[inline]
    pub unsafe fn RawCodeOffset() -> u32 { 0 }

    #[inline]
    pub unsafe fn new(code: *const u8, code_size: u32, data: *const u8, data_size: u32) -> Self {
        Self { code_: code, code_size_: code_size, data_: data, data_size_: data_size }
    }

    #[inline]
    pub unsafe fn RawCode(this: *const Self) -> *const u8 { (*this).code_.offset(Self::RawCodeOffset() as isize) }

    #[inline]
    pub unsafe fn LayoutDescription(this: *const Self, builtin: Builtin) -> *const EmbeddedData_LayoutDescription {
        let descs = (*this).data_.offset(Self::LayoutDescriptionTableOffset() as isize)
            as *const EmbeddedData_LayoutDescription;
        descs.offset(builtin as isize)
    }

    #[inline]
    pub unsafe fn BuiltinLookupEntry(this: *const Self, index: u32) -> *const EmbeddedData_BuiltinLookupEntry {
        let entries = (*this).data_.offset(Self::BuiltinLookupEntryTableOffset() as isize)
            as *const EmbeddedData_BuiltinLookupEntry;
        entries.offset(index as isize)
    }

    #[inline]
    pub unsafe fn RawMetadata(this: *const Self) -> *const u8 {
        (*this).data_.offset(Self::RawMetadataOffset() as isize)
    }

    #[inline]
    pub unsafe fn PadAndAlignCode(size: i32) -> i32 {
        // Ensure we have at least one byte trailing the actual builtin
        // instructions which we can later fill with int3.
        RoundUp::<{ -64 }, 64>(size.wrapping_add(1))
    }

    #[inline]
    pub unsafe fn PadAndAlignData(size: i32) -> i32 {
        // Ensure we have at least one byte trailing the actual builtin
        // instructions which we can later fill with int3.
        RoundUp::<{ -4 }, 4>(size)
    }
}
