// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-write-barrier-inl.h, src/heap/heap-write-barrier.cc, src/heap/heap-write-barrier.h

use crate::include::v8_internal::{IsSharedExternalPointerType, TagRange, kSmiTag, kSmiTagMask};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{NEW_LO_SPACE, NEW_SPACE};
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, SbxCast_MutablePage_BasePage, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot,
};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::{
    SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_SCOPE, UNSAFE_SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, TrustedPointerSlot, internal_kSlotDataSize_4d82c,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_8a87, Tagged_8d14, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Union_Code_BytecodeArray,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union_JSObject_bc8a, internal_Union_e13b5};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer::{TrustedPointerMember, TrustedPointerMember_Union_Code_BytecodeArray_12_13};
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTag, kBytecodeArrayTrustedPointerTag};

impl WriteBarrier {
    #[inline]
    pub unsafe fn CombinedWriteBarrierInternal(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        // Fast path: Marking is off and the host objects is either in the young
        // generation or shared space, for which we don't require remembered sets.
        if !MemoryChunk::PointersFromHereAreInteresting(host_chunk) {
            return;
        }
        // Either marking is on, or the host objects is in the old (non-shared)
        // generation for which we record remembered sets.

        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        // Old to old writes can bail out when marking is off.
        if !MemoryChunk::PointersToHereAreInteresting(value_chunk) {
            return;
        }
        Self::CombinedWriteBarrierInternalSlow(host, host_chunk, slot, value, value_chunk);
    }

    #[inline]
    pub unsafe fn ComputeWriteBarrierModeForObject(
        object: Tagged_HeapObject,
        promise: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> WriteBarrierMode {
        if FlagValues::disable_write_barriers.to_bool() {
            return SKIP_WRITE_BARRIER;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if MemoryChunk::IsMarking(chunk) {
            return UPDATE_WRITE_BARRIER;
        }
        if HeapLayout::InYoungGeneration_MemoryChunk_ptr(chunk, object) {
            return SKIP_WRITE_BARRIER_SCOPE;
        }
        UPDATE_WRITE_BARRIER
    }

    #[inline]
    pub unsafe fn GetWriteBarrierModeForObject(
        ret: *mut WriteBarrierModeScope,
        object: Tagged_HeapObject,
        promise: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let mode = Self::ComputeWriteBarrierModeForObject(object, promise);
        WriteBarrierModeScope::ctor_Tagged_HeapObject(ret, object, mode);
    }

    #[inline]
    pub unsafe fn ForRelocInfo(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        Self::GenerationalForRelocInfo(host, rinfo, value);
        Self::SharedForRelocInfo(host, rinfo, value);
        Self::MarkingForRelocInfo(host, rinfo, value);
    }

    #[inline]
    pub unsafe fn ForValue_Tagged_HeapObject<T: Copy>(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_0ed4d<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_b8bb1<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_351e1<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_2cb8f<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_351e1<T, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForValue_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_23727<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_351e1<T, TaggedImpl<0, usize>>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_CompressedMaybeObjectSlot<T: Copy>(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForTrustedPointer_HeapObject_ptr_T_T_WriteBarrierMode_284_3b801<T: Copy, const N: u16>(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new_usize(slot as usize, TagRange { first: N, last: N }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForTrustedPointer_HeapObject_ptr_T_T_WriteBarrierMode_284_fd2bf<
        T: Copy,
        const N: u16,
        const M: u16,
    >(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new_usize(slot as usize, TagRange { first: N, last: M }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForProtectedPointer_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_a7c91<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_c3d49<T, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::ForProtectedPointer(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(Tagged_HeapObject::new_HeapObject_ptr(
                host,
            )),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_ForProtectedPointer_HeapObject_ptr_TaggedImpl_0_u32_ptr_T_WriteBarr_6f74d<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: internal_Tagged_351e1<internal_Union_e13b5<Smi, T>, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::ForProtectedPointer(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(Tagged_HeapObject::new_HeapObject_ptr(
                host,
            )),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_HeapObject_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_MaybeObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_MaybeObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_HeapObject(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForValue_Object_CompressedMaybeObjectSlot(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForEphemeronHashTable(
        host: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        slot: CompressedObjectSlot,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        if !value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            return;
        }
        let host_chunk = MemoryChunk::FromHeapObject::<EphemeronHashTable>(host);
        let heap_object_value = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(heap_object_value);
        let pointers_from_here_are_interesting = !(*host_chunk).IsYoungOrSharedChunk();
        let is_marking = MemoryChunk::IsMarking(host_chunk);
        if is_marking {
            // Marking barrier: mark value & record slots when marking is on.
            Self::MarkingSlow_1(
                host.base,
                CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base),
                heap_object_value,
            );
            // Only trigger the generation barrier while marking is off. That way we
            // keep the remembered set empty after incremental marking started.
        } else if pointers_from_here_are_interesting && (*value_chunk).IsYoungOrSharedChunk() {
            Self::CombinedGenerationalAndSharedEphemeronBarrierSlow(host, slot.base.address(), heap_object_value);
        }
    }

    #[inline]
    pub unsafe fn ForExternalPointer_IsolateForSandbox(
        isolate: IsolateForSandbox,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        Self::Marking_IsolateForSandbox(isolate, host, slot, handle);
    }

    #[inline]
    pub unsafe fn ForTrustedPointer(
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        value: Tagged_HeapObject,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        // Objects referenced via indirect pointers are currently never allocated in
        // the young generation.
        if !FlagValues::sticky_mark_bits.to_bool() {}
        Self::Marking_TrustedPointerSlot(host, slot);
    }

    #[inline]
    pub unsafe fn ForTrustedPointer_Union_Code_BytecodeArray_12_13(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember_Union_Code_BytecodeArray_12_13,
        value: Tagged_Union_Code_BytecodeArray,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::ForTrustedPointer(
            Tagged_HeapObject::new_HeapObject_ptr(host),
            TrustedPointerSlot::new_usize(slot as usize, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForJSDispatchHandle_Tagged_HeapObject(
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        Self::Marking(host, handle);
    }

    #[inline]
    pub unsafe fn ForJSDispatchHandle(
        host: *mut HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        Self::ForJSDispatchHandle_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(host), handle, mode);
    }

    #[inline]
    pub unsafe fn ForProtectedPointer(
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        if mode == SKIP_WRITE_BARRIER {
            return;
        }
        // Protected pointers are only used within trusted and shared trusted space.
        if MemoryChunk::InWritableSharedSpace(MemoryChunk::FromHeapObject::<TrustedObject>(value)) {
            Self::SharedSlow_Tagged_TrustedObject(host, slot, value);
        }
        Self::Marking_Tagged_TrustedObject(host, slot, value);
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_080e(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: Tagged_8d14,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::ForProtectedPointer(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(Tagged_HeapObject::new_HeapObject_ptr(
                host,
            )),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn ForProtectedPointer_f265(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<0, u32>,
        value: Tagged_8a87,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = Tagged_HeapObject::new();
        if !value
            .base
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut value_object,
            )
        {
            return;
        }
        Self::ForProtectedPointer(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(Tagged_HeapObject::new_HeapObject_ptr(
                host,
            )),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedObject>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn GenerationalForRelocInfo(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        object: Tagged_HeapObject,
    ) {
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return;
        }
        Self::GenerationalBarrierForCodeSlow(host, rinfo, object);
    }

    #[inline]
    pub unsafe fn IsLocalMarking_Isolate(isolate: *mut Isolate) -> bool {
        IsolateData::is_local_marking(Isolate::isolate_data(isolate))
    }

    #[inline]
    pub unsafe fn IsAnyMarking_Isolate(isolate: *mut Isolate) -> bool {
        IsolateData::is_any_marking_active(Isolate::isolate_data(isolate))
    }

    #[inline]
    pub unsafe fn IsMarkingUntrusted(object: Tagged_HeapObject) -> bool {
        MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(object))
    }

    #[inline]
    pub unsafe fn MarkingForTesting(host: Tagged_HeapObject, slot: CompressedObjectSlot, value: Tagged_Object) {
        if !value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            return;
        }
        let value_heap_object = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
        Self::Marking_CompressedHeapObjectSlot(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn Marking_CompressedMaybeObjectSlot(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_MaybeObject,
    ) {
        let mut value_heap_object = Tagged_HeapObject::new();
        if !value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut value_heap_object,
            )
        {
            return;
        }
        // This barrier is called from generated code and from C++ code.
        // There must be no stores of InstructionStream values from generated code and
        // all stores of InstructionStream values in C++ must be handled by
        // CombinedWriteBarrierInternal().
        Self::Marking_CompressedHeapObjectSlot(
            host,
            CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn Marking_CompressedHeapObjectSlot(
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
    ) {
        if !Self::IsMarkingUntrusted(host) {
            return;
        }
        Self::MarkingSlow_0(host, slot, value);
    }

    #[inline]
    pub unsafe fn MarkingForRelocInfo(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        if !Self::IsMarkingUntrusted(host.base) {
            return;
        }
        Self::MarkingSlow_Tagged_InstructionStream(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn SharedForRelocInfo(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let value_chunk = MemoryChunk::FromHeapObject_HeapObject(value);
        if !MemoryChunk::InWritableSharedSpace(value_chunk) {
            return;
        }
        Self::SharedSlow(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn ForArrayBufferExtension_Isolate(
        isolate: *mut Isolate,
        host: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
        extension: *mut ArrayBufferExtension,
    ) {
        if extension.is_null() {
            return;
        }
        if !Self::IsLocalMarking_Isolate(isolate) {
            return;
        }
        Self::MarkingSlow_Tagged_JSArrayBuffer(host, extension);
    }

    #[inline]
    pub unsafe fn Marking_IsolateForSandbox(
        isolate: IsolateForSandbox,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
    ) {
        if !Self::IsAnyMarking_Isolate(isolate.GetIsolate()) {
            return;
        }
        Self::MarkingSlow_ExternalPointerSlot(host, slot, handle);
    }

    #[inline]
    pub unsafe fn Marking_TrustedPointerSlot(host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::MarkingSlow_TrustedPointerSlot(host, slot);
    }

    #[inline]
    pub unsafe fn Marking_Tagged_TrustedObject(
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) {
        if !Self::IsMarkingUntrusted(host.base) {
            return;
        }
        Self::MarkingSlow_Tagged_TrustedObject(host, slot, value);
    }

    #[inline]
    pub unsafe fn Marking(host: Tagged_HeapObject, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::MarkingSlow(host, handle);
    }

    /// Invoked from traced handles where no host object is available.
    #[inline]
    pub unsafe fn MarkingFromTracedHandle(value: Tagged_Object) {
        if !value.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            return;
        }
        Self::MarkingSlowFromTracedHandle(Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug()));
    }

    #[inline]
    pub unsafe fn ForCppHeapPointer(
        host: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        slot: CppHeapPointerSlot,
        value: *mut rt::c_void,
    ) {
        // This is currently a combined barrier for marking both CppHeapPointerTable
        // entry and the `value` object.

        // The global write barrier guard is always armed when the young generation is
        // enabled for CppHeap. We must base these checks on trusted data to avoid
        // desync between table entry and value object.
        if !crate::include::cppgc::internal::write_barrier::WriteBarrier::IsEnabled() {
            return;
        }
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        // The global check is probabilistic and we need an exact check here.
        if MarkingBarrier::is_not_major(marking_barrier) {
            // There is no young-gen CppHeapPointerTable space so we should not mark
            // the table entry in this case.
            Self::GenerationalBarrierForCppHeapPointer(MarkingBarrier::heap(marking_barrier), host, value);
            return;
        }
        // Marking for a full GC is enabled.
        Self::MarkingSlowFromCppHeapWrappable(MarkingBarrier::heap(marking_barrier), host, slot, value);
    }

    #[inline]
    pub unsafe fn GenerationalBarrierForCppHeapPointer(
        heap: *mut Heap,
        host: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        value: *mut rt::c_void,
    ) {
        if value.is_null() {
            return;
        }
        let page = BasePage::FromHeapObject(host.base);
        let space_id = BasePage::owner_identity(page);
        if space_id == NEW_SPACE || space_id == NEW_LO_SPACE {
            return;
        }
        Self::GenerationalBarrierForCppHeapPointerSlow(heap, host, value);
    }
}

rt::thread_local! { pub static current_marking_barrier: *mut MarkingBarrier; }

impl WriteBarrier {
    pub unsafe fn CurrentMarkingBarrier(verification_candidate: Tagged_HeapObject) -> *mut MarkingBarrier {
        let marking_barrier = *current_marking_barrier.p();
        marking_barrier
    }

    pub unsafe fn SetForThread(marking_barrier: *mut MarkingBarrier) -> *mut MarkingBarrier {
        let existing = *current_marking_barrier.p();
        *current_marking_barrier.p() = marking_barrier;
        existing
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_0(host: Tagged_HeapObject, slot: CompressedHeapObjectSlot, value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write_CompressedHeapObjectSlot_0(marking_barrier, host, slot, value);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_1(host: Tagged_HeapObject, slot: CompressedHeapObjectSlot, value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write_CompressedHeapObjectSlot_1(marking_barrier, host, slot, value);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlowFromTracedHandle(value: Tagged_HeapObject) {
        let marking_barrier = Self::CurrentMarkingBarrier(value);
        MarkingBarrier::WriteWithoutHost(marking_barrier, value);
    }

    /// This is currently a combined barrier for marking both the CppHeapPointerTable
    /// entry and the referenced object (if any).
    ///
    /// static
    #[inline(never)]
    pub unsafe fn MarkingSlowFromCppHeapWrappable(
        heap: *mut Heap,
        host: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        slot: CppHeapPointerSlot,
        object: *mut rt::c_void,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        let mut isolate =
            IsolateForPointerCompression::new_Isolate(Heap::isolate(MarkingBarrier::heap(marking_barrier)));
        let table = IsolateForPointerCompression::GetCppHeapPointerTable(&raw mut isolate);
        let space = IsolateForPointerCompression::GetCppHeapPointerTableSpace(&raw mut isolate);
        let handle = slot.Relaxed_LoadHandle();
        CppHeapPointerTable::Mark(table, space, handle, slot.base.address());
        // The check here ensures that a handle (slot) and its object marking state
        // stay in sync to avoid a marked handle pointing to an unmarked object.
        let _cmp = CmpEQImpl_usize_usize(CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer), object as usize);
        rt::check!(_cmp, V8_Fatal, c"table.Get(handle, kAnyCppHeapPointer) == reinterpret_cast<Address>(object)");
        if !object.is_null() {
            CppHeap::WriteBarrier(CppHeap::From(Heap::cpp_heap(heap)), object);
        }
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierForCppHeapPointerSlow(
        heap: *mut Heap,
        host: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        value: *mut rt::c_void,
    ) {
        let cpp_heap = Heap::cpp_heap(heap);
        CppHeap::RememberCrossHeapReferenceIfNeeded(CppHeap::From(cpp_heap), host, value);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_InstructionStream(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        MarkingBarrier::Write_Tagged_InstructionStream(marking_barrier, host, reloc_info, value);
    }

    #[inline(never)]
    pub unsafe fn SharedSlow(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        reloc_info: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let info = MarkCompactCollector::ProcessRelocInfo(host, reloc_info, value);
        let _write_scope = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(info.page_metadata)));
        RememberedSet::<3>::InsertTyped::<3>(info.page_metadata, info.slot_type, info.offset);
    }

    #[inline(never)]
    pub unsafe fn SharedHeapBarrierSlow(object: Tagged_HeapObject, slot: usize) {
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
            SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(chunk), SourceLocation::CurrentIfDebug()),
            MemoryChunk::Offset(chunk, slot),
        );
    }

    #[inline(never)]
    pub unsafe fn SharedSlow_Tagged_TrustedObject(
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) {
        if !MemoryChunk::InWritableSharedSpace(MemoryChunk::FromHeapObject::<TrustedObject>(host)) {
            let host_chunk_metadata = MutablePage::FromHeapObject(Isolate::Current(), host.base);
            RememberedSet::<6>::internal_Insert_MutablePage_ptr_usize_95_e484f::<6>(
                host_chunk_metadata,
                BasePage::Offset(host_chunk_metadata as *const BasePage, slot.base.base.address()),
            );
        }
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_JSArrayBuffer(
        host: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
        extension: *mut ArrayBufferExtension,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        MarkingBarrier::Write_Tagged_JSArrayBuffer(marking_barrier, host, extension);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_ExternalPointerSlot(host: Tagged_HeapObject, slot: ExternalPointerSlot, handle: u32) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        if marking_barrier.is_null() {
            return;
        }
        let isolate = Heap::isolate(MarkingBarrier::heap(marking_barrier));
        if IsSharedExternalPointerType(slot.tag_range()) {
            if MarkingBarrier::is_not_major(marking_barrier)
                && !IsolateData::is_shared_marking(Isolate::isolate_data(isolate))
            {
                return;
            }
        } else if !MarkingBarrier::is_activated(marking_barrier) {
            return;
        }
        let mut isolate_for_compression = IsolateForPointerCompression::new_Isolate(isolate);
        let table = IsolateForPointerCompression::GetExternalPointerTableFor(
            &raw mut isolate_for_compression,
            slot.tag_range(),
        );
        let space = IsolateForPointerCompression::GetExternalPointerTableSpaceFor(
            &raw mut isolate_for_compression,
            slot.tag_range(),
            host.address(),
        );
        ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
        if MarkingBarrier::is_minor(marking_barrier) && HeapLayout::InYoungGeneration_Tagged_HeapObject(host) {
            let host_page = MutablePage::FromHeapObject(isolate, host);
            RememberedSet::<7>::internal_Insert_MutablePage_ptr_usize_95_e484f::<7>(
                host_page,
                BasePage::Offset(host_page as *const BasePage, slot.base.address()),
            );
        }
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_TrustedPointerSlot(host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        MarkingBarrier::Write(marking_barrier, host, slot);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow_Tagged_TrustedObject(
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
    ) {
        let marking_barrier = Self::CurrentMarkingBarrier(host.base);
        MarkingBarrier::Write_ProtectedPointerSlot_0(marking_barrier, host.base, slot, value.base);
    }

    #[inline(never)]
    pub unsafe fn MarkingSlow(host: Tagged_HeapObject, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let marking_barrier = Self::CurrentMarkingBarrier(host);
        // The JSDispatchTable is only marked during major GC so we can skip the
        // barrier if we're only doing a minor GC.
        // This is mostly an optimization, but it does help avoid scenarios where a
        // minor GC marking barrier marks a table entry as alive but not the Code
        // object contained in it (because it's not a young-gen object).
        if MarkingBarrier::is_minor(marking_barrier) {
            return;
        }
        // Mark both the table entry and its content.
        let isolate = Isolate::Current();
        let jdt = Isolate::js_dispatch_table(isolate);
        JSDispatchTable::Mark(jdt, handle);
        MarkingBarrier::MarkValue(marking_barrier, host, JSDispatchTable::GetCode(jdt, handle).base);
        // We don't need to record a slot here because the entries in the
        // JSDispatchTable are not compacted and because the pointers stored in the
        // table entries are updated after compacting GC.
    }

    pub unsafe fn MarkingFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let value = slot.op_deref().base.ptr();
        Self::Marking_CompressedMaybeObjectSlot(host, slot, Tagged_MaybeObject::internal_new_usize_ac83d(value));
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn TrustedPointerMarkingFromCode(raw_host: usize, raw_slot: usize, raw_tag: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let tag = raw_tag as TrustedPointerTag;
        let slot = TrustedPointerSlot::new_usize(raw_slot, TagRange::new(tag));
        Self::Marking_TrustedPointerSlot(host, slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn SharedMarkingFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let raw_value = slot.op_deref().base.ptr();
        let value = Tagged_MaybeObject::internal_new_usize_ac83d(raw_value);
        Self::Marking_CompressedMaybeObjectSlot(host, slot, value);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn SharedFromCode(raw_host: usize, raw_slot: usize) -> i32 {
        let host = Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(raw_host), SourceLocation::CurrentIfDebug());
        Self::SharedHeapBarrierSlow(host, raw_slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn PageFlagsAreConsistent(object: Tagged_HeapObject) -> bool {
        let metadata = BasePage::FromHeapObject_Isolate_ptr(Isolate::Current(), object);
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        if !FlagValues::sticky_mark_bits.to_bool() {
            let identity = BaseSpace::identity(BasePage::owner(metadata));
            // Generation consistency.
            let _cmp =
                CmpEQImpl_bool_bool(identity == NEW_SPACE || identity == NEW_LO_SPACE, (*chunk).InYoungGeneration());
            rt::check!(
                _cmp,
                V8_Fatal,
                c"identity == NEW_SPACE || identity == NEW_LO_SPACE == chunk->InYoungGeneration()"
            );
        }
        // Marking consistency.
        if BasePage::IsWritable(metadata) {
            // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
            // find a heap. The exception is when the ReadOnlySpace is writeable, during
            // bootstrapping, so explicitly allow this case.
            let heap = Heap::FromWritableHeapObject(object);
            if MemoryChunk::InWritableSharedSpace(chunk) {
                // The marking bit is not set for chunks in shared spaces during MinorMS
                // concurrent marking.
                let _cmp = CmpEQImpl_bool_bool(
                    MemoryChunk::IsMarking(chunk),
                    IncrementalMarking::IsMajorMarking(Heap::incremental_marking(heap)),
                );
                rt::check!(_cmp, V8_Fatal, c"chunk->IsMarking() == heap->incremental_marking()->IsMajorMarking()");
            } else {
                let _cmp = CmpEQImpl_bool_bool(
                    MemoryChunk::IsMarking(chunk),
                    IncrementalMarking::IsMarking(Heap::incremental_marking(heap)),
                );
                rt::check!(_cmp, V8_Fatal, c"chunk->IsMarking() == heap->incremental_marking()->IsMarking()");
            }
        } else {
            // Non-writable RO_SPACE must never have marking flag set.
            rt::check!(!MemoryChunk::IsMarking(chunk), V8_Fatal, c"!chunk->IsMarking()");
        }
        true
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierForCodeSlow(
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        value: Tagged_HeapObject,
    ) {
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, value);
        let _write_scope = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(info.page_metadata)));
        RememberedSet::<0>::InsertTyped::<0>(info.page_metadata, info.slot_type, info.offset);
    }

    #[inline(never)]
    pub unsafe fn CombinedGenerationalAndSharedEphemeronBarrierSlow(
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        slot: usize,
        value: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
            let table_chunk = MutablePage::FromHeapObject(Isolate::Current(), table.base);
            EphemeronRememberedSet::RecordEphemeronKeyWrite(
                Heap::ephemeron_remembered_set(BasePage::heap(table_chunk as *const BasePage)),
                table,
                slot,
            );
        } else {
            Self::SharedHeapBarrierSlow(table.base, slot);
        }
    }

    #[inline(never)]
    pub unsafe fn CombinedGenerationalAndSharedBarrierSlow(
        object: Tagged_HeapObject,
        slot: usize,
        value: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(value) {
            Self::GenerationalBarrierSlow(object, slot, value);
        } else {
            Self::SharedHeapBarrierSlow(object, slot);
        }
    }

    /// Either marking is on, or we are dealing with an old (non-shared) to
    /// young/shared write.
    #[inline(never)]
    pub unsafe fn CombinedWriteBarrierInternalSlow(
        host: Tagged_HeapObject,
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: Tagged_HeapObject,
        value_chunk: *mut MemoryChunk,
    ) {
        // Generational or shared heap write barrier (old-to-new or
        // old-to-shared).
        let pointers_from_here_are_interesting = !(*host_chunk).IsYoungOrSharedChunk();
        if pointers_from_here_are_interesting && (*value_chunk).IsYoungOrSharedChunk() {
            Self::CombinedGenerationalAndSharedBarrierSlow(host, slot.base.address(), value);
        }
        // Marking barrier: mark value & record slots when marking is on.
        if MemoryChunk::IsMarking(host_chunk) {
            Self::MarkingSlow_0(host, slot, value);
        }
    }

    #[inline(never)]
    pub unsafe fn GenerationalBarrierSlow(host: Tagged_HeapObject, slot: usize, value: Tagged_HeapObject) {
        let local_heap = LocalHeap::Current() as *const LocalHeap;
        let host_chunk = MemoryChunk::FromHeapObject_HeapObject(host);
        let host_page = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(host_chunk, Heap::isolate(LocalHeap::heap(local_heap))),
            SourceLocation::CurrentIfDebug(),
        );
        if LocalHeap::is_main_thread(local_heap) {
            RememberedSet::<0>::internal_Insert_MutablePage_ptr_usize_95_beedb::<0>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot),
            );
        } else {
            RememberedSet::<1>::internal_Insert_MutablePage_ptr_usize_95_e484f::<1>(
                host_page,
                MemoryChunk::Offset(host_chunk, slot),
            );
        }
    }

    /// Trampolines for generated code. Have to take raw addresses.
    pub unsafe fn EphemeronKeyWriteBarrierFromCode(raw_object: usize, key_slot_address: usize, isolate: *mut Isolate) {
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
            Tagged_Object::new_usize(raw_object),
            SourceLocation::CurrentIfDebug(),
        );
        let key_slot = CompressedObjectSlot::new(key_slot_address);
        Self::ForEphemeronHashTable(table, key_slot, key_slot.op_deref(), UPDATE_WRITE_BARRIER);
    }
}

pub type RangeWriteBarrierMode = u32;
pub const kDoGenerationalOrShared: RangeWriteBarrierMode = 1 << 0;
pub const kDoMarking: RangeWriteBarrierMode = 1 << 1;
pub const kDoEvacuationSlotRecording: RangeWriteBarrierMode = 1 << 2;

pub unsafe fn ForRangeImpl_CompressedMaybeObjectSlot<const kModeMask: i32, const N: u32>(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page =
        ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32 & ForRangeImpl_kPageMask;
    if (kModeMask & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if N == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
                // Fall through to decompressing the pointer and fetching its actual
                // page header flags.
            }
            let value = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut value_heap_object,
                )
            {
                break 'next;
            }
            if (kModeMask & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet::<0>::internal_Insert_MutablePage_ptr_usize_95_beedb::<0>(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if N == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (kModeMask & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (kModeMask & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
        );
    }
}

pub unsafe fn ForRangeImpl<const kModeMask: i32, const N: u32>(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: Tagged_HeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // kDoEvacuationSlotRecording implies kDoMarking.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page =
        ReadOnlySpace::FirstPageAddress(Heap::read_only_space(heap)) as u32 & ForRangeImpl_kPageMask;
    if (kModeMask & kDoMarking as i32) != 0 {
        marking_barrier = WriteBarrier::CurrentMarkingBarrier(object);
    }
    let source_page_metadata =
        SbxCast_MutablePage_BasePage(MemoryChunk::Metadata(source_chunk), SourceLocation::CurrentIfDebug());
    let mut slot = start_slot;
    while slot.base.op_lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if N == kDoGenerationalOrShared {
                let tagged_value = *slot.base.location();
                if (tagged_value as isize & kSmiTagMask) == kSmiTag as isize {
                    break 'next;
                }
                compressed_page = tagged_value & ForRangeImpl_kPageMask;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
                // Fall through to decompressing the pointer and fetching its actual
                // page header flags.
            }
            let value = slot.op_deref();
            let mut value_heap_object = Tagged_HeapObject::new();
            if !value
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut value_heap_object,
                )
            {
                break 'next;
            }
            if (kModeMask & kDoGenerationalOrShared as i32) != 0 {
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(value_heap_object) {
                    RememberedSet::<0>::internal_Insert_MutablePage_ptr_usize_95_beedb::<0>(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if HeapLayout::InWritableSharedSpace(value_heap_object) {
                    RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                        source_page_metadata,
                        MemoryChunk::Offset(source_chunk, slot.base.address()),
                    );
                } else if N == kDoGenerationalOrShared {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (kModeMask & kDoMarking as i32) != 0 {
                MarkingBarrier::MarkValue(marking_barrier, object, value_heap_object);
                if (kModeMask & kDoEvacuationSlotRecording as i32) != 0 {
                    MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0(
                        source_chunk,
                        CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
            &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
        );
    }
}

pub const ForRangeImpl_kPageMask: u32 = !((NormalPage::kPageSize - 1) as u32);

impl WriteBarrier {
    /// Executes generational and/or marking write barrier for a [start, end) range
    /// of non-weak slots inside |object|.
    pub unsafe fn ForRange_CompressedMaybeObjectSlot(
        heap: *mut Heap,
        object: Tagged_HeapObject,
        start_slot: CompressedMaybeObjectSlot,
        end_slot: CompressedMaybeObjectSlot,
    ) {
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        let source_chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let mut mode = Flags::<u32, u32>::base_new_fa6b1();
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) && !MemoryChunk::InWritableSharedSpace(source_chunk)
        {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoGenerationalOrShared);
        }
        if MemoryChunk::IsMarking(source_chunk) {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoMarking);
            if !(*source_chunk).ShouldSkipEvacuationSlotRecording() {
                Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoEvacuationSlotRecording);
            }
        }
        match mode.to_u32() {
            // Nothing to be done.
            0 => {}
            // Generational only.
            kDoGenerationalOrShared => {
                ForRangeImpl_CompressedMaybeObjectSlot::<1, 1>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Marking, no evacuation slot recording.
            kDoMarking => {
                ForRangeImpl_CompressedMaybeObjectSlot::<2, 2>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Marking with evacuation slot recording.
            6 => {
                ForRangeImpl_CompressedMaybeObjectSlot::<6, 6>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking, no evacuation slot recording.
            3 => {
                ForRangeImpl_CompressedMaybeObjectSlot::<3, 3>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking with evacuation slot recording.
            7 => {
                ForRangeImpl_CompressedMaybeObjectSlot::<7, 7>(heap, source_chunk, object, start_slot, end_slot);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn ForRange_CompressedObjectSlot(
        heap: *mut Heap,
        object: Tagged_HeapObject,
        start_slot: CompressedObjectSlot,
        end_slot: CompressedObjectSlot,
    ) {
        if FlagValues::disable_write_barriers.to_bool() {
            return;
        }
        let source_chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let mut mode = Flags::<u32, u32>::base_new_fa6b1();
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) && !MemoryChunk::InWritableSharedSpace(source_chunk)
        {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoGenerationalOrShared);
        }
        if MemoryChunk::IsMarking(source_chunk) {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoMarking);
            if !(*source_chunk).ShouldSkipEvacuationSlotRecording() {
                Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut mode, kDoEvacuationSlotRecording);
            }
        }
        match mode.to_u32() {
            // Nothing to be done.
            0 => {}
            // Generational only.
            kDoGenerationalOrShared => {
                ForRangeImpl::<1, 1>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Marking, no evacuation slot recording.
            kDoMarking => {
                ForRangeImpl::<2, 2>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Marking with evacuation slot recording.
            6 => {
                ForRangeImpl::<6, 6>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking, no evacuation slot recording.
            3 => {
                ForRangeImpl::<3, 3>(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking with evacuation slot recording.
            7 => {
                ForRangeImpl::<7, 7>(heap, source_chunk, object, start_slot, end_slot);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl WriteBarrierModeScope {
    pub unsafe fn ctor(this: *mut Self, mode: WriteBarrierMode) {
        (*this).object_ = Tagged_HeapObject::new();
        (*this).mode_ = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(mode);
    }

    pub unsafe fn ctor_Tagged_HeapObject(this: *mut Self, object: Tagged_HeapObject, mode: WriteBarrierMode) {
        (*this).object_ = object;
        (*this).mode_ = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(mode);
    }

    pub unsafe fn dtor(this: *mut Self) {}
}

/// A scoped object that determines the write barrier mode for a given object.
/// The mode is only valid for the lifetime of this object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierModeScope {
    pub object_: Tagged_HeapObject,
    pub mode_: __Cr_optional_15d95<u32>,
}

impl rt::Destroy for WriteBarrierModeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteBarrierModeScope) { WriteBarrierModeScope::dtor(this) }
}

impl WriteBarrierModeScope {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> WriteBarrierMode {
        *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).mode_)
    }
}

/// Write barrier interface. It's preferred to use the macros defined in
/// `object-macros.h`.
///
/// Refer to the `ForFoo()` versions which will dispatch to all relevant barriers
/// instead of emiting marking, compaction, generational, and shared barriers
/// separately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrier {
    pub _empty: u8,
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn IsSkipWriteBarrierMode(mode: WriteBarrierMode) -> bool {
        mode as i32 <= UNSAFE_SKIP_WRITE_BARRIER as i32
    }
}
