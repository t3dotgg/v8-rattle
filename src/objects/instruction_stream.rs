// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instruction-stream-inl.h, src/objects/instruction-stream.cc, src/objects/instruction-stream.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::optional_WriteBarrierPromise;
use crate::lib::__vector::vector::vector_pair_JSDispatchHandle_u16;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_eb435};
use crate::src::base::memory::Memory;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::reloc_info::{
    RelocInfo, RelocIterator, RelocIteratorBase, SKIP_ICACHE_FLUSH, WritableRelocInfo, WritableRelocIterator,
};
use crate::src::codegen::x64::assembler_x64::RelocInfo_kApplyMask;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, thread_isolation_jit_allocation_type};
use crate::src::common::globals::{
    AcquireLoadTag, kAcquireLoad, kCodeAlignment, kIntSize, kObjectAlignmentMask, kProtectedPointerSize, kRelaxedStore,
    kReleaseStore, kUInt32Size,
};
use crate::src::copies::base::macros::RoundUp_64_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    TrustedCast_Tagged_HeapObject, TryCast_Tagged_Code_ptr, internal_TrustedCast_T_SourceLocation_390_44d53,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31, internal_UncheckedCast_Tagged_Object_244_56155,
    internal_UncheckedCast_Tagged_Object_244_822fb,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER_SCOPE, UPDATE_WRITE_BARRIER};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Union_Smi_Code, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::utils::memcopy::CopyBytes;

impl InstructionStream {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// The size of the entire body section, containing instructions and inlined
    /// metadata.
    #[inline]
    pub unsafe fn body_size(this: *const Self) -> u32 {
        HeapObject::ReadField::<u32>(&raw const (*this).base.base, Self::kBodySizeOffset as usize)
    }

    #[inline]
    pub unsafe fn constant_pool(this: *const Self) -> usize { kNullAddress }

    #[inline(always)]
    pub unsafe fn Initialize(
        self_: Tagged_HeapObject,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        body_size: u32,
        constant_pool_offset: i32,
        reloc_info: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        {
            rt::local!(writable_allocation, WritableJitAllocation);
            ThreadIsolation::RegisterInstructionStreamAllocation(
                writable_allocation,
                self_.address(),
                Self::SizeFor(body_size as i32) as usize,
                false,
            );
            let _writable_allocation = rt::guard(writable_allocation);
            let _cmp =
                CmpEQImpl_i32_usize(Self::SizeFor(body_size as i32), WritableJitAllocation::size(writable_allocation));
            rt::check!(_cmp, V8_Fatal, c"InstructionStream::SizeFor(body_size) == writable_allocation.size()");
            WritableJitAllocation::WriteHeaderSlot_Map_0(writable_allocation, map, kRelaxedStore);
            WritableJitAllocation::WriteHeaderSlot_u32_12(writable_allocation, body_size);
            // During the Code initialization process, InstructionStream::code is
            // briefly unset (the Code object has not been allocated yet). In this state
            // it is only visible through heap iteration.
            WritableJitAllocation::WriteHeaderSlot_Smi_4(writable_allocation, Smi::zero(), kReleaseStore);
            WritableJitAllocation::WriteProtectedPointerHeaderSlot_TrustedByteArray_8(
                writable_allocation,
                reloc_info,
                kRelaxedStore,
            );
            // Clear header padding
            WritableJitAllocation::ClearBytes(
                writable_allocation,
                Self::kUnalignedSize as usize,
                (Self::kHeaderSize as i32 - Self::kUnalignedSize as i32) as usize,
            );
            // Clear trailing padding.
            WritableJitAllocation::ClearBytes(
                writable_allocation,
                Self::kHeaderSize.wrapping_add(body_size) as usize,
                Self::TrailingPaddingSizeFor(body_size) as usize,
            );
        }
        let istream = TrustedCast_Tagged_HeapObject::<Self>(self_, SourceLocation::CurrentIfDebug());
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Self>(istream),
            TrustedObject::RawProtectedPointerField(
                istream.op_arrow() as *const TrustedObject,
                Self::kRelocationInfoOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<TrustedByteArray>(
                reloc_info,
            ),
            UPDATE_WRITE_BARRIER,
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
    pub unsafe fn Finalize(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        reloc_info: internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        desc: CodeDesc,
        heap: *mut Heap,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut promise = optional_WriteBarrierPromise::__Cr_new_5e949();
        // Copy the relocation info first before we unlock the Jit allocation.
        // TODO(sroettger): reloc info should live in protected memory.
        CopyBytes::<u8>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                reloc_info.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
            ),
            desc.buffer.offset(desc.reloc_offset as isize),
            desc.reloc_size as usize,
        );
        {
            rt::local!(writable_allocation, WritableJitAllocation);
            ThreadIsolation::LookupJitAllocation(
                writable_allocation,
                HeapObject::address(&raw const (*this).base.base),
                Self::SizeFor(Self::body_size(this) as i32) as usize,
                thread_isolation_jit_allocation_type::kInstructionStream,
                true,
            );
            let _writable_allocation = rt::guard(writable_allocation);
            // Copy code and inline metadata.
            WritableJitAllocation::CopyCode(
                writable_allocation,
                Self::kHeaderSize as usize,
                desc.buffer,
                desc.instr_size as usize,
            );
            WritableJitAllocation::CopyData(
                writable_allocation,
                (Self::kHeaderSize as i32).wrapping_add(desc.instr_size) as usize,
                desc.unwinding_info,
                desc.unwinding_info_size as usize,
            );
            optional_WriteBarrierPromise::emplace_WriteBarrierPromise_0(
                &raw mut promise,
                &mut Self::RelocateFromDesc(
                    this,
                    writable_allocation,
                    heap,
                    &raw const desc,
                    Self::constant_pool(this),
                    &raw const no_gc,
                ),
            );
            // Publish the code pointer after the istream has been fully initialized.
            WritableJitAllocation::WriteProtectedPointerHeaderSlot_Code_4(writable_allocation, code, kReleaseStore);
        }
        Self::ValidateJSDispatchHandles(heap, &raw const desc);
        // Trigger the write barriers after we dropped the JIT write permissions.
        Self::RelocateFromDescWriteBarriers(
            this,
            heap,
            &raw const desc,
            Self::constant_pool(this),
            optional_WriteBarrierPromise::__Cr_op_deref_0bb93(&raw mut promise),
            &raw const no_gc,
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(this as *const TrustedObject),
            TrustedObject::RawProtectedPointerField(this as *const TrustedObject, Self::kCodeOffset as i32),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Code>(code),
            UPDATE_WRITE_BARRIER,
        );
        // Publishes the Code object by linking the instruction stream and
        // transitioning its CPT entrypoint tag from kUninitializedEntrypointTag to
        // the final executable tag (e.g., kJSEntrypointTag) by setting the
        // instruction start.
        Code::SetInstructionStreamAndInstructionStart(
            code.op_arrow(),
            IsolateForSandbox::new_Isolate(Heap::isolate(heap)),
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            UPDATE_WRITE_BARRIER,
        );
        ExposedTrustedObject::Publish(code.op_arrow() as *mut ExposedTrustedObject, Heap::isolate(heap));
        CodeWrapper::set_code(Code::wrapper(code.op_arrow()).op_arrow(), code, UPDATE_WRITE_BARRIER);
        Code::FlushICache(code.op_arrow());
    }

    #[inline(always)]
    pub unsafe fn IsFullyInitialized(this: *mut Self) -> bool {
        Self::raw_code(this, kAcquireLoad).base.base.op_ne::<1>(Smi::zero().base)
    }

    #[inline]
    pub unsafe fn raw_code(this: *const Self, tag: AcquireLoadTag) -> Tagged_Union_Smi_Code {
        let value = TrustedObject::RawProtectedPointerField(this as *const TrustedObject, Self::kCodeOffset as i32)
            .base
            .Acquire_Load();
        internal_UncheckedCast_Tagged_Object_244_822fb::<internal_Union_e13b5<Smi, Code>>(value)
    }

    /// [code]: The associated Code object.
    ///
    /// Set to Smi::zero() during initialization. Heap iterators may see
    /// InstructionStream objects in this state.
    #[inline]
    pub unsafe fn code(this: *const Self, tag: AcquireLoadTag) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<Code, Code>(
            Self::raw_code(this, tag),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Use when the InstructionStream may be uninitialized:
    #[inline]
    pub unsafe fn TryGetCode(
        this: *const Self,
        code_out: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        tag: AcquireLoadTag,
    ) -> bool {
        let maybe_code = Self::raw_code(this, tag);
        if maybe_code.base.base.op_eq::<1>(Smi::zero().base) {
            return false;
        }
        TryCast_Tagged_Code_ptr::<Code>(maybe_code, code_out)
    }

    #[inline]
    pub unsafe fn TryGetCodeUnchecked(
        this: *const Self,
        code_out: *mut internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        tag: AcquireLoadTag,
    ) -> bool {
        let maybe_code = Self::raw_code(this, tag).base;
        if maybe_code.base.op_eq::<1>(Smi::zero().base) {
            return false;
        }
        *code_out = internal_UncheckedCast_Tagged_Object_244_56155::<Code>(maybe_code);
        true
    }

    /// [relocation_info]: InstructionStream relocation information.
    #[inline]
    pub unsafe fn relocation_info(this: *const Self) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<TrustedByteArray>(
            this as *const TrustedObject,
            Self::kRelocationInfoOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize {
        HeapObject::field_address(&raw const (*this).base.base, Self::kHeaderSize as usize)
    }

    /// Unchecked accessor to be used during GC.
    #[inline]
    pub unsafe fn unchecked_relocation_info(
        this: *const Self,
    ) -> internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject> {
        let value =
            TrustedObject::RawProtectedPointerField(this as *const TrustedObject, Self::kRelocationInfoOffset as i32)
                .base
                .Acquire_Load();
        internal_UncheckedCast_Tagged_Object_244_56155::<TrustedByteArray>(value)
    }

    #[inline]
    pub unsafe fn relocation_start(this: *const Self) -> *mut u8 {
        PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            Self::relocation_info(this).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
    }

    #[inline]
    pub unsafe fn relocation_end(this: *const Self) -> *mut u8 {
        PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
            Self::relocation_info(this).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
        )
    }

    #[inline]
    pub unsafe fn relocation_size(this: *const Self) -> i32 {
        // TODO(375937549): Covert to uint32_t.
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            Self::relocation_info(this).op_arrow() as *const TrustedFixedArrayBase,
        )) as i32
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> i32 { Self::SizeFor(Self::body_size(this) as i32) }

    #[inline]
    pub unsafe fn FromTargetAddress(address: usize) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        // TODO(jgruber,v8:6666): Support embedded builtins here. We'd need to pass
        // in the current isolate.
        let start = Isolate::CurrentEmbeddedBlobCode() as usize;
        let end = start.wrapping_add(Isolate::CurrentEmbeddedBlobCodeSize() as usize);
        rt::check!(address < start || address >= end, V8_Fatal, c"address < start || address >= end");
        let code = HeapObject::FromAddress(address.wrapping_sub(Self::kHeaderSize as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Self>(code)
    }

    #[inline]
    pub unsafe fn FromEntryAddress(location_of_address: usize) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let code_entry = *Memory::<usize>(location_of_address);
        let code = HeapObject::FromAddress(code_entry.wrapping_sub(Self::kHeaderSize as usize));
        // Unchecked cast because we can't rely on the map currently not being a
        // forwarding pointer.
        internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Self>(code)
    }

    /// Relocate the code by delta bytes.
    pub unsafe fn Relocate(this: *mut Self, jit_allocation: *mut WritableJitAllocation, delta: isize) {
        let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
        if !Self::TryGetCodeUnchecked(this, &raw mut code, kAcquireLoad) {
            return;
        }
        // This is called during evacuation and code.instruction_stream() will point
        // to the old object. So pass this directly to the RelocIterator.
        {
            rt::local!(it, WritableRelocIterator);
            WritableRelocIterator::ctor(
                it,
                jit_allocation,
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                Self::constant_pool(this),
                *RelocInfo_kApplyMask.p(),
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                WritableRelocInfo::apply(
                    RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                    delta,
                );
                RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                );
            }
        }
        FlushInstructionCache(Self::instruction_start(this), Self::body_size(this) as usize);
    }

    /// Migrate code from desc without flushing the instruction cache. This
    /// function will not trigger any write barriers and the caller needs to call
    /// RelocateFromDescWriteBarriers afterwards. This is split into two functions,
    /// since the former needs write access to executable memory and we need to
    /// keep this critical section minimal since any memory write poses attack
    /// surface for CFI and will require special validation.
    /// This function performs the relocations but doesn't trigger any write barriers
    /// yet. We skip the write barriers here using SKIP_WRITE_BARRIER_SCOPE but the
    /// caller needs to call RelocateFromDescWriteBarriers afterwards.
    pub unsafe fn RelocateFromDesc(
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        heap: *mut Heap,
        desc: *const CodeDesc,
        constant_pool: usize,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> InstructionStream_WriteBarrierPromise {
        let write_barrier_promise =
            InstructionStream_WriteBarrierPromise::new(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this));
        let origin = (*desc).origin;
        let mode_mask = RelocInfo::PostCodegenRelocationMask();
        {
            rt::local!(it, WritableRelocIterator);
            WritableRelocIterator::ctor(
                it,
                jit_allocation,
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                constant_pool,
                mode_mask,
            );
            while !RelocIteratorBase::<WritableRelocInfo>::done(it as *const RelocIteratorBase<WritableRelocInfo>) {
                // IMPORTANT:
                // this code needs be stay in sync with RelocateFromDescWriteBarriers below.

                let mode = RelocInfo::rmode(RelocIteratorBase::<WritableRelocInfo>::rinfo(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                ) as *const RelocInfo);
                if RelocInfo::IsEmbeddedObjectMode(mode) {
                    let p = RelocInfo::target_object_handle(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *mut RelocInfo,
                        origin,
                    );
                    WritableRelocInfo::set_target_object_Tagged_InstructionStream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        p.internal_op_deref_const_e170f(),
                        SKIP_WRITE_BARRIER_SCOPE,
                        SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::IsCodeTargetMode(mode) {
                    // Rewrite code handles to direct pointers to the first instruction in the
                    // code object.
                    let p = RelocInfo::target_object_handle(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>)
                            as *mut RelocInfo,
                        origin,
                    );
                    let target_istream = Code::instruction_stream(
                        TrustedCast_Tagged_HeapObject::<Code>(
                            p.internal_op_deref_const_e170f(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    );
                    WritableRelocInfo::set_target_address_Tagged_InstructionStream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        Self::instruction_start(target_istream.op_arrow()),
                        SKIP_WRITE_BARRIER_SCOPE,
                        SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::IsNearBuiltinEntry(mode) {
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
                    WritableRelocInfo::set_target_address_Tagged_InstructionStream(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        p,
                        UPDATE_WRITE_BARRIER,
                        SKIP_ICACHE_FLUSH,
                    );
                } else if RelocInfo::IsWasmStubCall(mode) {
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
                } else if !RelocInfo::IsJSDispatchHandle(mode) {
                    let delta = Self::instruction_start(this).wrapping_sub((*desc).buffer as usize) as isize;
                    WritableRelocInfo::apply(
                        RelocIteratorBase::<WritableRelocInfo>::rinfo(it as *mut RelocIteratorBase<WritableRelocInfo>),
                        delta,
                    );
                }
                RelocIteratorBase::<WritableRelocInfo>::internal_next_5a58e(
                    it as *mut RelocIteratorBase<WritableRelocInfo>,
                );
            }
        }
        write_barrier_promise
    }

    pub unsafe fn RelocateFromDescWriteBarriers(
        this: *mut Self,
        heap: *mut Heap,
        desc: *const CodeDesc,
        constant_pool: usize,
        write_barrier_promise: *mut InstructionStream_WriteBarrierPromise,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let mode_mask = RelocInfo::PostCodegenRelocationMask();
        {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_Code(it, Self::code(this, kAcquireLoad), mode_mask);
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                // IMPORTANT:
                // this code needs be stay in sync with RelocateFromDesc above.

                let mode =
                    RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>));
                if RelocInfo::IsEmbeddedObjectMode(mode) {
                    let p = RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    WriteBarrier::ForRelocInfo(
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                        p,
                        UPDATE_WRITE_BARRIER,
                    );
                } else if RelocInfo::IsCodeTargetMode(mode) {
                    let target_istream =
                        Self::FromTargetAddress(RelocInfo::target_address(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )));
                    WriteBarrier::ForRelocInfo(
                        internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                        RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>),
                        target_istream.base,
                        UPDATE_WRITE_BARRIER,
                    );
                } else if RelocInfo::IsJSDispatchHandle(mode) {
                    let handle = RelocInfo::js_dispatch_handle(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    WriteBarrier::ForJSDispatchHandle(&raw mut (*this).base.base, handle, UPDATE_WRITE_BARRIER);
                }
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }

    pub unsafe fn ValidateJSDispatchHandles(heap: *mut Heap, desc: *const CodeDesc) {
        if !(*desc).origin.is_null() {
            let range_1 = AssemblerBase::js_dispatch_handles((*desc).origin as *const AssemblerBase);
            for pair in rt::each(
                vector_pair_JSDispatchHandle_u16::begin_const(range_1).__i_,
                vector_pair_JSDispatchHandle_u16::end_const(range_1).__i_,
            ) {
                let handle = (*pair).first;
                let expected_arg_count = (*pair).second;
                let actual_arg_count =
                    JSDispatchTable::GetParameterCount(Isolate::js_dispatch_table(Heap::isolate(heap)), handle);
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected_arg_count, actual_arg_count);
                rt::check!(_cmp, V8_Fatal, c"expected_arg_count == actual_arg_count");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStream {
    pub base: TrustedObject,
}

impl InstructionStream {
    /// The metadata section is aligned to this value.
    pub const kMetadataAlignment: i32 = kIntSize;

    #[inline]
    pub unsafe fn TrailingPaddingSizeFor(body_size: u32) -> i32 {
        RoundUp_64_u32(Self::kHeaderSize.wrapping_add(body_size))
            .wrapping_sub(Self::kHeaderSize)
            .wrapping_sub(body_size) as i32
    }

    #[inline]
    pub unsafe fn SizeFor(body_size: i32) -> i32 {
        (Self::kHeaderSize as i32).wrapping_add(body_size).wrapping_add(Self::TrailingPaddingSizeFor(body_size as u32))
    }
}

pub type InstructionStream_Enum = u32;
impl InstructionStream {
    pub const ISTREAM_FIELDS_StartOffset: InstructionStream_Enum = (size_of::<TrustedObject>() - 1) as u32;
    pub const kCodeOffset: InstructionStream_Enum = 4;
    pub const kCodeOffsetEnd: InstructionStream_Enum =
        (InstructionStream::kCodeOffset as usize + kProtectedPointerSize as usize - 1) as u32;
    pub const kRelocationInfoOffset: InstructionStream_Enum = 8;
    pub const kRelocationInfoOffsetEnd: InstructionStream_Enum =
        (InstructionStream::kRelocationInfoOffset as usize + kProtectedPointerSize as usize - 1) as u32;
    pub const kDataStart: InstructionStream_Enum = 12;
    pub const kDataStartEnd: InstructionStream_Enum = (InstructionStream::kDataStart as usize + 0 - 1) as u32;
    pub const kBodySizeOffset: InstructionStream_Enum = 12;
    pub const kBodySizeOffsetEnd: InstructionStream_Enum =
        (InstructionStream::kBodySizeOffset as usize + kUInt32Size as usize - 1) as u32;
    pub const kConstantPoolOffsetOffset: InstructionStream_Enum = 16;
    pub const kConstantPoolOffsetOffsetEnd: InstructionStream_Enum =
        (InstructionStream::kConstantPoolOffsetOffset as usize + 0 - 1) as u32;
    pub const kUnalignedSize: InstructionStream_Enum = 16;
    pub const kUnalignedSizeEnd: InstructionStream_Enum = (InstructionStream::kUnalignedSize as usize
        + (((InstructionStream::kUnalignedSize as usize + kObjectAlignmentMask as usize)
            & !kObjectAlignmentMask as usize)
            - InstructionStream::kUnalignedSize as usize)
        - 1) as u32;
    pub const kHeaderSize: InstructionStream_Enum = 16;
    pub const kHeaderSizeEnd: InstructionStream_Enum = (InstructionStream::kHeaderSize as usize + 0 - 1) as u32;

    /// We do two things to ensure kCodeAlignment of the entry address:
    /// 1) Add kCodeAlignmentMinusCodeHeader padding once in the beginning of every
    ///    MemoryChunk.
    /// 2) Round up all IStream allocations to a multiple of kCodeAlignment, see
    ///    TrailingPaddingSizeFor.
    /// Together, the IStream object itself will always start at offset
    /// kCodeAlignmentMinusCodeHeader, which aligns the entry to kCodeAlignment.
    pub const kCodeAlignmentMinusCodeHeader: i32 = (kCodeAlignment - Self::kHeaderSize as isize) as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStream_WriteBarrierPromise {
    pub _empty: u8,
}

impl InstructionStream_WriteBarrierPromise {
    #[inline]
    pub unsafe fn new(host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>) -> Self { Self { _empty: 0 } }
}
