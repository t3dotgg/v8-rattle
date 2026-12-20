// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instruction-stream-inl.h, src/objects/instruction-stream.cc, src/objects/instruction-stream.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::optional::{OptionalMoveBaseWriteBarrierPromise, optional_2};
use crate::lib::vector::VectorJSDispatchHandle;
use crate::src::base::logging::{check, cmp_eq_impl_7, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::memory::memory;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::reloc_info::{
    ICacheFlushMode, RelocInfo, RelocIterator, RelocIteratorBase, WritableRelocInfo, WritableRelocIterator,
};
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
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{CastTraitsCode, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::utils::memcopy::copy_bytes;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStream {
    pub base: TrustedObject,
}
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
    pub unsafe fn body_size(this: *const Self) -> u32 {
        HeapObject::read_field::<u32>(&raw const (*this).base.base, Self::BODY_SIZE_OFFSET as usize)
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> usize { NULL_ADDRESS }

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
            let _cmp = cmp_eq_impl_i32_usize(
                Self::size_for(body_size as i32),
                WritableJitAllocation::size(writable_allocation),
            );
            rt::check!(_cmp, v8_fatal, c"InstructionStream::SizeFor(body_size) == writable_allocation.size()");
            WritableJitAllocation::write_header_slot_map(writable_allocation, map, RELAXED_STORE);
            WritableJitAllocation::write_header_slot_u32(writable_allocation, body_size);
            // During the Code initialization process, InstructionStream::code is
            // briefly unset (the Code object has not been allocated yet). In this state
            // it is only visible through heap iteration.
            WritableJitAllocation::write_header_slot_smi(writable_allocation, Smi::zero(), RELEASE_STORE);
            WritableJitAllocation::write_protected_pointer_header_slot::<
                Tagged<TrustedByteArray>,
                TrustedByteArray,
                8,
                8,
            >(writable_allocation, reloc_info, RELAXED_STORE);
            // Clear header padding
            WritableJitAllocation::clear_bytes(
                writable_allocation,
                Self::UNALIGNED_SIZE as usize,
                (Self::HEADER_SIZE as i32 - Self::UNALIGNED_SIZE as i32) as usize,
            );
            // Clear trailing padding.
            WritableJitAllocation::clear_bytes(
                writable_allocation,
                Self::HEADER_SIZE.wrapping_add(body_size) as usize,
                Self::trailing_padding_size_for(body_size) as usize,
            );
        }
        let istream = trusted_cast::<TaggedHeapObject, Tagged<Self>, Self, HeapObject>(self_);
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_tagged::<Self>(istream),
            TrustedObject::raw_protected_pointer_field(
                istream.arrow() as *const TrustedObject,
                Self::RELOCATION_INFO_OFFSET as i32,
            ),
            <Tagged<TrustedObject>>::from_tagged::<TrustedByteArray>(reloc_info),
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
        this: *mut Self,
        code: Tagged<Code>,
        reloc_info: Tagged<TrustedByteArray>,
        desc: CodeDesc,
        heap: *mut Heap,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut promise = optional_2::<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise>::new();
        // Copy the relocation info first before we unlock the Jit allocation.
        // TODO(sroettger): reloc info should live in protected memory.
        copy_bytes::<u8>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                reloc_info.arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ),
            desc.buffer.offset(desc.reloc_offset as isize),
            desc.reloc_size as usize,
        );
        {
            rt::object!(
                WritableJitAllocation,
                writable_allocation = ThreadIsolation::lookup_jit_allocation(
                    HeapObject::address(&raw const (*this).base.base),
                    Self::size_for(Self::body_size(this) as i32) as usize,
                    JitAllocationType::InstructionStream,
                    true
                )
            );
            // Copy code and inline metadata.
            WritableJitAllocation::copy_code(
                writable_allocation,
                Self::HEADER_SIZE as usize,
                desc.buffer,
                desc.instr_size as usize,
            );
            WritableJitAllocation::copy_data(
                writable_allocation,
                (Self::HEADER_SIZE as i32).wrapping_add(desc.instr_size) as usize,
                desc.unwinding_info,
                desc.unwinding_info_size as usize,
            );
            optional_2::<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise>::emplace(
                &raw mut promise,
                &mut Self::relocate_from_desc(
                    this,
                    writable_allocation,
                    heap,
                    &raw const desc,
                    Self::constant_pool(this),
                    &raw const no_gc,
                ),
            );
            // Publish the code pointer after the istream has been fully initialized.
            WritableJitAllocation::write_protected_pointer_header_slot_code(writable_allocation, code, RELEASE_STORE);
        }
        Self::validate_js_dispatch_handles(heap, &raw const desc);
        // Trigger the write barriers after we dropped the JIT write permissions.
        Self::relocate_from_desc_write_barriers(
            this,
            heap,
            &raw const desc,
            Self::constant_pool(this),
            optional_2::<WriteBarrierPromise, OptionalMoveBaseWriteBarrierPromise>::deref_mut(&raw mut promise),
            &raw const no_gc,
        );
        WriteBarrier::for_protected_pointer(
            <Tagged<TrustedObject>>::from_ptr(this as *const TrustedObject),
            TrustedObject::raw_protected_pointer_field(this as *const TrustedObject, Self::CODE_OFFSET as i32),
            <Tagged<TrustedObject>>::from_tagged::<Code>(code),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Publishes the Code object by linking the instruction stream and
        // transitioning its CPT entrypoint tag from kUninitializedEntrypointTag to
        // the final executable tag (e.g., JS_ENTRYPOINT_TAG) by setting the
        // instruction start.
        Code::set_instruction_stream_and_instruction_start(
            code.arrow(),
            IsolateForSandbox::new::<Isolate>(Heap::isolate(heap)),
            <Tagged<Self>>::from_ptr(this),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::publish(code.arrow() as *mut ExposedTrustedObject, Heap::isolate(heap));
        CodeWrapper::set_code(Code::wrapper(code.arrow()).arrow(), code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Code::flush_i_cache(code.arrow());
    }

    #[inline(always)]
    pub unsafe fn is_fully_initialized(this: *mut Self) -> bool {
        Self::raw_code(this, ACQUIRE_LOAD).base.base.ne(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn raw_code(this: *const Self, tag: AcquireLoadTag) -> TaggedUnion<Union<Smi, Code>, TaggedObject> {
        let value = TrustedObject::raw_protected_pointer_field(this as *const TrustedObject, Self::CODE_OFFSET as i32)
            .base
            .acquire_load();
        unchecked_cast::<TaggedUnion<Union<Smi, Code>, TaggedObject>>(value)
    }

    /// [code]: The associated Code object.
    ///
    /// Set to Smi::zero() during initialization. Heap iterators may see
    /// InstructionStream objects in this state.
    #[inline]
    pub unsafe fn code(this: *const Self, tag: AcquireLoadTag) -> Tagged<Code> {
        trusted_cast::<TaggedUnion<Union<Smi, Code>, TaggedObject>, Tagged<Code>, Code, Union<Smi, Code>>(
            Self::raw_code(this, tag),
        )
    }

    /// Use when the InstructionStream may be uninitialized:
    #[inline]
    pub unsafe fn try_get_code(this: *const Self, code_out: *mut Tagged<Code>, tag: AcquireLoadTag) -> bool {
        let maybe_code = Self::raw_code(this, tag);
        if maybe_code.base.base.eq(Smi::zero().base) {
            return false;
        }
        try_cast_tagged_union::<Union<Smi, Code>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
            maybe_code, code_out,
        )
    }

    #[inline]
    pub unsafe fn try_get_code_unchecked(this: *const Self, code_out: *mut Tagged<Code>, tag: AcquireLoadTag) -> bool {
        let maybe_code = Self::raw_code(this, tag).base;
        if maybe_code.base.eq(Smi::zero().base) {
            return false;
        }
        *code_out = unchecked_cast::<Tagged<Code>>(maybe_code);
        true
    }

    /// [relocation_info]: InstructionStream relocation information.
    #[inline]
    pub unsafe fn relocation_info(this: *const Self) -> Tagged<TrustedByteArray> {
        TrustedObject::read_protected_pointer_field::<TrustedByteArray>(
            this as *const TrustedObject,
            Self::RELOCATION_INFO_OFFSET as i32,
        )
    }

    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize {
        HeapObject::field_address(&raw const (*this).base.base, Self::HEADER_SIZE as usize)
    }

    /// Unchecked accessor to be used during GC.
    #[inline]
    pub unsafe fn unchecked_relocation_info(this: *const Self) -> Tagged<TrustedByteArray> {
        let value = TrustedObject::raw_protected_pointer_field(
            this as *const TrustedObject,
            Self::RELOCATION_INFO_OFFSET as i32,
        )
        .base
        .acquire_load();
        unchecked_cast::<Tagged<TrustedByteArray>>(value)
    }

    #[inline]
    pub unsafe fn relocation_start(this: *const Self) -> *mut u8 {
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            Self::relocation_info(this).arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
        )
    }

    #[inline]
    pub unsafe fn relocation_end(this: *const Self) -> *mut u8 {
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::end(
            Self::relocation_info(this).arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
        )
    }

    #[inline]
    pub unsafe fn relocation_size(this: *const Self) -> i32 {
        // TODO(375937549): Covert to uint32_t.
        *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            Self::relocation_info(this).arrow() as *const TrustedFixedArrayBase
        )) as i32
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { Self::size_for(Self::body_size(this) as i32) }

    #[inline]
    pub unsafe fn from_target_address(address: usize) -> Tagged<Self> {
        // TODO(jgruber,v8:6666): Support embedded builtins here. We'd need to pass
        // in the current isolate.
        let start = Isolate::current_embedded_blob_code() as usize;
        let end = start.wrapping_add(Isolate::current_embedded_blob_code_size() as usize);
        check!(address < start || address >= end, c"address < start || address >= end");
        let code = HeapObject::from_address(address.wrapping_sub(Self::HEADER_SIZE as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        unchecked_cast_heap_object::<Tagged<Self>>(code)
    }

    #[inline]
    pub unsafe fn from_entry_address(location_of_address: usize) -> Tagged<Self> {
        let code_entry = *memory::<usize>(location_of_address);
        let code = HeapObject::from_address(code_entry.wrapping_sub(Self::HEADER_SIZE as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        unchecked_cast_heap_object::<Tagged<Self>>(code)
    }

    /// Relocate the code by delta bytes.
    pub unsafe fn relocate(this: *mut Self, jit_allocation: *mut WritableJitAllocation, delta: isize) {
        let mut code = <Tagged<Code>>::new();
        if !Self::try_get_code_unchecked(this, &raw mut code, ACQUIRE_LOAD) {
            return;
        }
        // This is called during evacuation and code.instruction_stream() will point
        // to the old object. So pass this directly to the RelocIterator.
        {
            rt::local!(
                it = WritableRelocIterator::construct(
                    jit_allocation,
                    <Tagged<Self>>::from_ptr(this),
                    Self::constant_pool(this),
                    *APPLY_MASK.p()
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                WritableRelocInfo::apply(
                    RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                    delta,
                );
                RelocIteratorBase::<WritableRelocInfo>::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
            }
        }
        flush_instruction_cache(Self::instruction_start(this), Self::body_size(this) as usize);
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
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        desc: *const CodeDesc,
        constant_pool: usize,
        no_gc: *const DisallowGarbageCollection,
    ) -> WriteBarrierPromise {
        let write_barrier_promise = WriteBarrierPromise::new(<Tagged<Self>>::from_ptr(this));
        let origin = (*desc).origin;
        let mode_mask = RelocInfo::post_codegen_relocation_mask();
        {
            rt::local!(
                it = WritableRelocIterator::construct(
                    jit_allocation,
                    <Tagged<Self>>::from_ptr(this),
                    constant_pool,
                    mode_mask
                )
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                // IMPORTANT:
                // this code needs be stay in sync with relocate_from_desc_write_barriers below.

                let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                ) as *const RelocInfo);
                if RelocInfo::is_embedded_object_mode(mode) {
                    let p = RelocInfo::target_object_handle(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *mut RelocInfo,
                        origin,
                    );
                    WritableRelocInfo::set_target_object_instruction_stream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        <Tagged<Self>>::from_ptr(this),
                        p.deref_heap_object(),
                        WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_code_target_mode(mode) {
                    // Rewrite code handles to direct pointers to the first instruction in the
                    // code object.
                    let p = RelocInfo::target_object_handle(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *mut RelocInfo,
                        origin,
                    );
                    let target_istream = Code::instruction_stream(
                        trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(p.deref_heap_object()).arrow(),
                    );
                    WritableRelocInfo::set_target_address_instruction_stream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        <Tagged<Self>>::from_ptr(this),
                        Self::instruction_start(target_istream.arrow()),
                        WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_near_builtin_entry(mode) {
                    // Rewrite builtin IDs to PC-relative offset to the builtin entry point.
                    let builtin = RelocInfo::target_builtin_at(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *mut RelocInfo,
                        origin,
                    );
                    let p = Builtins::EntryOf(builtin, Heap::isolate(heap));
                    // This won't trigger a write barrier, but setting mode to
                    // UPDATE_WRITE_BARRIER to make it clear that we didn't forget about it
                    // below.
                    WritableRelocInfo::set_target_address_instruction_stream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        <Tagged<Self>>::from_ptr(this),
                        p,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        ICacheFlushMode::SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::is_wasm_stub_call(mode) {
                    // Map wasm stub id to builtin.
                    let stub_call_tag = RelocInfo::wasm_call_tag(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<WritableRelocInfo>,
                    ) as *const RelocInfo);
                    let builtin = stub_call_tag as Builtin;
                    // Store the builtin address in relocation info.
                    let entry = Builtins::EntryOf(builtin, Heap::isolate(heap));
                    WritableRelocInfo::set_wasm_stub_call_address(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        entry,
                    );
                } else if !RelocInfo::is_js_dispatch_handle(mode) {
                    let delta = Self::instruction_start(this).wrapping_sub((*desc).buffer as usize) as isize;
                    WritableRelocInfo::apply(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        delta,
                    );
                }
                RelocIteratorBase::<WritableRelocInfo>::next(it as *mut RelocIteratorBase<WritableRelocInfo>);
            }
        }
        write_barrier_promise
    }

    pub unsafe fn relocate_from_desc_write_barriers(
        this: *mut Self,
        heap: *mut Heap,
        desc: *const CodeDesc,
        constant_pool: usize,
        write_barrier_promise: *mut WriteBarrierPromise,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let mode_mask = RelocInfo::post_codegen_relocation_mask();
        {
            rt::local!(it = RelocIterator::construct_with_code(Self::code(this, ACQUIRE_LOAD), mode_mask));
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                // IMPORTANT:
                // this code needs be stay in sync with relocate_from_desc above.

                let mode =
                    RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>));
                if RelocInfo::is_embedded_object_mode(mode) {
                    let p = RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    WriteBarrier::for_reloc_info(
                        <Tagged<Self>>::from_ptr(this),
                        RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                        p,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if RelocInfo::is_code_target_mode(mode) {
                    let target_istream =
                        Self::from_target_address(RelocInfo::target_address(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )));
                    WriteBarrier::for_reloc_info(
                        <Tagged<Self>>::from_ptr(this),
                        RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                        target_istream.base,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                } else if RelocInfo::is_js_dispatch_handle(mode) {
                    let handle = RelocInfo::js_dispatch_handle(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    WriteBarrier::for_js_dispatch_handle_ptr(
                        &raw mut (*this).base.base,
                        handle,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }

    pub unsafe fn validate_js_dispatch_handles(heap: *mut Heap, desc: *const CodeDesc) {
        if !(*desc).origin.is_null() {
            let range = AssemblerBase::js_dispatch_handles((*desc).origin as *const AssemblerBase);
            for pair in rt::each(VectorJSDispatchHandle::begin(range).__i, VectorJSDispatchHandle::end(range).__i) {
                let handle = (*pair).first;
                let expected_arg_count = (*pair).second;
                let actual_arg_count =
                    JSDispatchTable::get_parameter_count(Isolate::js_dispatch_table(Heap::isolate(heap)), handle);
                let _cmp = cmp_eq_impl_7(expected_arg_count, actual_arg_count);
                rt::check!(_cmp, v8_fatal, c"expected_arg_count == actual_arg_count");
            }
        }
    }
}
