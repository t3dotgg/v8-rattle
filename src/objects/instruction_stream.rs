// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instruction-stream-inl.h, src/objects/instruction-stream.cc, src/objects/instruction-stream.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::optional::{OptionalMoveBaseWriteBarrierPromise, optional};
use crate::src::base::logging::{check, check_eq_2};
use crate::src::base::memory::memory;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::reloc_info::{ICacheFlushMode, RelocInfo, RelocIterator, WritableRelocIterator};
use crate::src::codegen::x64::assembler_x64::APPLY_MASK;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::code_memory_access::{JitAllocationType, ThreadIsolation, WritableJitAllocation};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, CODE_ALIGNMENT, INT_SIZE, OBJECT_ALIGNMENT_MASK, PROTECTED_POINTER_SIZE,
    RELAXED_STORE, RELEASE_STORE, UINT32_SIZE,
};
use crate::src::copies::base::macros::round_up;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{trusted_cast, try_cast_tagged_union, unchecked_cast, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{CastTraitsCode, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::copy_bytes;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{builtin_definitions::builtin, src::heap::heap_layout::HeapLayout};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStream {
    pub base: TrustedObject,
}

rt::derives!(InstructionStream, base: TrustedObject);
const _: () = assert!(CODE_ALIGNMENT >= InstructionStream::HEADER_SIZE as isize);

pub type InstructionStreamEnum = u32;
impl InstructionStream {
    pub const ISTREAM_FIELDS_START_OFFSET: InstructionStreamEnum = (size_of::<TrustedObject>() - 1) as u32;
    pub const CODE_OFFSET: InstructionStreamEnum = Self::ISTREAM_FIELDS_START_OFFSET + 1;
    pub const CODE_OFFSET_END: InstructionStreamEnum =
        Self::CODE_OFFSET.wrapping_add(PROTECTED_POINTER_SIZE as u32).wrapping_sub(1);
    pub const RELOCATION_INFO_OFFSET: InstructionStreamEnum = Self::CODE_OFFSET_END + 1;
    pub const RELOCATION_INFO_OFFSET_END: InstructionStreamEnum =
        Self::RELOCATION_INFO_OFFSET.wrapping_add(PROTECTED_POINTER_SIZE as u32).wrapping_sub(1);
    pub const DATA_START: InstructionStreamEnum = Self::RELOCATION_INFO_OFFSET_END + 1;
    pub const DATA_START_END: InstructionStreamEnum = Self::DATA_START.wrapping_add(0).wrapping_sub(1);
    pub const BODY_SIZE_OFFSET: InstructionStreamEnum = Self::DATA_START_END + 1;
    pub const BODY_SIZE_OFFSET_END: InstructionStreamEnum =
        Self::BODY_SIZE_OFFSET.wrapping_add(UINT32_SIZE as u32).wrapping_sub(1);
    pub const CONSTANT_POOL_OFFSET_OFFSET: InstructionStreamEnum = Self::BODY_SIZE_OFFSET_END + 1;
    pub const CONSTANT_POOL_OFFSET_OFFSET_END: InstructionStreamEnum =
        Self::CONSTANT_POOL_OFFSET_OFFSET.wrapping_add(0).wrapping_sub(1);
    pub const UNALIGNED_SIZE: InstructionStreamEnum = Self::CONSTANT_POOL_OFFSET_OFFSET_END + 1;
    pub const UNALIGNED_SIZE_END: InstructionStreamEnum = Self::UNALIGNED_SIZE
        .wrapping_add(
            (Self::UNALIGNED_SIZE.wrapping_add(OBJECT_ALIGNMENT_MASK as u32) & !OBJECT_ALIGNMENT_MASK as u32)
                .wrapping_sub(Self::UNALIGNED_SIZE),
        )
        .wrapping_sub(1);
    pub const HEADER_SIZE: InstructionStreamEnum = Self::UNALIGNED_SIZE_END + 1;
    pub const HEADER_SIZE_END: InstructionStreamEnum = Self::HEADER_SIZE.wrapping_add(0).wrapping_sub(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierPromise {
    pub _empty: u8,
}

impl WriteBarrierPromise {
    #[inline]
    pub unsafe fn new(host: Tagged<InstructionStream>) -> Self { Self { _empty: 0 } }
}

impl InstructionStream {
    /// The metadata section is aligned to this value.
    pub const METADATA_ALIGNMENT: i32 = INT_SIZE;

    #[inline]
    pub unsafe fn trailing_padding_size_for(body_size: u32) -> i32 {
        round_up(Self::HEADER_SIZE.wrapping_add(body_size)).wrapping_sub(Self::HEADER_SIZE).wrapping_sub(body_size)
            as i32
    }

    #[inline]
    pub unsafe fn size_for(body_size: i32) -> i32 {
        (Self::HEADER_SIZE as i32)
            .wrapping_add(body_size)
            .wrapping_add(Self::trailing_padding_size_for(body_size as u32))
    }

    /// We do two things to ensure CODE_ALIGNMENT of the entry address:
    /// 1) Add CODE_ALIGNMENT_MINUS_CODE_HEADER padding once in the beginning of every
    ///    MemoryChunk.
    /// 2) Round up all IStream allocations to a multiple of CODE_ALIGNMENT, see
    ///    trailing_padding_size_for.
    /// Together, the IStream object itself will always start at offset
    /// CODE_ALIGNMENT_MINUS_CODE_HEADER, which aligns the entry to CODE_ALIGNMENT.
    pub const CODE_ALIGNMENT_MINUS_CODE_HEADER: i32 = (CODE_ALIGNMENT - Self::HEADER_SIZE as isize) as i32;

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The size of the entire body section, containing instructions and inlined
    /// metadata.
    #[inline]
    pub unsafe fn body_size(&self) -> u32 { self.read_field::<u32>(Self::BODY_SIZE_OFFSET as usize) }

    #[inline]
    pub unsafe fn constant_pool(&self) -> usize { NULL_ADDRESS }

    #[inline(always)]
    pub unsafe fn initialize(
        self_: TaggedHeapObject,
        map: Tagged<Map>,
        body_size: u32,
        constant_pool_offset: i32,
        reloc_info: Tagged<TrustedByteArray>,
    ) -> Tagged<Self> {
        {
            rt::object!(
                WritableJitAllocation,
                writable_allocation = ThreadIsolation::register_instruction_stream_allocation(
                    self_.address(),
                    Self::size_for(body_size as i32) as usize,
                    false
                )
            );
            check_eq_2!(
                Self::size_for(body_size as i32),
                writable_allocation.size(),
                c"InstructionStream::SizeFor(body_size) == writable_allocation.size()"
            );
            writable_allocation.write_header_slot_map(map, RELAXED_STORE);
            writable_allocation.write_header_slot_u32(body_size);
            // During the Code initialization process, InstructionStream::code is
            // briefly unset (the Code object has not been allocated yet). In this state
            // it is only visible through heap iteration.
            writable_allocation.write_header_slot_smi(Smi::zero(), RELEASE_STORE);
            rt::dcheck!(!HeapLayout::in_young_generation_heap_object(reloc_info.base));
            writable_allocation
                .write_protected_pointer_header_slot::<TrustedByteArray, 8, _, 8>(reloc_info, RELAXED_STORE);
            // Clear header padding
            writable_allocation.clear_bytes(
                Self::UNALIGNED_SIZE as usize,
                (Self::HEADER_SIZE as i32 - Self::UNALIGNED_SIZE as i32) as usize,
            );
            // Clear trailing padding.
            writable_allocation.clear_bytes(
                Self::HEADER_SIZE.wrapping_add(body_size) as usize,
                Self::trailing_padding_size_for(body_size) as usize,
            );
        }
        let istream = trusted_cast::<Self, HeapObject, _, Tagged<Self>>(self_);
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_tagged(istream),
            istream.raw_protected_pointer_field(Self::RELOCATION_INFO_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(reloc_info),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        istream
    }

    /// Copy from compilation artifacts stored in CodeDesc to the target on-heap
    /// objects.
    ///
    /// Note this is quite convoluted for historical reasons. The CodeDesc buffer
    /// contains instructions, a part of inline metadata, and the relocation info.
    /// Additionally, the unwinding_info is stored in a separate buffer
    /// `desc.unwinding_info`. In this method, we copy all these parts into the
    /// final on-heap representation.
    ///
    /// The off-heap representation:
    ///
    /// CodeDesc.buffer:
    ///
    /// +-------------------
    /// | instructions
    /// +-------------------
    /// | inline metadata
    /// | .. safepoint table
    /// | .. handler table
    /// | .. constant pool
    /// | .. code comments
    /// +-------------------
    /// | reloc info
    /// +-------------------
    ///
    /// CodeDesc.unwinding_info:  .. the unwinding info.
    ///
    /// This is transformed into the on-heap representation, where
    /// InstructionStream contains all instructions and inline metadata, and a
    /// pointer to the relocation info byte array.
    #[inline(always)]
    pub unsafe fn finalize(
        &self,
        code: Tagged<Code>,
        reloc_info: Tagged<TrustedByteArray>,
        desc: CodeDesc,
        heap: Ptr<Heap>,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let promise = optional::<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise>::new();
        // Copy the relocation info first before we unlock the Jit allocation.
        // TODO(sroettger): reloc info should live in protected memory.
        // DCHECK_EQ(reloc_info->ulength().value(), static_cast<uint32_t>(desc.reloc_size));
        copy_bytes(reloc_info.begin(), desc.buffer.offset(desc.reloc_offset as isize), desc.reloc_size as usize);
        {
            rt::object!(
                WritableJitAllocation,
                writable_allocation = ThreadIsolation::lookup_jit_allocation(
                    self.address(),
                    Self::size_for(self.body_size() as i32) as usize,
                    JitAllocationType::InstructionStream,
                    true
                )
            );
            // Copy code and inline metadata.
            writable_allocation.copy_code(Self::HEADER_SIZE as usize, desc.buffer, desc.instr_size as usize);
            writable_allocation.copy_data(
                (Self::HEADER_SIZE as i32).wrapping_add(desc.instr_size) as usize,
                desc.unwinding_info,
                desc.unwinding_info_size as usize,
            );
            rt::dcheck!(desc.body_size() == desc.instr_size.wrapping_add(desc.unwinding_info_size));
            // DCHECK_EQ(code->body_size(), code->instruction_size() + code->metadata_size());
            promise.emplace(Ptr::to(&mut self.relocate_from_desc(
                writable_allocation,
                heap,
                desc.p(),
                self.constant_pool(),
                no_gc.p(),
            )));
            // Publish the code pointer after the istream has been fully initialized.
            writable_allocation.write_protected_pointer_header_slot_code(code, RELEASE_STORE);
        }
        Self::validate_js_dispatch_handles(heap, desc.p());
        // Trigger the write barriers after we dropped the JIT write permissions.
        self.relocate_from_desc_write_barriers(heap, desc.p(), self.constant_pool(), promise.deref_mut(), no_gc.p());
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(self.p().cast()),
            self.raw_protected_pointer_field(Self::CODE_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged(code),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Publishes the Code object by linking the instruction stream and
        // transitioning its CPT entrypoint tag from kUninitializedEntrypointTag to
        // the final executable tag (e.g., JS_ENTRYPOINT_TAG) by setting the
        // instruction start.
        code.set_instruction_stream_and_instruction_start(
            IsolateForSandbox::from_isolate(heap.isolate()),
            Tagged::from_ptr(self.p()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        code.publish(heap.isolate());
        code.wrapper().set_code(code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        code.flush_i_cache();
    }

    #[inline(always)]
    pub unsafe fn is_fully_initialized(&self) -> bool { self.raw_code(ACQUIRE_LOAD).ne(Smi::zero().base) }

    #[inline]
    pub unsafe fn raw_code(&self, tag: AcquireLoadTag) -> TaggedUnion<Union<Smi, Code>, TaggedObject> {
        let value = self.raw_protected_pointer_field(Self::CODE_OFFSET as i32).base.acquire_load();
        rt::dcheck!(!HeapLayout::in_young_generation(value));
        // DCHECK(is_smi(value) || TrustedHeapLayout::in_trusted_space(Cast<HeapObject>(value)));
        unchecked_cast(value)
    }

    /// [code]: The associated Code object.
    ///
    /// Set to Smi::zero() during initialization. Heap iterators may see
    /// InstructionStream objects in this state.
    #[inline]
    pub unsafe fn code(&self, tag: AcquireLoadTag) -> Tagged<Code> {
        trusted_cast::<Code, Union<Smi, Code>, _, _>(self.raw_code(tag))
    }

    /// Use when the InstructionStream may be uninitialized:
    #[inline]
    pub unsafe fn try_get_code(&self, code_out: Ptr<Tagged<Code>>, tag: AcquireLoadTag) -> bool {
        let maybe_code = self.raw_code(tag);
        if maybe_code.eq(Smi::zero().base) {
            return false;
        }
        try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(maybe_code, code_out)
    }

    #[inline]
    pub unsafe fn try_get_code_unchecked(&self, code_out: Ptr<Tagged<Code>>, tag: AcquireLoadTag) -> bool {
        let maybe_code = self.raw_code(tag).base;
        if maybe_code.eq(Smi::zero().base) {
            return false;
        }
        *code_out.m() = unchecked_cast(maybe_code);
        true
    }

    /// [relocation_info]: InstructionStream relocation information.
    #[inline]
    pub unsafe fn relocation_info(&self) -> Tagged<TrustedByteArray> {
        self.read_protected_pointer_field::<TrustedByteArray>(Self::RELOCATION_INFO_OFFSET as i32)
    }

    #[inline]
    pub unsafe fn instruction_start(&self) -> usize { self.field_address(Self::HEADER_SIZE as usize) }

    /// Unchecked accessor to be used during GC.
    #[inline]
    pub unsafe fn unchecked_relocation_info(&self) -> Tagged<TrustedByteArray> {
        let value = self.raw_protected_pointer_field(Self::RELOCATION_INFO_OFFSET as i32).base.acquire_load();
        unchecked_cast(value)
    }

    #[inline]
    pub unsafe fn relocation_start(&self) -> Ptr<u8> { self.relocation_info().begin() }

    #[inline]
    pub unsafe fn relocation_end(&self) -> Ptr<u8> { self.relocation_info().end() }

    #[inline]
    pub unsafe fn relocation_size(&self) -> i32 {
        // TODO(375937549): Covert to uint32_t.
        *Ptr::to(&mut self.relocation_info().ulength()).value_move() as i32
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { Self::size_for(self.body_size() as i32) }

    #[inline]
    pub unsafe fn from_target_address(address: usize) -> Tagged<Self> {
        // TODO(jgruber,v8:6666): Support embedded builtins here. We'd need to pass
        // in the current isolate.
        let start = Isolate::current_embedded_blob_code().raw() as usize;
        let end = start.wrapping_add(Isolate::current_embedded_blob_code_size() as usize);
        check!(address < start || address >= end, c"address < start || address >= end");
        let code = HeapObject::from_address(address.wrapping_sub(Self::HEADER_SIZE as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        unchecked_cast_heap_object(code)
    }

    #[inline]
    pub unsafe fn from_entry_address(location_of_address: usize) -> Tagged<Self> {
        let code_entry = *memory::<usize>(location_of_address);
        let code = HeapObject::from_address(code_entry.wrapping_sub(Self::HEADER_SIZE as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        unchecked_cast_heap_object(code)
    }

    /// Relocate the code by delta bytes.
    pub unsafe fn relocate(&self, jit_allocation: Ptr<WritableJitAllocation>, delta: isize) {
        let mut code = <Tagged<Code>>::new();
        if !self.try_get_code_unchecked(code.p(), ACQUIRE_LOAD) {
            return;
        }
        // This is called during evacuation and code.instruction_stream() will point
        // to the old object. So pass this directly to the RelocIterator.
        {
            rt::local!(
                it = WritableRelocIterator::construct(
                    jit_allocation,
                    Tagged::from_ptr(self.p()),
                    self.constant_pool(),
                    *APPLY_MASK.p()
                )
            );
            while !it.done() {
                it.rinfo().apply(delta);
                it.next();
            }
        }
        flush_instruction_cache(self.instruction_start(), self.body_size() as usize);
    }

    /// Migrate code from desc without flushing the instruction cache. This
    /// function will not trigger any write barriers and the caller needs to call
    /// relocate_from_desc_write_barriers afterwards. This is split into two functions,
    /// since the former needs write access to executable memory and we need to
    /// keep this critical section minimal since any memory write poses attack
    /// surface for CFI and will require special validation.
    /// This function performs the relocations but doesn't trigger any write barriers
    /// yet. We skip the write barriers here using SKIP_WRITE_BARRIER_SCOPE but the
    /// caller needs to call relocate_from_desc_write_barriers afterwards.
    pub unsafe fn relocate_from_desc(
        &self,
        jit_allocation: Ptr<WritableJitAllocation>,
        heap: Ptr<Heap>,
        desc: Ptr<CodeDesc>,
        constant_pool: usize,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> WriteBarrierPromise {
        let write_barrier_promise = WriteBarrierPromise::new(Tagged::from_ptr(self.p()));
        let origin = desc.origin;
        let mode_mask = RelocInfo::post_codegen_relocation_mask();
        {
            rt::local!(
                it = WritableRelocIterator::construct(
                    jit_allocation,
                    Tagged::from_ptr(self.p()),
                    constant_pool,
                    mode_mask
                )
            );
            while !it.done() {
                // IMPORTANT:
                // this code needs be stay in sync with relocate_from_desc_write_barriers below.

                let mode = it.rinfo().rmode();
                if RelocInfo::is_embedded_object_mode(mode) {
                    let p = it.rinfo().target_object_handle(origin);
                    it.rinfo().set_target_object_instruction_stream(
                        Tagged::from_ptr(self.p()),
                        p.deref_heap_object(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_code_target_mode(mode) {
                    // Rewrite code handles to direct pointers to the first instruction in the
                    // code object.
                    let p = it.rinfo().target_object_handle(origin);
                    let target_istream =
                        trusted_cast::<Code, HeapObject, _, Tagged<Code>>(p.deref_heap_object()).instruction_stream();
                    it.rinfo().set_target_address_instruction_stream(
                        Tagged::from_ptr(self.p()),
                        target_istream.instruction_start(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_near_builtin_entry(mode) {
                    // Rewrite builtin IDs to PC-relative offset to the builtin entry point.
                    let builtin = it.rinfo().target_builtin_at(origin);
                    let p = Builtins::EntryOf(builtin, heap.isolate());
                    // This won't trigger a write barrier, but setting mode to
                    // UPDATE_WRITE_BARRIER to make it clear that we didn't forget about it
                    // below.
                    it.rinfo().set_target_address_instruction_stream(
                        Tagged::from_ptr(self.p()),
                        p,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                // DCHECK_EQ(p, it.rinfo()->target_address());
                } else if RelocInfo::is_wasm_stub_call(mode) {
                    // Map wasm stub id to builtin.
                    let stub_call_tag = it.rinfo().wasm_call_tag();
                    rt::dcheck!(stub_call_tag < builtin::FirstBytecodeHandler as u32);
                    let builtin = stub_call_tag as Builtin;
                    // Store the builtin address in relocation info.
                    let entry = Builtins::EntryOf(builtin, heap.isolate());
                    it.rinfo().set_wasm_stub_call_address(entry);
                } else if !RelocInfo::is_js_dispatch_handle(mode) {
                    let delta = self.instruction_start().wrapping_sub(desc.buffer.raw() as usize) as isize;
                    it.rinfo().apply(delta);
                }
                it.next();
            }
        }
        write_barrier_promise
    }

    pub unsafe fn relocate_from_desc_write_barriers(
        &self,
        heap: Ptr<Heap>,
        desc: Ptr<CodeDesc>,
        constant_pool: usize,
        write_barrier_promise: Ptr<WriteBarrierPromise>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        let mode_mask = RelocInfo::post_codegen_relocation_mask();
        rt::local!(it = RelocIterator::construct_with_code(self.code(ACQUIRE_LOAD), mode_mask));
        while !it.done() {
            // IMPORTANT:
            // this code needs be stay in sync with relocate_from_desc above.

            let mode = it.rinfo().rmode();
            if RelocInfo::is_embedded_object_mode(mode) {
                let p = it.rinfo().target_object();
                WriteBarrier::for_reloc_info(
                    Tagged::from_ptr(self.p()),
                    it.rinfo(),
                    p,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else if RelocInfo::is_code_target_mode(mode) {
                let target_istream = Self::from_target_address(it.rinfo().target_address());
                WriteBarrier::for_reloc_info(
                    Tagged::from_ptr(self.p()),
                    it.rinfo(),
                    target_istream.base,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else if RelocInfo::is_js_dispatch_handle(mode) {
                let handle = it.rinfo().js_dispatch_handle();
                WriteBarrier::for_js_dispatch_handle_ptr(
                    self.base.base.p(),
                    handle,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            it.next();
        }
    }

    pub unsafe fn validate_js_dispatch_handles(heap: Ptr<Heap>, desc: Ptr<CodeDesc>) {
        if !desc.origin.is_null() {
            let range = desc.origin.js_dispatch_handles();
            for pair in rt::each(range.begin().__i, range.end().__i) {
                let handle = pair.first;
                let expected_arg_count = pair.second;
                let actual_arg_count = heap.isolate().js_dispatch_table().get_parameter_count(handle);
                sbxcheck_eq!(expected_arg_count, actual_arg_count, c"expected_arg_count == actual_arg_count");
            }
        }
    }
}
