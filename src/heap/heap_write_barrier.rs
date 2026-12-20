// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-write-barrier-inl.h, src/heap/heap-write-barrier.cc, src/heap/heap-write-barrier.h

use crate::include::cppgc::internal::write_barrier;
use crate::include::v8_internal::{TagRange, is_shared_external_pointer_type};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::optional::optional;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::logging::{check, check_eq_4, cmp_eq_impl_usize_2, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AccessMode, AllocationSpace, HeapObjectReferenceType, RecordYoungSlot, has_smi_tag};
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, BasicSlotSetAccessMode};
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
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, sbx_cast_ptr, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot,
};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBaseCompressedMaybeObjectSlot, SlotBaseCompressedObjectSlot,
    TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedCode, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmiUnionTrustedObjectTrustedObject,
    TaggedUnion, TaggedWasmTrustedInstanceData,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionCppHeapExternalObject, UnionTrustedObject};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer::{TrustedPointerMember, TrustedPointerMemberCode};
use crate::src::sandbox::trusted_pointer_tag::{BYTECODE_ARRAY_TRUSTED_POINTER_TAG, TrustedPointerTag};
use crate::src::wasm::wasm_objects::{WasmImportData, WasmTrustedInstanceData};

/// A scoped object that determines the write barrier mode for a given object.
/// The mode is only valid for the lifetime of this object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierModeScope {
    pub object: TaggedHeapObject,
    pub mode: optional<WriteBarrierMode>,
}

impl WriteBarrierModeScope {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> WriteBarrierMode {
        *optional::<WriteBarrierMode>::deref_mut(&raw mut (*this).mode)
    }
}

impl rt::Destroy for WriteBarrierModeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteBarrierModeScope) { WriteBarrierModeScope::destroy(this) }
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
    pub unsafe fn is_skip_write_barrier_mode(mode: WriteBarrierMode) -> bool {
        const {
            assert!(
                WriteBarrierMode::SKIP_WRITE_BARRIER as i32 == 0
                    && WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE as i32 == 1
                    && WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC as i32 == 2
                    && WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER as i32 == 3
            )
        };
        mode as i32 <= WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER as i32
    }

    #[inline]
    pub unsafe fn combined_write_barrier_internal(
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        // Fast path: Marking is off and the host objects is either in the young
        // generation or shared space, for which we don't require remembered sets.
        if !MemoryChunk::pointers_from_here_are_interesting(host_chunk) {
            return;
        }
        // Either marking is on, or the host objects is in the old (non-shared)
        // generation for which we record remembered sets.

        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        // Old to old writes can bail out when marking is off.
        if !MemoryChunk::pointers_to_here_are_interesting(value_chunk) {
            return;
        }
        Self::combined_write_barrier_internal_slow(host, host_chunk, slot, value, value_chunk);
    }

    #[inline]
    pub unsafe fn compute_write_barrier_mode_for_object(
        object: TaggedHeapObject,
        promise: PerThreadAssertScopeEmpty<false>,
    ) -> WriteBarrierMode {
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if MemoryChunk::is_marking(chunk) {
            return WriteBarrierMode::UPDATE_WRITE_BARRIER;
        }
        if HeapLayout::in_young_generation_memory_chunk(chunk, object) {
            return WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE;
        }
        WriteBarrierMode::UPDATE_WRITE_BARRIER
    }

    #[inline]
    pub unsafe fn get_write_barrier_mode_for_object(
        ret: *mut WriteBarrierModeScope,
        object: TaggedHeapObject,
        promise: PerThreadAssertScopeEmpty<false>,
    ) {
        let mode = Self::compute_write_barrier_mode_for_object(object, promise);
        WriteBarrierModeScope::construct_with_object(ret, object, mode);
    }

    #[inline]
    pub unsafe fn for_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        Self::generational_for_reloc_info(host, rinfo, value);
        Self::shared_for_reloc_info(host, rinfo, value);
        Self::marking_for_reloc_info(host, rinfo, value);
    }

    #[inline]
    pub unsafe fn for_value<T: Copy>(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union_2<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union_3<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_compressed_maybe_object_slot<T: Copy>(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_trusted_pointer_ptr<T: Copy, const N: u16>(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(slot as usize, TagRange { first: N, last: N }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_trusted_pointer_ptr_ptr<T: Copy, const N: u16, const M: u16>(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(slot as usize, TagRange { first: N, last: M }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(TaggedHeapObject::from_heap_object(host)),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_smi<T: Copy>(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<Union<Smi, T>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(TaggedHeapObject::from_heap_object(host)),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(value_object),
            mode,
        );
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_compressed_heap_object_slot<const N: bool, const RECORD_YOUNG: u8>(
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        let marking_barrier = Self::current_marking_barrier(host);
        MarkingBarrier::write_slot::<N, RECORD_YOUNG>(marking_barrier, host, slot, value);
    }

    /// Executes generational and/or marking write barrier for a [start, end) range
    /// of non-weak slots inside |object|.
    pub unsafe fn for_range<TSlot: Copy>(heap: *mut Heap, object: TaggedHeapObject, start_slot: TSlot, end_slot: TSlot)
    where
        *mut Heap: ForRangeImpl<TSlot, 1, 1>
            + ForRangeImpl<TSlot, 2, 2>
            + ForRangeImpl<TSlot, 6, 6>
            + ForRangeImpl<TSlot, 3, 3>
            + ForRangeImpl<TSlot, 7, 7>,
    {
        if FlagValues::DISABLE_WRITE_BARRIERS.to_bool() {
            return;
        }
        let source_chunk = MemoryChunk::from_heap_object_heap_object(object);
        let mut mode = FlagsFooEnum::new();
        if !HeapLayout::in_young_generation_heap_object(object) && !MemoryChunk::in_writable_shared_space(source_chunk)
        {
            FlagsFooEnum::bitor_assign(&raw mut mode, DO_GENERATIONAL_OR_SHARED);
        }
        if MemoryChunk::is_marking(source_chunk) {
            FlagsFooEnum::bitor_assign(&raw mut mode, DO_MARKING);
            if !(*source_chunk).should_skip_evacuation_slot_recording() {
                FlagsFooEnum::bitor_assign(&raw mut mode, DO_EVACUATION_SLOT_RECORDING);
            }
        }
        match mode.to_u32() {
            // Nothing to be done.
            0 => {}
            // Generational only.
            DO_GENERATIONAL_OR_SHARED => {
                <*mut Heap as ForRangeImpl<TSlot, 1, 1>>::for_range_impl(
                    heap,
                    source_chunk,
                    object,
                    start_slot,
                    end_slot,
                );
            }
            // Marking, no evacuation slot recording.
            DO_MARKING => {
                <*mut Heap as ForRangeImpl<TSlot, 2, 2>>::for_range_impl(
                    heap,
                    source_chunk,
                    object,
                    start_slot,
                    end_slot,
                );
            }
            // Marking with evacuation slot recording.
            6 => {
                <*mut Heap as ForRangeImpl<TSlot, 6, 6>>::for_range_impl(
                    heap,
                    source_chunk,
                    object,
                    start_slot,
                    end_slot,
                );
            }
            // Generational and marking, no evacuation slot recording.
            3 => {
                <*mut Heap as ForRangeImpl<TSlot, 3, 3>>::for_range_impl(
                    heap,
                    source_chunk,
                    object,
                    start_slot,
                    end_slot,
                );
            }
            // Generational and marking with evacuation slot recording.
            7 => {
                <*mut Heap as ForRangeImpl<TSlot, 7, 7>>::for_range_impl(
                    heap,
                    source_chunk,
                    object,
                    start_slot,
                    end_slot,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn for_value_heap_object(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_object(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_maybe_object(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedMaybeObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }
}

pub trait ForValue<T, T_2>: Sized {
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: T,
        mode: WriteBarrierMode,
    );
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_value_ptr_heap_object(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_object(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(
                CompressedObjectSlot::from_tagged_impl(slot).base,
            ),
            value_object,
            mode,
        );
    }
}

impl<T: Copy> ForValue<Tagged<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr::<T>(host, slot, value, mode)
    }
}

impl ForValue<TaggedHeapObject, HeapObject> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_heap_object(host, slot, value, mode)
    }
}

impl ForValue<TaggedObject, Object> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_object(host, slot, value, mode)
    }
}

impl<T: Copy> ForValue<TaggedUnion<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_union::<T>(host, slot, value, mode)
    }
}

impl<T: Copy> ForValue<TaggedUnion<T, TaggedObject>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_union_2::<T>(host, slot, value, mode)
    }
}

impl<T: Copy> ForValue<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, T>
    for WriteBarrier
{
    #[inline(always)]
    unsafe fn for_value(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_union_3::<T>(host, slot, value, mode)
    }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_value_ptr_compressed_maybe_object_slot_object(
        host: *mut HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_ephemeron_hash_table(
        host: Tagged<EphemeronHashTable>,
        slot: CompressedObjectSlot,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        if !value.base.is_heap_object() {
            return;
        }
        let host_chunk = MemoryChunk::from_heap_object::<EphemeronHashTable>(host);
        let heap_object_value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value);
        let value_chunk = MemoryChunk::from_heap_object_heap_object(heap_object_value);
        let pointers_from_here_are_interesting = !(*host_chunk).is_young_or_shared_chunk();
        let is_marking = MemoryChunk::is_marking(host_chunk);
        if is_marking {
            // Marking barrier: mark value & record slots when marking is on.
            Self::marking_slow_heap_object_compressed_heap_object_slot::<true, { RecordYoungSlot::Yes as u8 }>(
                host.base,
                CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base),
                heap_object_value,
            );
            // Only trigger the generation barrier while marking is off. That way we
            // keep the remembered set empty after incremental marking started.
        } else if pointers_from_here_are_interesting && (*value_chunk).is_young_or_shared_chunk() {
            Self::combined_generational_and_shared_ephemeron_barrier_slow(host, slot.base.address(), heap_object_value);
        }
    }

    #[inline]
    pub unsafe fn for_external_pointer(
        isolate: IsolateForSandbox,
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
        mode: WriteBarrierMode,
    ) {
        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        Self::marking_isolate_for_sandbox(isolate, host, slot, handle);
    }

    #[inline]
    pub unsafe fn for_trusted_pointer(
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        // Objects referenced via indirect pointers are currently never allocated in
        // the young generation.
        if !FlagValues::STICKY_MARK_BITS.to_bool() {}
        Self::marking(host, slot);
    }
}

pub trait ForTrustedPointer<T, U, const N: u16>: Sized {
    unsafe fn for_trusted_pointer(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: U,
        mode: WriteBarrierMode,
    );
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_trusted_pointer_ptr_code(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMemberCode,
        value: TaggedCode,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(
                slot as usize,
                TagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
            ),
            value.base,
            mode,
        );
    }
}

impl<T: Copy, const N: u16> ForTrustedPointer<T, Tagged<T>, N> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_trusted_pointer(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMember<T>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_trusted_pointer_ptr::<T, N>(host, slot, value, mode)
    }
}

impl ForTrustedPointer<Union<Code, BytecodeArray>, TaggedCode, 0> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_trusted_pointer(
        host: *mut HeapObject,
        slot: *mut TrustedPointerMemberCode,
        value: TaggedCode,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_trusted_pointer_ptr_code(host, slot, value, mode)
    }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_js_dispatch_handle(
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        Self::marking_js_dispatch_handle(host, handle);
    }

    #[inline]
    pub unsafe fn for_js_dispatch_handle_ptr(
        host: *mut HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        Self::for_js_dispatch_handle(TaggedHeapObject::from_heap_object(host), handle, mode);
    }

    #[inline]
    pub unsafe fn for_protected_pointer(
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: Tagged<TrustedObject>,
        mode: WriteBarrierMode,
    ) {
        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        // Protected pointers are only used within trusted and shared trusted space.
        if MemoryChunk::in_writable_shared_space(MemoryChunk::from_heap_object::<TrustedObject>(value)) {
            Self::shared_slow_trusted_object(host, slot, value);
        }
        Self::marking_trusted_object(host, slot, value);
    }
}

pub trait ForProtectedPointer<T, T_2>: Sized {
    unsafe fn for_protected_pointer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: T,
        mode: WriteBarrierMode,
    );
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_smi_2(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedSmiUnionTrustedObjectTrustedObject,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(TaggedHeapObject::from_heap_object(host)),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_wasm_trusted_instance_data(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedWasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result(&raw mut value_object) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(TaggedHeapObject::from_heap_object(host)),
            OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<TrustedCage>>::new(slot as usize),
            unchecked_cast_heap_object::<Tagged<TrustedObject>>(value_object),
            mode,
        );
    }
}

impl<T: Copy> ForProtectedPointer<Tagged<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object::<T>(host, slot, value, mode)
    }
}

impl<T: Copy> ForProtectedPointer<TaggedUnion<Union<Smi, T>, TaggedObject>, Union<Smi, T>> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedUnion<Union<Smi, T>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object_smi::<T>(host, slot, value, mode)
    }
}

impl ForProtectedPointer<TaggedSmiUnionTrustedObjectTrustedObject, UnionTrustedObject> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedSmiUnionTrustedObjectTrustedObject,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object_smi_2(host, slot, value, mode)
    }
}

impl ForProtectedPointer<TaggedWasmTrustedInstanceData, Union<WasmTrustedInstanceData, WasmImportData>>
    for WriteBarrier
{
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: *mut HeapObject,
        slot: *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        value: TaggedWasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object_wasm_trusted_instance_data(host, slot, value, mode)
    }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn generational_for_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        object: TaggedHeapObject,
    ) {
        if !HeapLayout::in_young_generation_heap_object(object) {
            return;
        }
        Self::generational_barrier_for_code_slow(host, rinfo, object);
    }

    #[inline]
    pub unsafe fn is_local_marking(isolate: *mut Isolate) -> bool {
        IsolateData::is_local_marking(Isolate::isolate_data_mut(isolate))
    }

    #[inline]
    pub unsafe fn is_any_marking(isolate: *mut Isolate) -> bool {
        IsolateData::is_any_marking_active(Isolate::isolate_data_mut(isolate))
    }

    #[inline]
    pub unsafe fn is_marking_untrusted(object: TaggedHeapObject) -> bool {
        MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(object))
    }

    #[inline]
    pub unsafe fn marking_for_testing(host: TaggedHeapObject, slot: CompressedObjectSlot, value: TaggedObject) {
        if !value.base.is_heap_object() {
            return;
        }
        let value_heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value);
        Self::marking_compressed_heap_object_slot(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn marking_compressed_maybe_object_slot(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedMaybeObject,
    ) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result(&raw mut value_heap_object) {
            return;
        }
        // This barrier is called from generated code and from C++ code.
        // There must be no stores of InstructionStream values from generated code and
        // all stores of InstructionStream values in C++ must be handled by
        // combined_write_barrier_internal().
        Self::marking_compressed_heap_object_slot(
            host,
            CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn marking_compressed_heap_object_slot(
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        if !Self::is_marking_untrusted(host) {
            return;
        }
        Self::marking_slow_heap_object_compressed_heap_object_slot::<false, { RecordYoungSlot::No as u8 }>(
            host, slot, value,
        );
    }

    #[inline]
    pub unsafe fn marking_for_reloc_info(
        host: Tagged<InstructionStream>,
        reloc_info: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        if !Self::is_marking_untrusted(host.base) {
            return;
        }
        Self::marking_slow_instruction_stream(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn shared_for_reloc_info(
        host: Tagged<InstructionStream>,
        reloc_info: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !MemoryChunk::in_writable_shared_space(value_chunk) {
            return;
        }
        Self::shared_slow(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn for_array_buffer_extension(
        isolate: *mut Isolate,
        host: Tagged<JSArrayBuffer>,
        extension: *mut ArrayBufferExtension,
    ) {
        if extension.is_null() {
            return;
        }
        if !Self::is_local_marking(isolate) {
            return;
        }
        Self::marking_slow(host, extension);
    }

    #[inline]
    pub unsafe fn marking_isolate_for_sandbox(
        isolate: IsolateForSandbox,
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
    ) {
        if !Self::is_any_marking(isolate.get_isolate()) {
            return;
        }
        Self::marking_slow_heap_object_external_pointer_slot(host, slot, handle);
    }

    #[inline]
    pub unsafe fn marking(host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::current_marking_barrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::marking_slow_heap_object(host, slot);
    }

    #[inline]
    pub unsafe fn marking_trusted_object(
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: Tagged<TrustedObject>,
    ) {
        if !Self::is_marking_untrusted(host.base) {
            return;
        }
        Self::marking_slow_trusted_object(host, slot, value);
    }

    #[inline]
    pub unsafe fn marking_js_dispatch_handle(
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let marking_barrier = Self::current_marking_barrier(host);
        if marking_barrier.is_null() || MarkingBarrier::is_not_major(marking_barrier) {
            return;
        }
        Self::marking_slow_heap_object_js_dispatch_handle(host, handle);
    }

    /// Invoked from traced handles where no host object is available.
    #[inline]
    pub unsafe fn marking_from_traced_handle(value: TaggedObject) {
        if !value.base.is_heap_object() {
            return;
        }
        Self::marking_slow_from_traced_handle(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value));
    }

    #[inline]
    pub unsafe fn for_cpp_heap_pointer(
        host: TaggedUnion<UnionCppHeapExternalObject>,
        slot: CppHeapPointerSlot,
        value: *mut rt::c_void,
    ) {
        // This is currently a combined barrier for marking both CppHeapPointerTable
        // entry and the `value` object.

        // The global write barrier guard is always armed when the young generation is
        // enabled for CppHeap. We must base these checks on trusted data to avoid
        // desync between table entry and value object.
        if !write_barrier::WriteBarrier::is_enabled() {
            return;
        }
        let marking_barrier = Self::current_marking_barrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        // The global check is probabilistic and we need an exact check here.
        if MarkingBarrier::is_not_major(marking_barrier) {
            // There is no young-gen CppHeapPointerTable space so we should not mark
            // the table entry in this case.
            Self::generational_barrier_for_cpp_heap_pointer(MarkingBarrier::heap(marking_barrier), host, value);
            return;
        }
        // Marking for a full GC is enabled.
        Self::marking_slow_from_cpp_heap_wrappable(MarkingBarrier::heap(marking_barrier), host, slot, value);
    }

    #[inline]
    pub unsafe fn generational_barrier_for_cpp_heap_pointer(
        heap: *mut Heap,
        host: TaggedUnion<UnionCppHeapExternalObject>,
        value: *mut rt::c_void,
    ) {
        if value.is_null() {
            return;
        }
        let page = BasePage::from_heap_object(host.base);
        let space_id = BasePage::owner_identity(page);
        if matches!(space_id, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
            return;
        }
        Self::generational_barrier_for_cpp_heap_pointer_slow(heap, host, value);
    }
}

rt::thread_local! { pub static CURRENT_MARKING_BARRIER: *mut MarkingBarrier; }

impl WriteBarrier {
    pub unsafe fn current_marking_barrier(verification_candidate: TaggedHeapObject) -> *mut MarkingBarrier {
        let marking_barrier = *CURRENT_MARKING_BARRIER.p();
        marking_barrier
    }

    pub unsafe fn set_for_thread(marking_barrier: *mut MarkingBarrier) -> *mut MarkingBarrier {
        let existing = *CURRENT_MARKING_BARRIER.p();
        *CURRENT_MARKING_BARRIER.p() = marking_barrier;
        existing
    }

    #[inline(never)]
    pub unsafe fn marking_slow_from_traced_handle(value: TaggedHeapObject) {
        let marking_barrier = Self::current_marking_barrier(value);
        MarkingBarrier::write_without_host(marking_barrier, value);
    }

    /// This is currently a combined barrier for marking both the CppHeapPointerTable
    /// entry and the referenced object (if any).
    ///
    /// static
    #[inline(never)]
    pub unsafe fn marking_slow_from_cpp_heap_wrappable(
        heap: *mut Heap,
        host: TaggedUnion<UnionCppHeapExternalObject>,
        slot: CppHeapPointerSlot,
        object: *mut rt::c_void,
    ) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        let mut isolate = IsolateForPointerCompression::new(Heap::isolate(MarkingBarrier::heap(marking_barrier)));
        let table = IsolateForPointerCompression::get_cpp_heap_pointer_table(&raw mut isolate);
        let space = IsolateForPointerCompression::get_cpp_heap_pointer_table_space(&raw mut isolate);
        let handle = slot.relaxed_load_handle();
        CppHeapPointerTable::mark(table, space, handle, slot.base.address());
        // The check here ensures that a handle (slot) and its object marking state
        // stay in sync to avoid a marked handle pointing to an unmarked object.
        let _cmp = cmp_eq_impl_usize_2(CppHeapPointerTable::get(table, handle, ANY_CPP_HEAP_POINTER), object as usize);
        rt::check!(_cmp, v8_fatal, c"table.Get(handle, kAnyCppHeapPointer) == reinterpret_cast<Address>(object)");
        if !object.is_null() {
            CppHeap::write_barrier(CppHeap::from(Heap::cpp_heap(heap)), object);
        }
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_cpp_heap_pointer_slow(
        heap: *mut Heap,
        host: TaggedUnion<UnionCppHeapExternalObject>,
        value: *mut rt::c_void,
    ) {
        let cpp_heap = Heap::cpp_heap(heap);
        CppHeap::remember_cross_heap_reference_if_needed(CppHeap::from(cpp_heap), host, value);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_instruction_stream(
        host: Tagged<InstructionStream>,
        reloc_info: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        MarkingBarrier::write_instruction_stream(marking_barrier, host, reloc_info, value);
    }

    #[inline(never)]
    pub unsafe fn shared_slow(host: Tagged<InstructionStream>, reloc_info: *mut RelocInfo, value: TaggedHeapObject) {
        let info = MarkCompactCollector::process_reloc_info(host, reloc_info, value);
        let _write_scope = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(info.page_metadata)));
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed::<3>(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }

    #[inline(never)]
    pub unsafe fn shared_heap_barrier_slow(object: TaggedHeapObject, slot: usize) {
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
            { AccessMode::ATOMIC as i32 },
            3,
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(
            sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata(chunk)),
            MemoryChunk::offset(chunk, slot),
        );
    }

    #[inline(never)]
    pub unsafe fn shared_slow_trusted_object(
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: Tagged<TrustedObject>,
    ) {
        if !MemoryChunk::in_writable_shared_space(MemoryChunk::from_heap_object::<TrustedObject>(host)) {
            let host_chunk_metadata = MutablePage::from_heap_object(Isolate::Current(), host.base);
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                6,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(
                host_chunk_metadata, BasePage::offset(host_chunk_metadata as *const BasePage, slot.base.base.address())
            );
        }
    }

    #[inline(never)]
    pub unsafe fn marking_slow(host: Tagged<JSArrayBuffer>, extension: *mut ArrayBufferExtension) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        MarkingBarrier::write_js_array_buffer(marking_barrier, host, extension);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_external_pointer_slot(
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
    ) {
        let marking_barrier = Self::current_marking_barrier(host);
        if marking_barrier.is_null() {
            return;
        }
        let isolate = Heap::isolate(MarkingBarrier::heap(marking_barrier));
        if is_shared_external_pointer_type(slot.tag_range()) {
            if MarkingBarrier::is_not_major(marking_barrier)
                && !IsolateData::is_shared_marking(Isolate::isolate_data_mut(isolate))
            {
                return;
            }
        } else if !MarkingBarrier::is_activated(marking_barrier) {
            return;
        }
        let mut isolate_for_compression = IsolateForPointerCompression::new(isolate);
        let table = IsolateForPointerCompression::get_external_pointer_table_for(
            &raw mut isolate_for_compression,
            slot.tag_range(),
        );
        let space = IsolateForPointerCompression::get_external_pointer_table_space_for(
            &raw mut isolate_for_compression,
            slot.tag_range(),
            host.address(),
        );
        ExternalPointerTable::mark(table, space, handle, slot.base.address(), slot.tag_range());
        if MarkingBarrier::is_minor(marking_barrier) && HeapLayout::in_young_generation_heap_object(host) {
            let host_page = MutablePage::from_heap_object(isolate, host);
            RememberedSet::<{ RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                7,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, BasePage::offset(host_page as *const BasePage, slot.base.address()));
        }
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object(host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::current_marking_barrier(host);
        MarkingBarrier::write(marking_barrier, host, slot);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_trusted_object(
        host: Tagged<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
        value: Tagged<TrustedObject>,
    ) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        MarkingBarrier::write_slot_protected_pointer_slot(marking_barrier, host.base, slot, value.base);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_js_dispatch_handle(
        host: TaggedHeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let marking_barrier = Self::current_marking_barrier(host);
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
        JSDispatchTable::mark(jdt, handle);
        MarkingBarrier::mark_value(marking_barrier, host, JSDispatchTable::get_code(jdt, handle).base);
        // We don't need to record a slot here because the entries in the
        // JSDispatchTable are not compacted and because the pointers stored in the
        // table entries are updated after compacting GC.
    }

    pub unsafe fn marking_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(raw_host));
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let value = slot.deref().base.ptr();
        Self::marking_compressed_maybe_object_slot(host, slot, TaggedMaybeObject::with_ptr(value));
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn trusted_pointer_marking_from_code(raw_host: usize, raw_slot: usize, raw_tag: usize) -> i32 {
        let host = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(raw_host));
        let tag = raw_tag as TrustedPointerTag;
        let slot = TrustedPointerSlot::with_ptr(raw_slot, TagRange::new(tag));
        Self::marking(host, slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn shared_marking_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(raw_host));
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let raw_value = slot.deref().base.ptr();
        let value = TaggedMaybeObject::with_ptr(raw_value);
        Self::marking_compressed_maybe_object_slot(host, slot, value);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn shared_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(raw_host));
        Self::shared_heap_barrier_slow(host, raw_slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn page_flags_are_consistent(object: TaggedHeapObject) -> bool {
        let metadata = BasePage::from_heap_object_isolate(Isolate::Current(), object);
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            let identity = BaseSpace::identity(BasePage::owner(metadata));
            // Generation consistency.
            check_eq_4!(
                matches!(identity, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE),
                (*chunk).in_young_generation(),
                c"identity == NEW_SPACE || identity == NEW_LO_SPACE == chunk->InYoungGeneration()"
            );
        }
        // Marking consistency.
        if BasePage::is_writable(metadata) {
            // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
            // find a heap. The exception is when the ReadOnlySpace is writeable, during
            // bootstrapping, so explicitly allow this case.
            let heap = Heap::from_writable_heap_object(object);
            if MemoryChunk::in_writable_shared_space(chunk) {
                // The marking bit is not set for chunks in shared spaces during MinorMS
                // concurrent marking.
                check_eq_4!(
                    MemoryChunk::is_marking(chunk),
                    IncrementalMarking::is_major_marking(Heap::incremental_marking(heap)),
                    c"chunk->IsMarking() == heap->incremental_marking()->IsMajorMarking()"
                );
            } else {
                check_eq_4!(
                    MemoryChunk::is_marking(chunk),
                    IncrementalMarking::is_marking(Heap::incremental_marking(heap)),
                    c"chunk->IsMarking() == heap->incremental_marking()->IsMarking()"
                );
            }
        } else {
            // Non-writable RO_SPACE must never have marking flag set.
            check!(!MemoryChunk::is_marking(chunk), c"!chunk->IsMarking()");
        }
        true
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_code_slow(
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        value: TaggedHeapObject,
    ) {
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, value);
        let _write_scope = rt::scoped(LockGuard::<Mutex>::from_mutex(MutablePage::mutex(info.page_metadata)));
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert_typed::<0>(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }

    #[inline(never)]
    pub unsafe fn combined_generational_and_shared_ephemeron_barrier_slow(
        table: Tagged<EphemeronHashTable>,
        slot: usize,
        value: TaggedHeapObject,
    ) {
        if HeapLayout::in_young_generation_heap_object(value) {
            let table_chunk = MutablePage::from_heap_object(Isolate::Current(), table.base);
            EphemeronRememberedSet::record_ephemeron_key_write(
                Heap::ephemeron_remembered_set(BasePage::heap(table_chunk as *const BasePage)),
                table,
                slot,
            );
        } else {
            Self::shared_heap_barrier_slow(table.base, slot);
        }
    }

    #[inline(never)]
    pub unsafe fn combined_generational_and_shared_barrier_slow(
        object: TaggedHeapObject,
        slot: usize,
        value: TaggedHeapObject,
    ) {
        if HeapLayout::in_young_generation_heap_object(value) {
            Self::generational_barrier_slow(object, slot, value);
        } else {
            Self::shared_heap_barrier_slow(object, slot);
        }
    }

    /// Either marking is on, or we are dealing with an old (non-shared) to
    /// young/shared write.
    #[inline(never)]
    pub unsafe fn combined_write_barrier_internal_slow(
        host: TaggedHeapObject,
        host_chunk: *mut MemoryChunk,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
        value_chunk: *mut MemoryChunk,
    ) {
        // Generational or shared heap write barrier (old-to-new or
        // old-to-shared).
        let pointers_from_here_are_interesting = !(*host_chunk).is_young_or_shared_chunk();
        if pointers_from_here_are_interesting && (*value_chunk).is_young_or_shared_chunk() {
            Self::combined_generational_and_shared_barrier_slow(host, slot.base.address(), value);
        }
        // Marking barrier: mark value & record slots when marking is on.
        if MemoryChunk::is_marking(host_chunk) {
            Self::marking_slow_heap_object_compressed_heap_object_slot::<false, { RecordYoungSlot::No as u8 }>(
                host, slot, value,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_slow(host: TaggedHeapObject, slot: usize, value: TaggedHeapObject) {
        let local_heap = LocalHeap::current() as *const LocalHeap;
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let host_page = sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(
            MemoryChunk::metadata_with_isolate(host_chunk, Heap::isolate(LocalHeap::heap(local_heap))),
        );
        if LocalHeap::is_main_thread(local_heap) {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                0,
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(host_page, MemoryChunk::offset(host_chunk, slot));
        } else {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                1,
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, MemoryChunk::offset(host_chunk, slot));
        }
    }

    /// Trampolines for generated code. Have to take raw addresses.
    pub unsafe fn ephemeron_key_write_barrier_from_code(
        raw_object: usize,
        key_slot_address: usize,
        isolate: *mut Isolate,
    ) {
        let table = cast::<TaggedObject, Tagged<EphemeronHashTable>, EphemeronHashTable, Object>(TaggedObject::with_o(
            raw_object,
        ));
        let key_slot = CompressedObjectSlot::new(key_slot_address);
        Self::for_ephemeron_hash_table(table, key_slot, key_slot.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

pub type RangeWriteBarrierMode = u32;
pub const DO_GENERATIONAL_OR_SHARED: RangeWriteBarrierMode = 1 << 0;
pub const DO_MARKING: RangeWriteBarrierMode = 1 << 1;
pub const DO_EVACUATION_SLOT_RECORDING: RangeWriteBarrierMode = 1 << 2;

pub unsafe fn for_range_impl<const MODE_MASK: i32, const N: u32>(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: TaggedHeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // DO_EVACUATION_SLOT_RECORDING implies DO_MARKING.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page =
        ReadOnlySpace::first_page_address(Heap::read_only_space(heap)) as u32 & PAGE_MASK;
    if (MODE_MASK & DO_MARKING as i32) != 0 {
        marking_barrier = WriteBarrier::current_marking_barrier(object);
    }
    let source_page_metadata =
        sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata(source_chunk));
    let mut slot = start_slot;
    while slot.base.lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if N == DO_GENERATIONAL_OR_SHARED {
                let tagged_value = *slot.base.location();
                if has_smi_tag!(tagged_value) {
                    break 'next;
                }
                compressed_page = tagged_value & PAGE_MASK;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
                // Fall through to decompressing the pointer and fetching its actual
                // page header flags.
            }
            let value = slot.deref();
            let mut value_heap_object = TaggedHeapObject::new();
            if !value.base.get_heap_object_with_result(&raw mut value_heap_object) {
                break 'next;
            }
            if (MODE_MASK & DO_GENERATIONAL_OR_SHARED as i32) != 0 {
                if HeapLayout::in_young_generation_heap_object(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        0,
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(source_page_metadata, MemoryChunk::offset(source_chunk, slot.base.address()));
                } else if HeapLayout::in_writable_shared_space(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        3,
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(source_page_metadata, MemoryChunk::offset(source_chunk, slot.base.address()));
                } else if N == DO_GENERATIONAL_OR_SHARED {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (MODE_MASK & DO_MARKING as i32) != 0 {
                MarkingBarrier::mark_value(marking_barrier, object, value_heap_object);
                if (MODE_MASK & DO_EVACUATION_SLOT_RECORDING as i32) != 0 {
                    MarkCompactCollector::record_slot_memory_chunk::<false>(
                        source_chunk,
                        CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBaseCompressedMaybeObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedMaybeObjectSlot);
    }
}

pub trait ForRangeImpl<TSlot, const MODE_MASK: i32, const N: u32>: Sized {
    unsafe fn for_range_impl(
        heap: *mut Heap,
        source_chunk: *mut MemoryChunk,
        object: TaggedHeapObject,
        start_slot: TSlot,
        end_slot: TSlot,
    );
}

pub unsafe fn for_range_impl_compressed_object_slot<const MODE_MASK: i32, const N: u32>(
    heap: *mut Heap,
    source_chunk: *mut MemoryChunk,
    object: TaggedHeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // At least one of generational or marking write barrier should be requested.
    // DO_EVACUATION_SLOT_RECORDING implies DO_MARKING.
    let mut marking_barrier: *mut MarkingBarrier = std::ptr::null_mut::<MarkingBarrier>();
    let mut cached_uninteresting_page =
        ReadOnlySpace::first_page_address(Heap::read_only_space(heap)) as u32 & PAGE_MASK;
    if (MODE_MASK & DO_MARKING as i32) != 0 {
        marking_barrier = WriteBarrier::current_marking_barrier(object);
    }
    let source_page_metadata =
        sbx_cast_ptr::<BasePage, MutablePage, CastTraitsMutablePage>(MemoryChunk::metadata(source_chunk));
    let mut slot = start_slot;
    while slot.base.lt(end_slot.base) {
        'next: {
            // If we *only* need the generational or shared WB, we can skip objects
            // residing on uninteresting pages.
            let mut compressed_page: u32 = 0;
            if N == DO_GENERATIONAL_OR_SHARED {
                let tagged_value = *slot.base.location();
                if has_smi_tag!(tagged_value) {
                    break 'next;
                }
                compressed_page = tagged_value & PAGE_MASK;
                if compressed_page == cached_uninteresting_page {
                    break 'next;
                }
                // Fall through to decompressing the pointer and fetching its actual
                // page header flags.
            }
            let value = slot.deref();
            let mut value_heap_object = TaggedHeapObject::new();
            if !value.base.get_heap_object_with_result(&raw mut value_heap_object) {
                break 'next;
            }
            if (MODE_MASK & DO_GENERATIONAL_OR_SHARED as i32) != 0 {
                if HeapLayout::in_young_generation_heap_object(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        0,
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(source_page_metadata, MemoryChunk::offset(source_chunk, slot.base.address()));
                } else if HeapLayout::in_writable_shared_space(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        3,
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(source_page_metadata, MemoryChunk::offset(source_chunk, slot.base.address()));
                } else if N == DO_GENERATIONAL_OR_SHARED {
                    cached_uninteresting_page = compressed_page;
                }
            }
            if (MODE_MASK & DO_MARKING as i32) != 0 {
                MarkingBarrier::mark_value(marking_barrier, object, value_heap_object);
                if (MODE_MASK & DO_EVACUATION_SLOT_RECORDING as i32) != 0 {
                    MarkCompactCollector::record_slot_memory_chunk::<false>(
                        source_chunk,
                        CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base),
                        value_heap_object,
                    );
                }
            }
        }
        SlotBaseCompressedObjectSlot::inc(&raw mut slot as *mut SlotBaseCompressedObjectSlot);
    }
}

impl<const MODE_MASK: i32, const N: u32> ForRangeImpl<CompressedMaybeObjectSlot, MODE_MASK, N> for *mut Heap {
    #[inline(always)]
    unsafe fn for_range_impl(
        heap: Self,
        source_chunk: *mut MemoryChunk,
        object: TaggedHeapObject,
        start_slot: CompressedMaybeObjectSlot,
        end_slot: CompressedMaybeObjectSlot,
    ) {
        for_range_impl::<MODE_MASK, N>(heap, source_chunk, object, start_slot, end_slot)
    }
}

impl<const MODE_MASK: i32, const N: u32> ForRangeImpl<CompressedObjectSlot, MODE_MASK, N> for *mut Heap {
    #[inline(always)]
    unsafe fn for_range_impl(
        heap: Self,
        source_chunk: *mut MemoryChunk,
        object: TaggedHeapObject,
        start_slot: CompressedObjectSlot,
        end_slot: CompressedObjectSlot,
    ) {
        for_range_impl_compressed_object_slot::<MODE_MASK, N>(heap, source_chunk, object, start_slot, end_slot)
    }
}

pub const PAGE_MASK: u32 = !((NormalPage::PAGE_SIZE - 1) as u32);

impl WriteBarrierModeScope {
    pub unsafe fn construct(this: *mut Self, mode: WriteBarrierMode) {
        (*this).object = TaggedHeapObject::new();
        (*this).mode = optional::<WriteBarrierMode>::from_v_ref(mode);
    }

    pub unsafe fn construct_with_object(this: *mut Self, object: TaggedHeapObject, mode: WriteBarrierMode) {
        (*this).object = object;
        (*this).mode = optional::<WriteBarrierMode>::from_v_ref(mode);
    }

    pub unsafe fn destroy(this: *mut Self) {}
}
