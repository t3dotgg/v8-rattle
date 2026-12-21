// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-write-barrier-inl.h, src/heap/heap-write-barrier.cc, src/heap/heap-write-barrier.h

use crate::include::cppgc::internal::write_barrier;
use crate::include::v8_internal::{CppHeapPointerTagRange, HEAP_OBJECT_TAG, SMI_TAG_MASK, is_shared_external_pointer_type};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::optional::optional_2;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AccessMode, AllocationSpace, HeapObjectReferenceType, RecordYoungSlot, TAGGED_SIZE, has_smi_tag,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::basic_slot_set::{BITS_PER_CELL, BasicSlotSet, BasicSlotSetAccessMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage, RememberedSetType};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, sbx_cast_ptr, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionTrustedObject, Weak};
use crate::src::objects::tagged_field::{ForProtectedPointer, ForValue};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union, Union3, UnionCppGCManagedBase};
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::trusted_pointer::{ForTrustedPointer, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::{BYTECODE_ARRAY_TRUSTED_POINTER_TAG, TrustedPointerTag};
use crate::src::wasm::wasm_objects::{WasmImportData, WasmTrustedInstanceData};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap_layout::TrustedHeapLayout, src::sandbox::trusted_pointer_tag::is_valid_trusted_pointer_tag};

/// A scoped object that determines the write barrier mode for a given object.
/// The mode is only valid for the lifetime of this object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierModeScope {
    pub object: TaggedHeapObject,
    pub mode: optional_2<WriteBarrierMode>,
}

impl WriteBarrierModeScope {
    #[inline]
    pub unsafe fn deref(&self) -> WriteBarrierMode { *self.mode.deref_mut() }
}

impl rt::Destroy for WriteBarrierModeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteBarrierModeScope) { WriteBarrierModeScope::destroy(&*this) }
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
    pub unsafe fn ephemeron_key_write_barrier_from_code_plain(p0: usize, p1: usize, p2: *mut Isolate) {
        Self::ephemeron_key_write_barrier_from_code(p0, p1, Ptr::new(p2))
    }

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
        rt::dcheck!(matches!(mode, WriteBarrierMode::UPDATE_WRITE_BARRIER));
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        // Fast path: Marking is off and the host objects is either in the young
        // generation or shared space, for which we don't require remembered sets.
        if !host_chunk.pointers_from_here_are_interesting() {
            return;
        }
        // Either marking is on, or the host objects is in the old (non-shared)
        // generation for which we record remembered sets.

        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        // Old to old writes can bail out when marking is off.
        if !value_chunk.pointers_to_here_are_interesting() {
            return;
        }
        Self::combined_write_barrier_internal_slow(host, host_chunk, slot, value, value_chunk);
    }

    #[inline]
    pub unsafe fn compute_write_barrier_mode_for_object(
        object: TaggedHeapObject,
        promise: DisallowGarbageCollection,
    ) -> WriteBarrierMode {
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return WriteBarrierMode::SKIP_WRITE_BARRIER;
        }
        rt::dcheck!(Self::page_flags_are_consistent(object));
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if chunk.is_marking() {
            return WriteBarrierMode::UPDATE_WRITE_BARRIER;
        }
        if HeapLayout::in_young_generation_memory_chunk(chunk, object) {
            return WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE;
        }
        WriteBarrierMode::UPDATE_WRITE_BARRIER
    }

    #[inline]
    pub unsafe fn get_write_barrier_mode_for_object(
        ret: Ptr<WriteBarrierModeScope>,
        object: TaggedHeapObject,
        promise: DisallowGarbageCollection,
    ) {
        let mode = Self::compute_write_barrier_mode_for_object(object, promise);
        ret.construct_with_object(object, mode);
    }

    #[inline]
    pub unsafe fn for_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        rt::dcheck!(matches!(mode, WriteBarrierMode::UPDATE_WRITE_BARRIER));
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
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(host, CompressedHeapObjectSlot::with_slot(slot.base), value_object, mode);
    }

    #[inline]
    pub unsafe fn for_value_ptr<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union_2<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_union_3<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_weak(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_compressed_maybe_object_slot<T: Copy>(
        host: Ptr<HeapObject>,
        slot: CompressedMaybeObjectSlot,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(slot.base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_trusted_pointer_ptr<T: Copy, const N: u16>(
        host: Ptr<HeapObject>,
        slot: Ptr<TrustedPointerMember<T>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(slot.raw() as usize, CppHeapPointerTagRange { first: N, last: N }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_trusted_pointer_ptr_ptr<T: Copy, const N: u16, const M: u16>(
        host: Ptr<HeapObject>,
        slot: Ptr<TrustedPointerMember<T>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(slot.raw() as usize, CppHeapPointerTagRange { first: N, last: M }),
            value.base,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        // DCHECK(TrustedHeapLayout::in_trusted_space(Tagged(host)));
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object(TaggedHeapObject::from_heap_object(host)),
            ProtectedPointerSlot::new(slot.raw() as usize),
            unchecked_cast_heap_object(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_smi<T: Copy>(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<Union<Smi, T>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        // DCHECK(TrustedHeapLayout::in_trusted_space(Tagged(host)));
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object(TaggedHeapObject::from_heap_object(host)),
            ProtectedPointerSlot::new(slot.raw() as usize),
            unchecked_cast_heap_object(value_object),
            mode,
        );
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_compressed_heap_object_slot<const RECORD_YOUNG: u8, const N: bool>(
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
    ) {
        let marking_barrier = Self::current_marking_barrier(host);
        marking_barrier.write_slot::<RECORD_YOUNG, N>(host, slot, value);
    }

    /// Executes generational and/or marking write barrier for a [start, end) range
    /// of non-weak slots inside |object|.
    pub unsafe fn for_range<TSlot: Copy>(heap: Ptr<Heap>, object: TaggedHeapObject, start_slot: TSlot, end_slot: TSlot)
    where
        Ptr<Heap>: GenerationalForRange<TSlot>
            + ForRangeImpl<TSlot, 2>
            + ForRangeImpl<TSlot, 6>
            + ForRangeImpl<TSlot, 3>
            + ForRangeImpl<TSlot, 7>,
    {
        if FlagValues::DISABLE_WRITE_BARRIERS.to_value() {
            return;
        }
        let source_chunk = MemoryChunk::from_heap_object_heap_object(object);
        let mode = Flags::<u32, u32, u32>::new();
        if !HeapLayout::in_young_generation_heap_object(object) && !source_chunk.in_writable_shared_space() {
            mode.bitor_assign(DO_GENERATIONAL_OR_SHARED);
        }
        if source_chunk.is_marking() {
            mode.bitor_assign(DO_MARKING);
            if !source_chunk.should_skip_evacuation_slot_recording() {
                mode.bitor_assign(DO_EVACUATION_SLOT_RECORDING);
            }
        }
        match mode.to_mask_type() {
            // Nothing to be done.
            0 => {}
            // Generational only.
            DO_GENERATIONAL_OR_SHARED => {
                <Ptr<Heap> as GenerationalForRange<TSlot>>::generational_for_range(
                    heap,
                    source_chunk,
                    start_slot,
                    end_slot,
                );
            }
            // Marking, no evacuation slot recording.
            DO_MARKING => {
                <Ptr<Heap> as ForRangeImpl<TSlot, 2>>::for_range_impl(heap, source_chunk, object, start_slot, end_slot);
            }
            // Marking with evacuation slot recording.
            6 => {
                <Ptr<Heap> as ForRangeImpl<TSlot, 6>>::for_range_impl(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking, no evacuation slot recording.
            3 => {
                <Ptr<Heap> as ForRangeImpl<TSlot, 3>>::for_range_impl(heap, source_chunk, object, start_slot, end_slot);
            }
            // Generational and marking with evacuation slot recording.
            7 => {
                <Ptr<Heap> as ForRangeImpl<TSlot, 7>>::for_range_impl(heap, source_chunk, object, start_slot, end_slot);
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
        if !value.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(host, CompressedHeapObjectSlot::with_slot(slot.base), value_object, mode);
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
        if !value.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(host, CompressedHeapObjectSlot::with_slot(slot.base), value_object, mode);
    }

    #[inline]
    pub unsafe fn for_value_maybe_object(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_weak(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(host, CompressedHeapObjectSlot::with_slot(slot.base), value_object, mode);
    }

    #[inline]
    pub unsafe fn for_value_ptr_heap_object(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_value_ptr_object(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(CompressedObjectSlot::from_tagged_impl(slot).base),
            value_object,
            mode,
        );
    }
}

impl<T: Copy> ForValue<Tagged<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr::<T>(host, slot, value, mode)
    }
}

rt::forward!(WriteBarrier as ForValue<TaggedHeapObject, HeapObject>: for_value(host: Ptr<HeapObject>, slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>, value: TaggedHeapObject, mode: WriteBarrierMode) = Self::for_value_ptr_heap_object);
rt::forward!(WriteBarrier as ForValue<TaggedObject, Object>: for_value(host: Ptr<HeapObject>, slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>, value: TaggedObject, mode: WriteBarrierMode) = Self::for_value_ptr_object);

impl<T: Copy> ForValue<TaggedUnion<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_union::<T>(host, slot, value, mode)
    }
}

impl<T: Copy> ForValue<TaggedUnion<T, TaggedObject>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_value(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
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
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_value_ptr_union_3::<T>(host, slot, value, mode)
    }
}

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_value_ptr_compressed_maybe_object_slot_object(
        host: Ptr<HeapObject>,
        slot: CompressedMaybeObjectSlot,
        value: TaggedObject,
        mode: WriteBarrierMode,
    ) {
        if Self::is_skip_write_barrier_mode(mode) {
            return;
        }
        let mut value_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::combined_write_barrier_internal(
            TaggedHeapObject::from_heap_object(host),
            CompressedHeapObjectSlot::with_slot(slot.base),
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
        rt::dcheck!(matches!(mode, WriteBarrierMode::UPDATE_WRITE_BARRIER));
        if !value.is_heap_object_strong() {
            return;
        }
        let host_chunk = MemoryChunk::from_heap_object(host);
        let heap_object_value = cast::<HeapObject, Object, _, TaggedHeapObject>(value);
        let value_chunk = MemoryChunk::from_heap_object_heap_object(heap_object_value);
        rt::dcheck!(!value_chunk.metadata().is_writable_shared());
        let pointers_from_here_are_interesting = !host_chunk.is_young_or_shared_chunk();
        let is_marking = host_chunk.is_marking();
        if is_marking {
            // Marking barrier: mark value & record slots when marking is on.
            Self::marking_slow_heap_object_compressed_heap_object_slot::<{ RecordYoungSlot::Yes as u8 }, true>(
                host.base,
                CompressedHeapObjectSlot::with_slot(slot.base),
                heap_object_value,
            );
            // Only trigger the generation barrier while marking is off. That way we
            // keep the remembered set empty after incremental marking started.
        } else if pointers_from_here_are_interesting && value_chunk.is_young_or_shared_chunk() {
            Self::combined_generational_and_shared_ephemeron_barrier_slow(host, slot.address(), heap_object_value);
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
        // DCHECK(!MemoryChunk::from_heap_object(value)->in_young_generation());
        if !FlagValues::STICKY_MARK_BITS.to_value() {}
        Self::marking(host, slot);
    }

    #[inline]
    pub unsafe fn for_trusted_pointer_ptr_code(
        host: Ptr<HeapObject>,
        slot: Ptr<TrustedPointerMember<Union<Code, BytecodeArray>>>,
        value: TaggedUnion<Union<Code, BytecodeArray>>,
        mode: WriteBarrierMode,
    ) {
        // Indirect pointers are only used when the sandbox is enabled.

        // TODO(leszeks): Avoid the cast to Address here, pass a pointer to the actual
        // handle field.
        Self::for_trusted_pointer(
            TaggedHeapObject::from_heap_object(host),
            TrustedPointerSlot::with_ptr(
                slot.raw() as usize,
                CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
            ),
            value.base,
            mode,
        );
    }
}

impl<T: Copy, const N: u16> ForTrustedPointer<T, Tagged<T>, N> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_trusted_pointer(
        host: Ptr<HeapObject>,
        slot: Ptr<TrustedPointerMember<T>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_trusted_pointer_ptr::<T, N>(host, slot, value, mode)
    }
}

rt::forward!(WriteBarrier as ForTrustedPointer<Union<Code, BytecodeArray>, TaggedUnion<Union<Code, BytecodeArray>>, 0>: for_trusted_pointer(host: Ptr<HeapObject>, slot: Ptr<TrustedPointerMember<Union<Code, BytecodeArray>>>, value: TaggedUnion<Union<Code, BytecodeArray>>, mode: WriteBarrierMode) = Self::for_trusted_pointer_ptr_code);

impl WriteBarrier {
    #[inline]
    pub unsafe fn for_js_dispatch_handle(host: TaggedHeapObject, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        Self::marking_js_dispatch_handle(host, handle);
    }

    #[inline]
    pub unsafe fn for_js_dispatch_handle_ptr(host: Ptr<HeapObject>, handle: JSDispatchHandle, mode: WriteBarrierMode) {
        Self::for_js_dispatch_handle(TaggedHeapObject::from_heap_object(host), handle, mode);
    }

    #[inline]
    pub unsafe fn for_protected_pointer(
        host: Tagged<TrustedObject>,
        slot: ProtectedPointerSlot,
        value: Tagged<TrustedObject>,
        mode: WriteBarrierMode,
    ) {
        if matches!(mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            return;
        }
        // Protected pointers are only used within trusted and shared trusted space.
        // DCHECK_IMPLIES(!v8_flags.sticky_mark_bits, !MemoryChunk::from_heap_object(value)->in_young_generation());
        if MemoryChunk::from_heap_object(value).in_writable_shared_space() {
            Self::shared_slow_trusted_object(host, slot, value);
        }
        Self::marking_trusted_object(host, slot, value);
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_smi_2(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnionTrustedObject,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        // DCHECK(TrustedHeapLayout::in_trusted_space(Tagged(host)));
        let mut value_object = TaggedHeapObject::new();
        if !value.base.get_heap_object_with_result_weak(value_object.p()) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object(TaggedHeapObject::from_heap_object(host)),
            ProtectedPointerSlot::new(slot.raw() as usize),
            unchecked_cast_heap_object(value_object),
            mode,
        );
    }

    #[inline]
    pub unsafe fn for_protected_pointer_heap_object_wasm_trusted_instance_data(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>,
        mode: WriteBarrierMode,
    ) {
        // Only a host in trusted space may hold a ProtectedTaggedMember (i.e. a
        // TaggedMember<T, TrustedSpaceCompressionScheme>). The type already implies
        // trusted space, but DCHECK to catch misuse.
        // DCHECK(TrustedHeapLayout::in_trusted_space(Tagged(host)));
        let mut value_object = TaggedHeapObject::new();
        if !value.base.base.get_heap_object_with_result_strong(value_object.p()) {
            return;
        }
        Self::for_protected_pointer(
            unchecked_cast_heap_object(TaggedHeapObject::from_heap_object(host)),
            ProtectedPointerSlot::new(slot.raw() as usize),
            unchecked_cast_heap_object(value_object),
            mode,
        );
    }
}

impl<T: Copy> ForProtectedPointer<Tagged<T>, T> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: Tagged<T>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object::<T>(host, slot, value, mode)
    }
}

impl<T: Copy> ForProtectedPointer<TaggedUnion<Union<Smi, T>, TaggedObject>, Union<Smi, T>> for WriteBarrier {
    #[inline(always)]
    unsafe fn for_protected_pointer(
        host: Ptr<HeapObject>,
        slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>,
        value: TaggedUnion<Union<Smi, T>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        WriteBarrier::for_protected_pointer_heap_object_smi::<T>(host, slot, value, mode)
    }
}

rt::forward!(WriteBarrier as ForProtectedPointer<TaggedUnionTrustedObject, Union3<Smi, TrustedObject, Weak<TrustedObject>>>: for_protected_pointer(host: Ptr<HeapObject>, slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>, value: TaggedUnionTrustedObject, mode: WriteBarrierMode) = Self::for_protected_pointer_heap_object_smi_2);
rt::forward!(WriteBarrier as ForProtectedPointer<TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>, Union<WasmTrustedInstanceData, WasmImportData>>: for_protected_pointer(host: Ptr<HeapObject>, slot: Ptr<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>>, value: TaggedUnion<Union<WasmTrustedInstanceData, WasmImportData>>, mode: WriteBarrierMode) = Self::for_protected_pointer_heap_object_wasm_trusted_instance_data);

impl WriteBarrier {
    #[inline]
    pub unsafe fn generational_for_reloc_info(
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        object: TaggedHeapObject,
    ) {
        if !HeapLayout::in_young_generation_heap_object(object) {
            return;
        }
        Self::generational_barrier_for_code_slow(host, rinfo, object);
    }

    #[inline]
    // DCHECK_NOT_NULL(isolate);
    pub unsafe fn is_local_marking(isolate: Ptr<Isolate>) -> bool { isolate.isolate_data_mut().is_local_marking() }

    #[inline]
    // DCHECK_NOT_NULL(isolate);
    pub unsafe fn is_any_marking(isolate: Ptr<Isolate>) -> bool { isolate.isolate_data_mut().is_any_marking_active() }

    #[inline]
    pub unsafe fn is_marking_untrusted(object: TaggedHeapObject) -> bool {
        MemoryChunk::from_heap_object_heap_object(object).is_marking()
    }

    #[inline]
    pub unsafe fn marking_for_testing(host: TaggedHeapObject, slot: CompressedObjectSlot, value: TaggedObject) {
        // DCHECK(!HasWeakHeapObjectTag(value));
        if !value.is_heap_object_strong() {
            return;
        }
        let value_heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(value);
        Self::marking_compressed_heap_object_slot(
            host,
            CompressedHeapObjectSlot::with_slot(slot.base),
            value_heap_object,
        );
    }

    #[inline]
    pub unsafe fn marking_compressed_maybe_object_slot(
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        let mut value_heap_object = TaggedHeapObject::new();
        if !value.get_heap_object_with_result_weak(value_heap_object.p()) {
            return;
        }
        // This barrier is called from generated code and from C++ code.
        // There must be no stores of InstructionStream values from generated code and
        // all stores of InstructionStream values in C++ must be handled by
        // combined_write_barrier_internal().
        rt::dcheck!(!TrustedHeapLayout::in_code_space(value_heap_object));
        Self::marking_compressed_heap_object_slot(
            host,
            CompressedHeapObjectSlot::with_slot(slot.base),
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
        Self::marking_slow_heap_object_compressed_heap_object_slot::<{ RecordYoungSlot::No as u8 }, false>(
            host, slot, value,
        );
    }

    #[inline]
    pub unsafe fn marking_for_reloc_info(
        host: Tagged<InstructionStream>,
        reloc_info: Ptr<RelocInfo>,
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
        reloc_info: Ptr<RelocInfo>,
        value: TaggedHeapObject,
    ) {
        let value_chunk = MemoryChunk::from_heap_object_heap_object(value);
        if !value_chunk.in_writable_shared_space() {
            return;
        }
        Self::shared_slow(host, reloc_info, value);
    }

    #[inline]
    pub unsafe fn for_array_buffer_extension(
        isolate: Ptr<Isolate>,
        host: Tagged<JSArrayBuffer>,
        extension: Ptr<ArrayBufferExtension>,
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
        if marking_barrier.is_null() || marking_barrier.is_not_major() {
            return;
        }
        Self::marking_slow_heap_object(host, slot);
    }

    #[inline]
    pub unsafe fn marking_trusted_object(
        host: Tagged<TrustedObject>,
        slot: ProtectedPointerSlot,
        value: Tagged<TrustedObject>,
    ) {
        if !Self::is_marking_untrusted(host.base) {
            return;
        }
        Self::marking_slow_trusted_object(host, slot, value);
    }

    #[inline]
    pub unsafe fn marking_js_dispatch_handle(host: TaggedHeapObject, handle: JSDispatchHandle) {
        let marking_barrier = Self::current_marking_barrier(host);
        if marking_barrier.is_null() || marking_barrier.is_not_major() {
            return;
        }
        Self::marking_slow_heap_object_js_dispatch_handle(host, handle);
    }

    /// Invoked from traced handles where no host object is available.
    #[inline]
    pub unsafe fn marking_from_traced_handle(value: TaggedObject) {
        if !value.is_heap_object_strong() {
            return;
        }
        Self::marking_slow_from_traced_handle(cast::<HeapObject, Object, _, _>(value));
    }

    #[inline]
    pub unsafe fn for_cpp_heap_pointer(
        host: TaggedUnion<UnionCppGCManagedBase>,
        slot: CppHeapPointerSlot,
        value: Ptr<rt::c_void>,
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
        if marking_barrier.is_not_major() {
            // There is no young-gen CppHeapPointerTable space so we should not mark
            // the table entry in this case.
            Self::generational_barrier_for_cpp_heap_pointer(marking_barrier.heap(), host, value);
            return;
        }
        // Marking for a full GC is enabled.
        Self::marking_slow_from_cpp_heap_wrappable(marking_barrier.heap(), host, slot, value);
    }

    #[inline]
    pub unsafe fn generational_barrier_for_cpp_heap_pointer(
        heap: Ptr<Heap>,
        host: TaggedUnion<UnionCppGCManagedBase>,
        value: Ptr<rt::c_void>,
    ) {
        if value.is_null() {
            return;
        }
        let page = BasePage::from_heap_object(host.base);
        let space_id = page.owner_identity();
        if matches!(space_id, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE) {
            return;
        }
        Self::generational_barrier_for_cpp_heap_pointer_slow(heap, host, value);
    }
}

rt::thread_local! { pub static CURRENT_MARKING_BARRIER: Ptr<MarkingBarrier>; }

impl WriteBarrier {
    pub unsafe fn current_marking_barrier(verification_candidate: TaggedHeapObject) -> Ptr<MarkingBarrier> {
        let marking_barrier = *CURRENT_MARKING_BARRIER.p();
        marking_barrier
    }

    pub unsafe fn set_for_thread(marking_barrier: Ptr<MarkingBarrier>) -> Ptr<MarkingBarrier> {
        let existing = *CURRENT_MARKING_BARRIER.p();
        *CURRENT_MARKING_BARRIER.p().m() = marking_barrier;
        existing
    }

    #[inline(never)]
    pub unsafe fn marking_slow_from_traced_handle(value: TaggedHeapObject) {
        let marking_barrier = Self::current_marking_barrier(value);
        marking_barrier.write_without_host(value);
    }

    /// This is currently a combined barrier for marking both the CppHeapPointerTable
    /// entry and the referenced object (if any).
    #[inline(never)]
    pub unsafe fn marking_slow_from_cpp_heap_wrappable(
        heap: Ptr<Heap>,
        host: TaggedUnion<UnionCppGCManagedBase>,
        slot: CppHeapPointerSlot,
        object: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(!heap.cpp_heap().is_null());
        let marking_barrier = Self::current_marking_barrier(host.base);
        let isolate = IsolateForPointerCompression::new(marking_barrier.heap().isolate());
        let table = isolate.get_cpp_heap_pointer_table();
        let space = isolate.get_cpp_heap_pointer_table_space();
        let handle = slot.relaxed_load_handle();
        table.mark(space, handle, slot.address());
        // The check here ensures that a handle (slot) and its object marking state
        // stay in sync to avoid a marked handle pointing to an unmarked object.
        sbxcheck_eq!(
            table.get(handle, ANY_CPP_HEAP_POINTER),
            object.raw() as usize,
            c"table.Get(handle, kAnyCppHeapPointer) == reinterpret_cast<Address>(object)"
        );
        if !object.is_null() {
            CppHeap::from(heap.cpp_heap()).write_barrier(object);
        }
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_cpp_heap_pointer_slow(
        heap: Ptr<Heap>,
        host: TaggedUnion<UnionCppGCManagedBase>,
        value: Ptr<rt::c_void>,
    ) {
        let cpp_heap = heap.cpp_heap();
        CppHeap::from(cpp_heap).remember_cross_heap_reference_if_needed(host, value);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_instruction_stream(
        host: Tagged<InstructionStream>,
        reloc_info: Ptr<RelocInfo>,
        value: TaggedHeapObject,
    ) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        marking_barrier.write_instruction_stream(host, reloc_info, value);
    }

    #[inline(never)]
    pub unsafe fn shared_slow(host: Tagged<InstructionStream>, reloc_info: Ptr<RelocInfo>, value: TaggedHeapObject) {
        let info = MarkCompactCollector::process_reloc_info(host, reloc_info, value);
        let _write_scope = rt::scoped(MutexGuard::from_mutex(info.page_metadata.mutex()));
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert_typed(
            info.page_metadata,
            info.slot_type,
            info.offset,
        );
    }

    #[inline(never)]
    pub unsafe fn shared_heap_barrier_slow(object: TaggedHeapObject, slot: usize) {
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        rt::dcheck!(!chunk.in_writable_shared_space());
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
            { AccessMode::ATOMIC as i32 },
            { BasicSlotSetAccessMode::ATOMIC as u8 },
            { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
        >(sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(chunk.metadata()), (*chunk).offset(slot));
    }

    #[inline(never)]
    pub unsafe fn shared_slow_trusted_object(
        host: Tagged<TrustedObject>,
        slot: ProtectedPointerSlot,
        value: Tagged<TrustedObject>,
    ) {
        // DCHECK(MemoryChunk::from_heap_object(value)->in_writable_shared_space());
        if !MemoryChunk::from_heap_object(host).in_writable_shared_space() {
            let host_chunk_metadata = MutablePage::from_heap_object(Isolate::Current(), host.base);
            RememberedSet::<{ RememberedSetType::TRUSTED_TO_SHARED_TRUSTED as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_chunk_metadata, (*host_chunk_metadata).offset(slot.base.base.address()));
        }
    }

    #[inline(never)]
    pub unsafe fn marking_slow(host: Tagged<JSArrayBuffer>, extension: Ptr<ArrayBufferExtension>) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        if marking_barrier.is_null() {
            return;
        }
        marking_barrier.write_js_array_buffer(host, extension);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_external_pointer_slot(
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        handle: u32,
    ) {
        rt::dcheck!(handle == slot.relaxed_load_handle());
        let marking_barrier = Self::current_marking_barrier(host);
        if marking_barrier.is_null() {
            return;
        }
        let isolate = marking_barrier.heap().isolate();
        if is_shared_external_pointer_type(slot.tag_range()) {
            if marking_barrier.is_not_major() && !isolate.isolate_data_mut().is_shared_marking() {
                return;
            }
        } else if !marking_barrier.is_activated() {
            return;
        }
        let isolate_for_compression = IsolateForPointerCompression::new(isolate);
        let table = isolate_for_compression.get_external_pointer_table_for(slot.tag_range());
        let space = isolate_for_compression.get_external_pointer_table_space_for(slot.tag_range(), host.address());
        // DCHECK(!space->is_internal_read_only_space());
        table.mark(space, handle, slot.address(), slot.tag_range());
        if marking_barrier.is_minor() && HeapLayout::in_young_generation_heap_object(host) {
            let host_page = MutablePage::from_heap_object(isolate, host);
            RememberedSet::<{ RememberedSetType::SURVIVOR_TO_EXTERNAL_POINTER as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_page).offset(slot.address()));
        }
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object(host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let marking_barrier = Self::current_marking_barrier(host);
        marking_barrier.write(host, slot);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_trusted_object(
        host: Tagged<TrustedObject>,
        slot: ProtectedPointerSlot,
        value: Tagged<TrustedObject>,
    ) {
        let marking_barrier = Self::current_marking_barrier(host.base);
        marking_barrier.write_slot_protected_pointer_slot(host.base, slot, value.base);
    }

    #[inline(never)]
    pub unsafe fn marking_slow_heap_object_js_dispatch_handle(host: TaggedHeapObject, handle: JSDispatchHandle) {
        let marking_barrier = Self::current_marking_barrier(host);
        // The JSDispatchTable is only marked during major GC so we can skip the
        // barrier if we're only doing a minor GC.
        // This is mostly an optimization, but it does help avoid scenarios where a
        // minor GC marking barrier marks a table entry as alive but not the Code
        // object contained in it (because it's not a young-gen object).
        if marking_barrier.is_minor() {
            return;
        }
        // Mark both the table entry and its content.
        let isolate = Isolate::Current();
        let jdt = isolate.js_dispatch_table();
        jdt.mark(handle);
        marking_barrier.mark_value(host, jdt.get_code(handle).base);
        // We don't need to record a slot here because the entries in the
        // JSDispatchTable are not compacted and because the pointers stored in the
        // table entries are updated after compacting GC.
    }

    pub unsafe fn marking_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(raw_host));
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let value = slot.deref().ptr();
        Self::marking_compressed_maybe_object_slot(
            host,
            slot,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(value),
        );
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn trusted_pointer_marking_from_code(raw_host: usize, raw_slot: usize, raw_tag: usize) -> i32 {
        let host = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(raw_host));
        let tag = raw_tag as TrustedPointerTag;
        rt::dcheck!(is_valid_trusted_pointer_tag(tag));
        let slot = TrustedPointerSlot::with_ptr(raw_slot, CppHeapPointerTagRange::new(tag));
        Self::marking(host, slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn shared_marking_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(raw_host));
        let slot = CompressedMaybeObjectSlot::new(raw_slot);
        let raw_value = slot.deref().ptr();
        let value = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            raw_value,
        );
        rt::dcheck!(HeapLayout::in_writable_shared_space(host));
        Self::marking_compressed_maybe_object_slot(host, slot, value);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn shared_from_code(raw_host: usize, raw_slot: usize) -> i32 {
        let host = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(raw_host));
        rt::dcheck!(!HeapLayout::in_writable_shared_space(host));
        Self::shared_heap_barrier_slow(host, raw_slot);
        // Called by WriteBarrierCodeStubAssembler, which doesn't accept void type
        0
    }

    pub unsafe fn page_flags_are_consistent(object: TaggedHeapObject) -> bool {
        let metadata = BasePage::from_heap_object_isolate(Isolate::Current(), object);
        let chunk = MemoryChunk::from_heap_object_heap_object(object);
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            let identity = metadata.owner().identity();
            // Generation consistency.
            check_eq!(
                matches!(identity, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE),
                chunk.in_young_generation(),
                c"identity == NEW_SPACE || identity == NEW_LO_SPACE == chunk->InYoungGeneration()"
            );
        }
        // Marking consistency.
        if metadata.is_writable() {
            // RO_SPACE can be shared between heaps, so we can't use RO_SPACE objects to
            // find a heap. The exception is when the ReadOnlySpace is writeable, during
            // bootstrapping, so explicitly allow this case.
            let heap = Heap::from_writable_heap_object(object);
            if chunk.in_writable_shared_space() {
                // The marking bit is not set for chunks in shared spaces during MinorMS
                // concurrent marking.
                check_eq!(
                    chunk.is_marking(),
                    heap.incremental_marking().is_major_marking(),
                    c"chunk->IsMarking() == heap->incremental_marking()->IsMajorMarking()"
                );
            } else {
                check_eq!(
                    chunk.is_marking(),
                    heap.incremental_marking().is_marking(),
                    c"chunk->IsMarking() == heap->incremental_marking()->IsMarking()"
                );
            }
        } else {
            // Non-writable RO_SPACE must never have marking flag set.
            check!(!chunk.is_marking(), c"!chunk->IsMarking()");
        }
        true
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_for_code_slow(
        host: Tagged<InstructionStream>,
        rinfo: Ptr<RelocInfo>,
        value: TaggedHeapObject,
    ) {
        rt::dcheck!(HeapLayout::in_young_generation_heap_object(value));
        let info = MarkCompactCollector::process_reloc_info(host, rinfo, value);
        let _write_scope = rt::scoped(MutexGuard::from_mutex(info.page_metadata.mutex()));
        RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert_typed(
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
            table_chunk.heap().ephemeron_remembered_set().record_ephemeron_key_write(table, slot);
        } else {
            rt::dcheck!(MemoryChunk::from_heap_object_heap_object(value).in_writable_shared_space());
            rt::dcheck!(!HeapLayout::in_writable_shared_space(table.base));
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
            rt::dcheck!(MemoryChunk::from_heap_object_heap_object(value).in_writable_shared_space());
            rt::dcheck!(!HeapLayout::in_writable_shared_space(object));
            Self::shared_heap_barrier_slow(object, slot);
        }
    }

    /// Either marking is on, or we are dealing with an old (non-shared) to
    /// young/shared write.
    #[inline(never)]
    pub unsafe fn combined_write_barrier_internal_slow(
        host: TaggedHeapObject,
        host_chunk: Ptr<MemoryChunk>,
        slot: CompressedHeapObjectSlot,
        value: TaggedHeapObject,
        value_chunk: Ptr<MemoryChunk>,
    ) {
        rt::dcheck!(
            host_chunk.pointers_from_here_are_interesting() || value_chunk.pointers_from_here_are_interesting()
        );
        // Generational or shared heap write barrier (old-to-new or
        // old-to-shared).
        let pointers_from_here_are_interesting = !host_chunk.is_young_or_shared_chunk();
        if pointers_from_here_are_interesting && value_chunk.is_young_or_shared_chunk() {
            Self::combined_generational_and_shared_barrier_slow(host, slot.address(), value);
        }
        // Marking barrier: mark value & record slots when marking is on.
        if host_chunk.is_marking() {
            Self::marking_slow_heap_object_compressed_heap_object_slot::<{ RecordYoungSlot::No as u8 }, false>(
                host, slot, value,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn generational_barrier_slow(host: TaggedHeapObject, slot: usize, value: TaggedHeapObject) {
        let local_heap = LocalHeap::current();
        let host_chunk = MemoryChunk::from_heap_object_heap_object(host);
        let host_page = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(
            host_chunk.metadata_with_isolate_mut(local_heap.heap().isolate()),
        );
        if local_heap.is_main_thread() {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                { AccessMode::NON_ATOMIC as i32 },
                { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                0,
            >(host_page, (*host_chunk).offset(slot));
        } else {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW_BACKGROUND as u32 }>::insert::<
                { AccessMode::ATOMIC as i32 },
                { BasicSlotSetAccessMode::ATOMIC as u8 },
                { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
            >(host_page, (*host_chunk).offset(slot));
        }
    }

    /// Trampolines for generated code. Have to take raw addresses.
    pub unsafe fn ephemeron_key_write_barrier_from_code(
        raw_object: usize,
        key_slot_address: usize,
        isolate: Ptr<Isolate>,
    ) {
        let table =
            cast::<EphemeronHashTable, Object, _, Tagged<EphemeronHashTable>>(TaggedObject::with_usize(raw_object));
        let key_slot = CompressedObjectSlot::new(key_slot_address);
        Self::for_ephemeron_hash_table(table, key_slot, key_slot.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

pub type RangeWriteBarrierMode = u32;
pub const DO_GENERATIONAL_OR_SHARED: RangeWriteBarrierMode = 1 << 0;
pub const DO_MARKING: RangeWriteBarrierMode = 1 << 1;
pub const DO_EVACUATION_SLOT_RECORDING: RangeWriteBarrierMode = 1 << 2;

/// The generational or shared barrier for a range of slots while nothing is being
/// marked. Objects that lie side by side in an array were often allocated one
/// after the other, so a few pages hold all of them. Hence the slots of a cell of
/// the old-to-new set are done together: a loop without branches, for which
/// compilers use vectors, compares their values with the pages seen before, and
/// the cell is written once.
pub unsafe fn generational_for_range_compressed_maybe_object_slot(
    heap: Ptr<Heap>,
    source_chunk: Ptr<MemoryChunk>,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    // The page of a value, with the bit that tells it from a Smi.
    let read_only_page = (heap.read_only_space().first_page_address() | HEAP_OBJECT_TAG as usize) as u32 & PAGE_MASK;
    let mut old_page = read_only_page;
    // The mask clears this bit, so there is no such page.
    let mut young_page = (SMI_TAG_MASK << 1) as u32;
    let source_page_metadata = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(source_chunk.metadata());
    let mut slot = start_slot;
    while slot.lt(end_slot.base) {
        let offset = (*source_chunk).offset(slot.address());
        let count = end_slot
            .sub(slot.base)
            .min(SLOTS_PER_CELL as usize - offset / TAGGED_SIZE as usize % SLOTS_PER_CELL as usize)
            as i32;
        let values = slot.location();
        let mut young_slots: u32 = 0;
        let mut all_known = false;
        if count == SLOTS_PER_CELL {
            let mut unknown: u32 = 0;
            for i in 0..SLOTS_PER_CELL {
                let page = *values.offset(i as isize) & PAGE_MASK;
                young_slots |= ((page == young_page) as u32) << i;
                unknown |= ((page != young_page) & (page != old_page) & (page != read_only_page)) as u32
                    & *values.offset(i as isize);
            }
            // A Smi has no page.
            all_known = has_smi_tag!(unknown);
        }
        if !all_known {
            young_slots = 0;
            for i in 0..count {
                let mut value = TaggedHeapObject::new();
                if !slot.add(i as u32).deref().get_heap_object_with_result_weak(value.p()) {
                    continue;
                }
                let page = *values.offset(i as isize) & PAGE_MASK;
                if HeapLayout::in_young_generation_heap_object(value) {
                    young_page = page;
                    young_slots |= 1u32.wrapping_shl(i as u32);
                } else if HeapLayout::in_writable_shared_space(value) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(
                        source_page_metadata, offset.wrapping_add(i.wrapping_mul(TAGGED_SIZE) as usize)
                    );
                } else if page != read_only_page {
                    old_page = page;
                }
            }
        }
        if young_slots != 0 {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert_all(
                source_page_metadata,
                offset,
                young_slots,
            );
        }
        slot.add_assign::<{ SLOT_DATA_SIZE_U32 }>(count as u32);
    }
}

pub unsafe fn generational_for_range_compressed_object_slot(
    heap: Ptr<Heap>,
    source_chunk: Ptr<MemoryChunk>,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    // The page of a value, with the bit that tells it from a Smi.
    let read_only_page = (heap.read_only_space().first_page_address() | HEAP_OBJECT_TAG as usize) as u32 & PAGE_MASK;
    let mut old_page = read_only_page;
    // The mask clears this bit, so there is no such page.
    let mut young_page = (SMI_TAG_MASK << 1) as u32;
    let source_page_metadata = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(source_chunk.metadata());
    let mut slot = start_slot;
    while slot.lt(end_slot.base) {
        let offset = (*source_chunk).offset(slot.address());
        let count = end_slot
            .sub(slot.base)
            .min(SLOTS_PER_CELL as usize - offset / TAGGED_SIZE as usize % SLOTS_PER_CELL as usize)
            as i32;
        let values = slot.location();
        let mut young_slots: u32 = 0;
        let mut all_known = false;
        if count == SLOTS_PER_CELL {
            let mut unknown: u32 = 0;
            for i in 0..SLOTS_PER_CELL {
                let page = *values.offset(i as isize) & PAGE_MASK;
                young_slots |= ((page == young_page) as u32) << i;
                unknown |= ((page != young_page) & (page != old_page) & (page != read_only_page)) as u32
                    & *values.offset(i as isize);
            }
            // A Smi has no page.
            all_known = has_smi_tag!(unknown);
        }
        if !all_known {
            young_slots = 0;
            for i in 0..count {
                let mut value = TaggedHeapObject::new();
                if !slot.add(i as u32).deref().get_heap_object_with_result_strong(value.p()) {
                    continue;
                }
                let page = *values.offset(i as isize) & PAGE_MASK;
                if HeapLayout::in_young_generation_heap_object(value) {
                    young_page = page;
                    young_slots |= 1u32.wrapping_shl(i as u32);
                } else if HeapLayout::in_writable_shared_space(value) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(
                        source_page_metadata, offset.wrapping_add(i.wrapping_mul(TAGGED_SIZE) as usize)
                    );
                } else if page != read_only_page {
                    old_page = page;
                }
            }
        }
        if young_slots != 0 {
            RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert_all(
                source_page_metadata,
                offset,
                young_slots,
            );
        }
        slot.add_assign::<{ SLOT_DATA_SIZE_U32 }>(count as u32);
    }
}

rt::forward!(Ptr<Heap> as GenerationalForRange<CompressedMaybeObjectSlot>: generational_for_range(heap: Self, source_chunk: Ptr<MemoryChunk>, start_slot: CompressedMaybeObjectSlot, end_slot: CompressedMaybeObjectSlot) = generational_for_range_compressed_maybe_object_slot);
rt::forward!(Ptr<Heap> as GenerationalForRange<CompressedObjectSlot>: generational_for_range(heap: Self, source_chunk: Ptr<MemoryChunk>, start_slot: CompressedObjectSlot, end_slot: CompressedObjectSlot) = generational_for_range_compressed_object_slot);

pub const SLOTS_PER_CELL: i32 = BITS_PER_CELL;

/// The page of a value, with the bit that tells it from a Smi.
pub const PAGE_MASK: u32 = !((NormalPage::PAGE_SIZE - 1) as u32) | SMI_TAG_MASK as u32;

pub unsafe fn for_range_impl<const MODE_MASK: i32>(
    heap: Ptr<Heap>,
    source_chunk: Ptr<MemoryChunk>,
    object: TaggedHeapObject,
    start_slot: CompressedMaybeObjectSlot,
    end_slot: CompressedMaybeObjectSlot,
) {
    let marking_barrier = WriteBarrier::current_marking_barrier(object);
    let source_page_metadata = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(source_chunk.metadata());
    let mut slot = start_slot;
    while slot.lt(end_slot.base) {
        'next: {
            let value = slot.deref();
            let mut value_heap_object = TaggedHeapObject::new();
            if !value.get_heap_object_with_result_weak(value_heap_object.p()) {
                break 'next;
            }
            if (MODE_MASK & DO_GENERATIONAL_OR_SHARED as i32) != 0 {
                if HeapLayout::in_young_generation_heap_object(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(source_page_metadata, (*source_chunk).offset(slot.address()));
                } else if HeapLayout::in_writable_shared_space(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(source_page_metadata, (*source_chunk).offset(slot.address()));
                }
            }
            marking_barrier.mark_value(object, value_heap_object);
            if (MODE_MASK & DO_EVACUATION_SLOT_RECORDING as i32) != 0 {
                MarkCompactCollector::record_slot_memory_chunk::<false>(
                    source_chunk,
                    CompressedHeapObjectSlot::with_slot(slot.base),
                    value_heap_object,
                );
            }
        }
        slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

pub unsafe fn for_range_impl_compressed_object_slot<const MODE_MASK: i32>(
    heap: Ptr<Heap>,
    source_chunk: Ptr<MemoryChunk>,
    object: TaggedHeapObject,
    start_slot: CompressedObjectSlot,
    end_slot: CompressedObjectSlot,
) {
    let marking_barrier = WriteBarrier::current_marking_barrier(object);
    let source_page_metadata = sbx_cast_ptr::<MutablePage, _, CastTraitsMutablePage>(source_chunk.metadata());
    let mut slot = start_slot;
    while slot.lt(end_slot.base) {
        'next: {
            let value = slot.deref();
            let mut value_heap_object = TaggedHeapObject::new();
            if !value.get_heap_object_with_result_strong(value_heap_object.p()) {
                break 'next;
            }
            if (MODE_MASK & DO_GENERATIONAL_OR_SHARED as i32) != 0 {
                if HeapLayout::in_young_generation_heap_object(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_NEW as u32 }>::insert::<
                        { AccessMode::NON_ATOMIC as i32 },
                        { BasicSlotSetAccessMode::NON_ATOMIC as u8 },
                        0,
                    >(source_page_metadata, (*source_chunk).offset(slot.address()));
                } else if HeapLayout::in_writable_shared_space(value_heap_object) {
                    RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::insert::<
                        { AccessMode::ATOMIC as i32 },
                        { BasicSlotSetAccessMode::ATOMIC as u8 },
                        { BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 },
                    >(source_page_metadata, (*source_chunk).offset(slot.address()));
                }
            }
            marking_barrier.mark_value(object, value_heap_object);
            if (MODE_MASK & DO_EVACUATION_SLOT_RECORDING as i32) != 0 {
                MarkCompactCollector::record_slot_memory_chunk::<false>(
                    source_chunk,
                    CompressedHeapObjectSlot::with_slot(slot.base),
                    value_heap_object,
                );
            }
        }
        slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
    }
}

impl<const MODE_MASK: i32> ForRangeImpl<CompressedMaybeObjectSlot, MODE_MASK> for Ptr<Heap> {
    #[inline(always)]
    unsafe fn for_range_impl(
        heap: Self,
        source_chunk: Ptr<MemoryChunk>,
        object: TaggedHeapObject,
        start_slot: CompressedMaybeObjectSlot,
        end_slot: CompressedMaybeObjectSlot,
    ) {
        for_range_impl::<MODE_MASK>(heap, source_chunk, object, start_slot, end_slot)
    }
}

impl<const MODE_MASK: i32> ForRangeImpl<CompressedObjectSlot, MODE_MASK> for Ptr<Heap> {
    #[inline(always)]
    unsafe fn for_range_impl(
        heap: Self,
        source_chunk: Ptr<MemoryChunk>,
        object: TaggedHeapObject,
        start_slot: CompressedObjectSlot,
        end_slot: CompressedObjectSlot,
    ) {
        for_range_impl_compressed_object_slot::<MODE_MASK>(heap, source_chunk, object, start_slot, end_slot)
    }
}

pub trait GenerationalForRange<TSlot>: Sized {
    unsafe fn generational_for_range(
        heap: Ptr<Heap>,
        source_chunk: Ptr<MemoryChunk>,
        start_slot: TSlot,
        end_slot: TSlot,
    );
}

pub trait ForRangeImpl<TSlot, const MODE_MASK: i32>: Sized {
    unsafe fn for_range_impl(
        heap: Ptr<Heap>,
        source_chunk: Ptr<MemoryChunk>,
        object: TaggedHeapObject,
        start_slot: TSlot,
        end_slot: TSlot,
    );
}

impl WriteBarrierModeScope {
    pub unsafe fn construct(&self, mode: WriteBarrierMode) {
        self.m().object = TaggedHeapObject::new();
        self.m().mode = optional_2::from_value_2(mode);
        // DCHECK_NE(SKIP_WRITE_BARRIER_SCOPE, mode);
    }

    pub unsafe fn construct_with_object(&self, object: TaggedHeapObject, mode: WriteBarrierMode) {
        self.m().object = object;
        self.m().mode = optional_2::from_value_2(mode);
    }

    pub unsafe fn destroy(&self) {}
}
