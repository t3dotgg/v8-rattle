// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-visitor-inl.h, src/heap/marking-visitor.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, NULL_EXTERNAL_POINTER_HANDLE, is_shared_external_pointer_type,
};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::strong_alias::{JSDispatchHandle, eq_2};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CodeFlushMode, HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, RELAXED_LOAD, RecordYoungSlot,
    TrustedPointerMode, is_baseline_code_flushing_enabled, is_byte_code_flushing_enabled, is_flushing_disabled,
    is_force_flushing_enabled,
};
use crate::src::common::ptr_compr::{DecompressTagged, ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{ConcurrentHeapVisitor, HeapVisitor, MaybeObjectSize};
use crate::src::heap::mark_compact::MainMarkingVisitor;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot, WeakObjectsLocal,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    CastTraitsImpl, cast, is_union_tagged, trusted_cast, try_cast, try_cast_tagged_union, unchecked_cast_union_2,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::is_resumable_function;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase,
};
use crate::src::objects::heap_object::{
    HeapObject, is_bytecode_array_heap_object, is_code, is_descriptor_array_heap_object, is_free_space_or_filler,
    is_map_heap_object, is_shared_function_info, is_transition_array,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, ArrayBufferExtensionAge};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::map::{Map, VisitorId};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_heap_object_heap_object};
use crate::src::objects::objects::{CastTraitsCode, CastTraitsSharedFunctionInfo, Object};
use crate::src::objects::objects_body_descriptors::{
    DescriptorArrayBodyDescriptor, FixedArrayBodyDescriptor, SuffixRangeBodyDescriptor,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionInterpreterData};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union, Union3, Union4};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableSpace};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::is_shared_trusted_pointer_type;
use crate::src::utils::utils::saturate_add;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapHeapObject;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetHeapObject, RawHashSetIteratorHeapObject,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// The base class for all marking visitors (main and concurrent marking) but
/// also for e.g. the reference summarizer. It implements marking logic with
/// support for bytecode flushing, embedder tracing and weak references.
///
/// Derived classes are expected to provide the following methods:
/// - can_update_values_in_heap
/// - AddStrongReferenceForReferenceSummarizer
/// - AddWeakReferenceForReferenceSummarizer
/// - marking_state
/// - mark_pointer_table_entry
/// - RecordSlot
/// - record_reloc_slot
///
/// These methods capture the difference between the different visitor
/// implementations. For example, the concurrent visitor has to use the locking
/// for string types that can be transitioned to other types on the main thread
/// concurrently. On the other hand, the reference summarizer is not supposed to
/// write into heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase<ConcreteVisitor> {
    pub base: ConcurrentHeapVisitor<ConcreteVisitor>,
    pub local_marking_worklists: Ptr<MarkingWorklistsLocal>,
    pub local_weak_objects: Ptr<WeakObjectsLocal>,
    pub key_to_values: Ptr<FlatHashMapHeapObject>,
    pub heap: Ptr<Heap>,
    pub mark_compact_epoch: u32,
    pub code_flush_mode: EnumSet<CodeFlushMode>,
    pub should_keep_ages_unchanged: bool,
    pub code_flushing_increase: u16,
    pub external_pointer_table: Ptr<ExternalPointerTable>,
    pub shared_external_pointer_table: Ptr<ExternalPointerTable>,
    pub shared_external_pointer_space: Ptr<ExternalPointerTableSpace>,
    pub cpp_heap_pointer_table: Ptr<CppHeapPointerTable>,
    pub trusted_pointer_table: Ptr<TrustedPointerTable>,
    pub shared_trusted_pointer_table: Ptr<TrustedPointerTable>,
    pub _of: PhantomData<ConcreteVisitor>,
}

rt::derives!([ConcreteVisitor: Copy] MarkingVisitorBase<ConcreteVisitor>, base: ConcurrentHeapVisitor<ConcreteVisitor>);

impl<ConcreteVisitor: Copy> MarkingVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn destroy(&self) { ConcurrentHeapVisitor::<ConcreteVisitor>::destroy(self); }

    /// ObjectVisitor overrides.
    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject)
    where
        Self: ProcessStrongHeapObjectCompressedObjectSlot,
    {
        let map = host.map();
        <Self as ProcessStrongHeapObjectCompressedObjectSlot>::process_strong_heap_object(
            self,
            host,
            host.map_slot(),
            map.base,
        );
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(&self, host: TaggedHeapObject, p: CompressedObjectSlot)
    where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        self.visit_pointers_impl_compressed_object_slot(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        self.visit_pointers_impl(host, p, p.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointers(&self, host: TaggedHeapObject, start: CompressedObjectSlot, end: CompressedObjectSlot)
    where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        self.visit_pointers_impl_compressed_object_slot(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        self.visit_pointers_impl(host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot)
    where
        Self: ProcessStrongHeapObjectInstructionStreamSlot<ExternalCodeCompressionScheme, InstructionStreamSlot>,
    {
        self.visit_strong_pointer_impl::<ExternalCodeCompressionScheme>(host.base, slot);
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Weak list pointers should be ignored during marking. The lists are
        // reconstructed after GC.
    }

    #[inline(always)]
    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot)
    where
        Self: ProcessStrongHeapObjectInstructionStreamSlot<TrustedSpaceCompressionScheme, ProtectedPointerSlot>,
    {
        self.visit_strong_pointer_impl::<TrustedSpaceCompressionScheme>(host.base, slot);
    }

    #[inline(always)]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) where
        Self: ProcessStrongHeapObjectProtectedMaybeObjectSlot + ProcessWeakHeapObjectProtectedMaybeObjectSlot,
    {
        self.visit_pointers_impl_protected_maybe_object_slot(host.base, slot, slot.add(1));
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    // ===========================================================================
    // Visiting strong and weak pointers =========================================
    // ===========================================================================

    /// Marks the object  and pushes it on the marking work list. The `host` is
    /// used for the reference summarizer to valide that the heap snapshot is in
    /// sync with the marker.
    #[inline(always)]
    // DCHECK(heap->Contains(object));
    pub unsafe fn mark_object(
        &self,
        retainer: TaggedHeapObject,
        object: TaggedHeapObject,
        target_worklist: WorklistTarget,
    ) -> bool {
        MarkingHelper::try_mark_and_push(
            self.heap,
            self.local_marking_worklists,
            self.concrete_visitor().cast::<FullMarkingVisitorBase<ConcreteVisitor>>().marking_state(),
            target_worklist,
            object,
        )
    }

    #[inline(always)]
    pub unsafe fn is_trivial_weak_reference_value(host: TaggedHeapObject, heap_object: TaggedHeapObject) -> bool {
        !is_map_heap_object(heap_object)
            || !(is_map_heap_object(host) || is_transition_array(host) || is_descriptor_array_heap_object(host))
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn visit_pointers_impl(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let object =
                    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
                let optional_object = self.get_object_filter_read_only_and_smi_fast(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                object.assign::<Object, _>(*optional_object.deref());
                let mut heap_object = TaggedHeapObject::new();
                if object.get_heap_object_if_strong_weak(heap_object.p()) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    <Self as ProcessStrongHeapObject>::process_strong_heap_object(
                        self,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                } else if CompressedMaybeObjectSlot::CAN_BE_WEAK && object.get_heap_object_if_weak_weak(heap_object.p())
                {
                    <Self as ProcessWeakHeapObject>::process_weak_heap_object(
                        self,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        Self: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let mut slot = start;
        while slot.lt(end.base) {
            'next: {
                let optional_object = self.get_object_filter_read_only_and_smi_fast_compressed_object_slot(slot);
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional_object.deref();
                let mut heap_object = TaggedHeapObject::new();
                if object.get_heap_object_if_strong_strong(heap_object.p()) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    <Self as ProcessStrongHeapObject>::process_strong_heap_object(
                        self,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                } else if CompressedObjectSlot::CAN_BE_WEAK && object.get_heap_object_if_weak_strong(heap_object.p()) {
                    <Self as ProcessWeakHeapObject>::process_weak_heap_object(
                        self,
                        host,
                        CompressedHeapObjectSlot::with_slot(slot.base),
                        heap_object,
                    );
                }
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_protected_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) where
        Self: ProcessStrongHeapObjectProtectedMaybeObjectSlot + ProcessWeakHeapObjectProtectedMaybeObjectSlot,
    {
        let mut slot = start;
        while slot.lt(end.base.base) {
            // The fast check doesn't support the trusted cage, so skip it.
            let object = slot.relaxed_load();
            let mut heap_object = TaggedHeapObject::new();
            if object.get_heap_object_if_strong_weak(heap_object.p()) {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                <Self as ProcessStrongHeapObjectProtectedMaybeObjectSlot>::process_strong_heap_object(
                    self,
                    host,
                    slot,
                    heap_object,
                );
            } else if ProtectedMaybeObjectSlot::CAN_BE_WEAK && object.get_heap_object_if_weak_weak(heap_object.p()) {
                <Self as ProcessWeakHeapObjectProtectedMaybeObjectSlot>::process_weak_heap_object(
                    self,
                    host,
                    slot,
                    heap_object,
                );
            }
            slot.inc::<{ SLOT_DATA_SIZE_U32 }>();
        }
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn visit_strong_pointer_impl<T: Copy>(
        &self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
    ) where
        T: DecompressTagged,
        Self: ProcessStrongHeapObjectInstructionStreamSlot<T, OffHeapCompressedObjectSlot<T>>,
    {
        let object = slot.relaxed_load();
        let mut heap_object = TaggedHeapObject::new();
        if object.get_heap_object_with_result_strong(heap_object.p()) {
            <Self as ProcessStrongHeapObjectInstructionStreamSlot<T, OffHeapCompressedObjectSlot<T>>>::process_strong_heap_object(self, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        // DCHECK(!slot.tag_range().is_empty());
        let handle = slot.relaxed_load_handle();
        let table: Ptr<ExternalPointerTable>;
        let space: Ptr<ExternalPointerTableSpace>;
        if is_shared_external_pointer_type(slot.tag_range()) {
            table = self.shared_external_pointer_table;
            space = self.shared_external_pointer_space;
        } else {
            table = self.external_pointer_table;
            space = if HeapLayout::in_young_generation_heap_object(host) {
                self.heap.young_external_pointer_space()
            } else {
                self.heap.old_external_pointer_space()
            };
        }
        table.mark(space, handle, slot.address(), slot.tag_range());
        if !slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
            return;
        }
        let maybe_extension = table.get(handle, slot.tag_range());
        if maybe_extension != 0 {
            let extension = Ptr::new(maybe_extension as *mut ArrayBufferExtension);
            sbxcheck_eq!((if space == self.heap.young_external_pointer_space() { ArrayBufferExtensionAge::Young } else { ArrayBufferExtensionAge::Old }), extension.age(), c"space == heap_->young_external_pointer_space() ? ArrayBufferExtension::Age::kYoung : ArrayBufferExtension::Age::kOld == extension->age()");
            extension.mark();
        }
    }

    #[inline(always)]
    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        // It's crucial to only load the handle here once and avoid a double-fetch to
        // make sure that a handle (slot) has its corresponding object marked as well.
        let handle = slot.relaxed_load_handle();
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let table = self.cpp_heap_pointer_table;
        let space = self.heap.cpp_heap_pointer_space();
        table.mark(space, handle, slot.address());
        let cpp_heap_pointer = table.get(handle, ANY_CPP_HEAP_POINTER);
        if cpp_heap_pointer != 0 {
            self.local_marking_worklists
                .cpp_marking_state()
                .mark_and_push(Ptr::new(cpp_heap_pointer as *mut rt::c_void));
        }
    }

    #[inline(always)]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if matches!(mode, TrustedPointerMode::Strong) {
            // Load the referenced object (if the slot is initialized) and mark it as
            // alive if necessary. Indirect pointers never have to be added to a
            // remembered set because the referenced object will update the pointer
            // table entry when it is relocated.
            // The marker might visit objects whose trusted pointers to each other
            // are not yet or no longer accessible, so we must handle those here.
            let value = slot.relaxed_load_allow_unpublished(IsolateForSandbox::from_isolate(self.heap.isolate()));
            if is_heap_object(value) {
                let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(value);
                let target_worklist = MarkingHelper::should_mark_object(self.heap, obj);
                if !target_worklist.to_bool() {
                    return;
                }
                self.mark_object(host, obj, *target_worklist.value());
            }
        }
    }

    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        self.concrete_visitor().cast::<FullMarkingVisitorBase<ConcreteVisitor>>().mark_pointer_table_entry(host, slot);
    }

    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        // DCHECK(!Is<InstructionStream>(host));
        let jdt = self.heap.isolate().js_dispatch_table();
        if jdt.is_marked(handle) {
            return;
        }
        jdt.mark(handle);
        // The code objects referenced from a dispatch table entry are treated as weak
        // references for the purpose of bytecode/baseline flushing, so they are not
        // marked here. See also visit_js_function below.
    }

    pub unsafe fn visit_js_dispatch_table_entry_instruction_stream(
        &self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        let jdt = self.heap.isolate().js_dispatch_table();
        if jdt.is_marked(handle) {
            return;
        }
        let code = unchecked_cast_union_2::<_, Tagged<Code>>(host.raw_code(ACQUIRE_LOAD));
        if code.is_weak_object_in_optimized_code_js_dispatch_handle(handle) {
            self.local_weak_objects
                .weak_dispatch_handles_in_code_local
                .push(DispatchHandleAndCode { dispatch_handle: handle, code });
            return;
        }
        jdt.mark(handle);
    }

    // ===========================================================================
    // Object participating in bytecode flushing =================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_js_function(
        &self,
        map: Tagged<Map>,
        js_function: Tagged<JSFunction>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        HeapVisitor<ConcreteVisitor>: VisitJsFunction,
    {
        if self.should_flush_baseline_code(js_function) {
            // DCHECK(is_baseline_code_flushing_enabled(code_flush_mode));
            return <HeapVisitor<ConcreteVisitor> as VisitJsFunction>::visit_js_function(
                self,
                map,
                js_function,
                maybe_object_size,
            );
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = js_function.dispatch_handle();
        if !eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            // See `ProcessStrongHeapObject()` for synchronization details.
            let mut code = self.heap.isolate().js_dispatch_table().get_code(handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::should_mark_object(self.heap, code.base);
            if target_worklist.to_bool() {
                // DCHECK(IsCode(code));
                self.mark_object(js_function.base, code.base, *target_worklist.value());
            }
        }
        // TODO(mythria): Consider updating the check for should_flush_baseline_code to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if is_byte_code_flushing_enabled(self.code_flush_mode) {
            // At this point the JSFunction is fully initialized which is guaranteed by
            // the marking protocol. However, due to deserialization we may observe
            // fields still as `Smi::uninitialized_deserialization_value()` which is not
            // a valid bailout condition for the `trusted_cast()`.

            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = TaggedObject::from_tagged_impl(
                js_function.shared_function_info.acquire_load::<Tagged<SharedFunctionInfo>>().base.base,
            );
            let mut sfi = <Tagged<SharedFunctionInfo>>::new();
            // DCHECK_EQ(maybe_sfi, Tagged<Smi>(Smi::uninitialized_deserialization_value()));
            if !try_cast::<
                SharedFunctionInfo,
                Object,
                _,
                _,
                CastTraitsImpl<SharedFunctionInfo>,
                CastTraitsSharedFunctionInfo,
                (),
                _,
                CastTraitsSharedFunctionInfo,
                (),
                _,
                _,
                _,
                _,
            >(maybe_sfi, sfi.p())
            {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code =
                js_function.raw_code_with_tag(IsolateForSandbox::from_isolate(self.heap.isolate()), ACQUIRE_LOAD);
            let mut code = <Tagged<Code>>::new();
            // DCHECK_EQ(maybe_code, Tagged<Smi>(Smi::uninitialized_deserialization_value()));
            if !try_cast_tagged_union::<Code, _, _, _, CastTraitsCode, _>(maybe_code, code.p()) {}
            if !sfi.base.is_null()
                && !code.base.is_null()
                && js_function.needs_reset_due_to_flushed_bytecode_with_sfi(self.heap.isolate(), sfi, code)
            {
                self.local_weak_objects.flushed_js_functions_local.push(js_function);
            }
        }
        <HeapVisitor<ConcreteVisitor> as VisitJsFunction>::visit_js_function(self, map, js_function, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn visit_shared_function_info(
        &self,
        map: Tagged<Map>,
        shared_info: Tagged<SharedFunctionInfo>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        Self: ProcessStrongHeapObject
            + ProcessWeakHeapObject
            + ProcessStrongHeapObjectInstructionStreamSlot<TrustedSpaceCompressionScheme, ProtectedPointerSlot>,
        HeapVisitor<ConcreteVisitor>: VisitSharedFunctionInfo,
    {
        let can_flush_bytecode = self.has_bytecode_array_for_flushing(shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !self.should_keep_ages_unchanged {
            self.make_older(shared_info);
        }
        if !can_flush_bytecode || !self.should_flush_code(shared_info) {
            // If the SharedFunctionInfo doesn't have old bytecode visit the function
            // data strongly.

            self.visit_trusted_pointer(
                shared_info.base,
                shared_info.raw_trusted_pointer_field(
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                    SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
                ),
                TrustedPointerMode::Strong,
            );
            self.visit_pointer(
                shared_info.base,
                shared_info.raw_field(offset_of!(SharedFunctionInfo, untrusted_function_data) as i32),
            );
        } else if !is_byte_code_flushing_enabled(self.code_flush_mode) {
            // If bytecode flushing is disabled but baseline code flushing is enabled
            // then we have to visit the bytecode but not the baseline code.
            // DCHECK(is_baseline_code_flushing_enabled(code_flush_mode));
            let baseline_code = shared_info.baseline_code(ACQUIRE_LOAD);
            // Visit the bytecode hanging off baseline code.
            self.visit_protected_pointer(
                Tagged::from_tagged(baseline_code),
                baseline_code.raw_protected_pointer_field(Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32),
            );
            self.local_weak_objects.code_flushing_candidates_local.push(shared_info);
        } else {
            // In other cases, record as a flushing candidate since we have old
            // bytecode.
            self.local_weak_objects.code_flushing_candidates_local.push(shared_info);
        }
        <HeapVisitor<ConcreteVisitor> as VisitSharedFunctionInfo>::visit_shared_function_info(
            self,
            map,
            shared_info,
            maybe_object_size,
        )
    }

    pub unsafe fn has_bytecode_array_for_flushing(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        if HeapLayout::in_read_only_space(sfi.base) {
            return false;
        }
        if is_flushing_disabled(self.code_flush_mode) {
            return false;
        }
        // TODO(rmcilroy): Enable bytecode flushing for resumable functions.
        if is_resumable_function(sfi.kind()) || !sfi.allows_lazy_compilation() {
            return false;
        }
        // Get a snapshot of the function data field if it is discardable. Note, this
        // is done this way since this function can be called by the concurrent
        // marker.
        let mut data = TaggedUnionInterpreterData::new();
        if !sfi.can_discard_compiled(data.p()) {
            return false;
        }
        if is_union_tagged::<Code, _, _, CastTraitsCode, _>(data) {
            let baseline_code = trusted_cast::<
                Code,
                Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>,
                _,
                Tagged<Code>,
            >(data);
            // DCHECK_EQ(baseline_code->kind(), CodeKind::BASELINE);
            // If baseline code flushing isn't enabled and we have baseline data on SFI
            // we cannot flush baseline / bytecode.
            if !is_baseline_code_flushing_enabled(self.code_flush_mode) {
                return false;
            }
            data.assign::<Union<BytecodeArray, InterpreterData>, _>(baseline_code.bytecode_or_interpreter_data());
        } else if !is_byte_code_flushing_enabled(self.code_flush_mode) {
            // If bytecode flushing isn't enabled and there is no baseline code there is
            // nothing to flush.
            return false;
        }
        // TODO(leszeks): Support flushing of InterpreterData.
        is_bytecode_array_heap_object(data.base)
    }

    /// Methods needed for supporting code flushing.
    pub unsafe fn should_flush_code(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        // This method is used both for flushing bytecode and baseline code.
        // During last resort GCs and stress testing we consider all code old.
        self.is_old(sfi) || is_force_flushing_enabled(self.code_flush_mode)
    }

    pub unsafe fn is_old(&self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        sfi.age() as i32 >= V8_FLAGS.bytecode_old_time.to_value()
    }

    pub unsafe fn make_older(&self, sfi: Tagged<SharedFunctionInfo>) {
        if self.code_flushing_increase == 0 {
            return;
        }
        let mut current_age: u16 = 0;
        let mut updated_age: u16 = 0;
        loop {
            current_age = sfi.age();
            // When the age is 0, it was reset by the function prologue in
            // Ignition/Sparkplug. But that might have been some time after the last
            // full GC. So in this case we don't increment the value like we normally
            // would but just set the age to 1. All non-0 values can be incremented as
            // expected (we add the number of seconds since the last GC) as they were
            // definitely last executed before the last full GC.
            updated_age =
                if current_age == 0 { 1i32 } else { saturate_add(current_age, self.code_flushing_increase) as i32 }
                    as u16;
            if sfi.compare_exchange_age(current_age, updated_age) == current_age {
                break;
            }
        }
    }

    pub unsafe fn should_flush_baseline_code(&self, js_function: Tagged<JSFunction>) -> bool {
        if !is_baseline_code_flushing_enabled(self.code_flush_mode) {
            return false;
        }
        // Do a raw read for shared and code fields here since this function may be
        // called on a concurrent thread. JSFunction itself should be fully
        // initialized here but the SharedFunctionInfo, InstructionStream objects may
        // not be initialized. We read using acquire loads to defend against that.
        let maybe_shared =
            <TaggedField<Object>>::acquire_load(js_function.base, offset_of!(JSFunction, shared_function_info) as i32);
        if !is_shared_function_info(maybe_shared) {
            return false;
        }
        // See crbug.com/v8/11972 for more details on acquire / release semantics for
        // code field. We don't use release stores when copying code pointers from
        // SFI / FV to JSFunction but it is safe in practice.
        let maybe_code =
            js_function.raw_code_with_tag(IsolateForSandbox::from_isolate(self.heap.isolate()), ACQUIRE_LOAD).base;
        if !is_code(maybe_code) {
            return false;
        }
        let code = trusted_cast::<Code, Object, _, Tagged<Code>>(maybe_code);
        if !matches!(code.kind(), CodeKind::BASELINE) {
            return false;
        }
        let shared = cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(maybe_shared);
        self.has_bytecode_array_for_flushing(shared) && self.should_flush_code(shared)
    }

    // ===========================================================================
    // Fixed arrays that need incremental processing =============================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_fixed_array_with_progress_tracker(
        &self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        progress_tracker: Ptr<MarkingProgressTracker>,
    ) -> usize
    where
        Self: ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // DCHECK(concrete_visitor()->marking_state()->is_marked(object));
        let size = FixedArrayBodyDescriptor::size_of(map, object.base) as usize;
        let chunk = progress_tracker.get_next_chunk_to_mark();
        let total_chunks = progress_tracker.total_number_of_chunks();
        let start: usize;
        let end: usize;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::should_mark_object(self.heap, object.base);
            if target_worklist.to_bool() {
                // DCHECK_EQ(target_worklist.value(), MarkingHelper::WorklistTarget::Regular);
                let scheduled_chunks = total_chunks.min(MAX_QUEUED_WORKLIST_ITEMS);
                // DCHECK_GT(scheduled_chunks, 0);
                for _ in 1..scheduled_chunks {
                    self.local_marking_worklists.push(object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    self.local_marking_worklists.share_work();
                }
            }
            self.concrete_visitor()
                .cast::<HeapVisitor<ConcreteVisitor>>()
                .visit_map_pointer_if_needed::<{ VisitorId::VisitFixedArray as u32 }>(object.base);
            start = SuffixRangeBodyDescriptor::<8>::START_OFFSET as usize;
            end = size.min(MarkingProgressTracker::CHUNK_SIZE);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::CHUNK_SIZE);
            end = size.min(start.wrapping_add(MarkingProgressTracker::CHUNK_SIZE));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(MAX_QUEUED_WORKLIST_ITEMS) < total_chunks {
            let target_worklist = MarkingHelper::should_mark_object(self.heap, object.base);
            if target_worklist.to_bool() {
                self.local_marking_worklists.push(object.base);
                self.local_marking_worklists.share_work();
            }
        }
        if start < end {
            self.visit_pointers(
                object.base,
                cast::<HeapObject, FixedArray, _, TaggedHeapObject>(object).raw_field(start as i32),
                cast::<HeapObject, FixedArray, _, TaggedHeapObject>(object).raw_field(end as i32),
            );
        }
        end.wrapping_sub(start)
    }

    // ===========================================================================
    // Custom weakness in descriptor arrays and transition arrays ================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_descriptor_array(
        &self,
        map: Tagged<Map>,
        array: Tagged<DescriptorArray>,
        p3: MaybeObjectSize,
    ) -> usize
    where
        Self: ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        self.visit_map_pointer_if_needed::<{ VisitorId::VisitDescriptorArray as u32 }>(array.base);
        let size = DescriptorArrayBodyDescriptor::size_of(map, array.base);
        self.visit_pointers(array.base, array.get_first_pointer_slot(), array.get_descriptor_slot(0));
        self.visit_pointers_compressed_maybe_object_slot(
            array.base,
            CompressedMaybeObjectSlot::from_slot_base(array.get_descriptor_slot(0).base),
            CompressedMaybeObjectSlot::from_slot_base(
                array.get_descriptor_slot(array.number_of_all_descriptors() as i32).base,
            ),
        );
        size as usize
    }
}

impl MarkingVisitorBase<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn new(
        local_marking_worklists: Ptr<MarkingWorklistsLocal>,
        local_weak_objects: Ptr<WeakObjectsLocal>,
        heap: Ptr<Heap>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<ConcurrentMarkingVisitor>::from_concurrent_marking_visitor(heap.isolate()),
            local_marking_worklists,
            local_weak_objects,
            key_to_values: Ptr::null(),
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
            external_pointer_table: heap.isolate().external_pointer_table(),
            shared_external_pointer_table: heap.isolate().shared_external_pointer_table(),
            shared_external_pointer_space: heap.isolate().shared_external_pointer_space(),
            cpp_heap_pointer_table: heap.isolate().cpp_heap_pointer_table(),
            trusted_pointer_table: heap.isolate().trusted_pointer_table(),
            shared_trusted_pointer_table: heap.isolate().shared_trusted_pointer_table(),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE));
        this
    }

    pub unsafe fn process_strong_heap_object_compressed_heap_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
    }

    pub unsafe fn process_strong_heap_object_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
    }

    pub unsafe fn process_strong_heap_object_protected_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.base.base.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot(host, slot, heap_object);
    }

    /// method template arguments
    pub unsafe fn process_weak_heap_object_compressed_heap_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if self.concrete_visitor().marking_state().is_marked(heap_object) {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            if Self::is_trivial_weak_reference_value(host, heap_object) {
                self.local_weak_objects
                    .weak_references_trivial_local
                    .push(HeapObjectAndSlot { heap_object: host, slot });
            } else {
                self.local_weak_objects
                    .weak_references_non_trivial_local
                    .push(HeapObjectAndSlot { heap_object: host, slot });
            }
        }
    }

    pub unsafe fn process_weak_heap_object_protected_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if self.concrete_visitor().marking_state().is_marked(heap_object) {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            self.concrete_visitor().record_slot(host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            self.local_weak_objects
                .weak_references_trusted_local
                .push(TrustedObjectAndSlot { heap_object: host, slot });
        }
    }

    #[inline(always)]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // DCHECK(RelocInfo::is_embedded_object_mode(rinfo->rmode()));
        let object = rinfo.target_object();
        let target_worklist = MarkingHelper::should_mark_object(self.heap, object);
        if !target_worklist.to_bool() {
            return;
        }
        if !self.concrete_visitor().marking_state().is_marked(object) {
            let code = unchecked_cast_union_2::<_, Tagged<Code>>(host.raw_code(ACQUIRE_LOAD));
            if code.is_weak_object(object) {
                self.local_weak_objects
                    .weak_objects_in_code_local
                    .push(HeapObjectAndCode { heap_object: object, code });
            } else {
                self.mark_object(host.base, object, *target_worklist.value());
            }
        }
        self.concrete_visitor().record_reloc_slot(host, rinfo, object);
    }

    #[inline(always)]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // DCHECK(RelocInfo::is_code_target_mode(rinfo->rmode()));
        let target = InstructionStream::from_target_address(rinfo.target_address());
        let target_worklist = MarkingHelper::should_mark_object(self.heap, target.base);
        if !target_worklist.to_bool() {
            return;
        }
        self.mark_object(host.base, target.base, *target_worklist.value());
        self.concrete_visitor().record_reloc_slot(host, rinfo, target.base);
    }

    #[inline(always)]
    pub unsafe fn visit_js_global_proxy(
        &self,
        map: Tagged<Map>,
        object: Tagged<JSGlobalProxy>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        self.heap.tracer().increment_js_global_proxy_count();
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_js_global_proxy_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            self,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_fixed_array(
        &self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker =
            MutablePage::from_heap_object(self.heap.isolate(), object.base).marking_progress_tracker();
        if self.concrete_visitor().can_update_values_in_heap() && progress_tracker.is_enabled() {
            self.visit_fixed_array_with_progress_tracker(map, object, progress_tracker)
        } else {
            HeapVisitor::<ConcurrentMarkingVisitor>::visit_fixed_array_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
                self,
                map,
                object,
                maybe_object_size,
            )
        }
    }

    // ===========================================================================
    // Weak JavaScript objects ===================================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        &self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        self.local_weak_objects.ephemeron_hash_tables_local.push(table);
        let use_key_to_values = !self.key_to_values.is_null();
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let key_slot = table.raw_field_of_element_at(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                        { ENTRY_SIZE },
                        { ELEMENTS_START_INDEX },
                    >(i) as u32,
                );
                let key = cast::<HeapObject, Object, _, TaggedHeapObject>(
                    table.key_at_with_tag::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(i, RELAXED_LOAD),
                );
                self.concrete_visitor()
                    .record_slot::<_, { RecordYoungSlot::Yes as u8 }, true>(table.base, key_slot, key);
                let value_slot = table.raw_field_of_element_at(ObjectHashTableBase::<
                    EphemeronHashTable,
                    EphemeronHashTableShape,
                >::entry_to_value_index(i) as u32);
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::process_ephemeron.
                // DCHECK(!HeapLayout::in_writable_shared_space(key));
                if MarkingHelper::is_marked_or_always_live_marking_state(
                    self.heap,
                    self.concrete_visitor().marking_state(),
                    key,
                ) {
                    self.visit_pointer(table.base, value_slot);
                } else {
                    let value_obj = table.value_at(i);
                    if is_heap_object(value_obj) {
                        let value = cast::<HeapObject, Object, _, TaggedHeapObject>(value_obj);
                        self.concrete_visitor()
                            .record_slot::<_, { RecordYoungSlot::No as u8 }, false>(table.base, value_slot, value);
                        let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if self.concrete_visitor().marking_state().is_unmarked(value) {
                            if !use_key_to_values {
                                self.local_weak_objects.next_ephemerons_local.push(Ephemeron { key, value });
                            } else {
                                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_3::<
                                    TaggedHeapObject,
                                    RawHashSetIteratorHeapObject,
                                >(&*self.key_to_values, key.p())
                                .first;
                                it.arrow().second.push_back(value);
                            }
                        }
                    }
                }
            }
            begin.inc();
        }
        *Ptr::to(&mut table.safe_size_from_map(map)).value_move() as usize
    }

    #[inline(always)]
    pub unsafe fn visit_js_weak_ref(
        &self,
        map: Tagged<Map>,
        weak_ref: Tagged<JSWeakRef>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if is_heap_object_heap_object(weak_ref.target().base) {
            let target =
                cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(weak_ref.target());
            if MarkingHelper::is_marked_or_always_live_marking_state(
                self.heap,
                self.concrete_visitor().marking_state(),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the visit_js_weak_ref above
                // didn't visit it.
                let slot = CompressedObjectSlot::from_tagged_impl(weak_ref.target.p().cast());
                self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_ref.base,
                    slot,
                    target,
                );
            } else {
                // JSWeakRef points to a potentially dead object. We have to process them
                // when we know the liveness of the whole transitive closure.
                self.local_weak_objects.js_weak_refs_local.push(weak_ref);
            }
        }
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_js_weak_ref_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            self,
            map,
            weak_ref,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_weak_cell(
        &self,
        map: Tagged<Map>,
        weak_cell: Tagged<WeakCell>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = weak_cell.relaxed_target();
        let unregister_token = weak_cell.relaxed_unregister_token();
        if MarkingHelper::is_marked_or_always_live_marking_state(
            self.heap,
            self.concrete_visitor().marking_state(),
            target,
        ) && MarkingHelper::is_marked_or_always_live_marking_state(
            self.heap,
            self.concrete_visitor().marking_state(),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::from_tagged_impl(weak_cell.target.p().cast());
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::from_tagged_impl(weak_cell.unregister_token.p().cast());
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                weak_cell.base,
                slot,
                unregister_token,
            );
        } else {
            // WeakCell points to a potentially dead object or a dead unregister
            // token. We have to process them when we know the liveness of the whole
            // transitive closure.
            self.local_weak_objects.weak_cells_local.push(weak_cell);
        }
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_weak_cell_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            self,
            map,
            weak_cell,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_map(
        &self,
        meta_map: Tagged<Map>,
        map: Tagged<Map>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_map_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            self,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_transition_array(
        &self,
        map: Tagged<Map>,
        array: Tagged<TransitionArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        self.local_weak_objects.transition_arrays_local.push(array);
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_transition_array_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            self,
            map,
            array,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn new(
        local_marking_worklists: Ptr<MarkingWorklistsLocal>,
        local_weak_objects: Ptr<WeakObjectsLocal>,
        heap: Ptr<Heap>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<MainMarkingVisitor>::from_main_marking_visitor(heap.isolate()),
            local_marking_worklists,
            local_weak_objects,
            key_to_values: Ptr::null(),
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
            external_pointer_table: heap.isolate().external_pointer_table(),
            shared_external_pointer_table: heap.isolate().shared_external_pointer_table(),
            shared_external_pointer_space: heap.isolate().shared_external_pointer_space(),
            cpp_heap_pointer_table: heap.isolate().cpp_heap_pointer_table(),
            trusted_pointer_table: heap.isolate().trusted_pointer_table(),
            shared_trusted_pointer_table: heap.isolate().shared_trusted_pointer_table(),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn set_key_to_values(&self, key_to_values: Ptr<FlatHashMapHeapObject>) {
        // DCHECK_NULL(key_to_values);
        self.m().key_to_values = key_to_values;
    }

    pub unsafe fn process_strong_heap_object_compressed_heap_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
    }

    pub unsafe fn process_strong_heap_object_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
    }

    pub unsafe fn process_strong_heap_object_protected_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.base.base.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot(host, slot, heap_object);
    }

    pub unsafe fn process_weak_heap_object_compressed_heap_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if self.concrete_visitor().marking_state().is_marked(heap_object) {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            if Self::is_trivial_weak_reference_value(host, heap_object) {
                self.local_weak_objects
                    .weak_references_trivial_local
                    .push(HeapObjectAndSlot { heap_object: host, slot });
            } else {
                self.local_weak_objects
                    .weak_references_non_trivial_local
                    .push(HeapObjectAndSlot { heap_object: host, slot });
            }
        }
    }

    pub unsafe fn process_weak_heap_object_protected_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) {
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if self.concrete_visitor().marking_state().is_marked(heap_object) {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            self.concrete_visitor().record_slot(host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            self.local_weak_objects
                .weak_references_trusted_local
                .push(TrustedObjectAndSlot { heap_object: host, slot });
        }
    }

    #[inline(always)]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // DCHECK(RelocInfo::is_embedded_object_mode(rinfo->rmode()));
        let object = rinfo.target_object();
        let target_worklist = MarkingHelper::should_mark_object(self.heap, object);
        if !target_worklist.to_bool() {
            return;
        }
        if !self.concrete_visitor().marking_state().is_marked(object) {
            let code = unchecked_cast_union_2::<_, Tagged<Code>>(host.raw_code(ACQUIRE_LOAD));
            if code.is_weak_object(object) {
                self.local_weak_objects
                    .weak_objects_in_code_local
                    .push(HeapObjectAndCode { heap_object: object, code });
            } else {
                self.mark_object(host.base, object, *target_worklist.value());
            }
        }
        self.concrete_visitor().record_reloc_slot(host, rinfo, object);
    }

    #[inline(always)]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // DCHECK(RelocInfo::is_code_target_mode(rinfo->rmode()));
        let target = InstructionStream::from_target_address(rinfo.target_address());
        let target_worklist = MarkingHelper::should_mark_object(self.heap, target.base);
        if !target_worklist.to_bool() {
            return;
        }
        self.mark_object(host.base, target.base, *target_worklist.value());
        self.concrete_visitor().record_reloc_slot(host, rinfo, target.base);
    }

    #[inline(always)]
    pub unsafe fn visit_js_global_proxy(
        &self,
        map: Tagged<Map>,
        object: Tagged<JSGlobalProxy>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        self.heap.tracer().increment_js_global_proxy_count();
        HeapVisitor::<MainMarkingVisitor>::visit_js_global_proxy_3::<HeapVisitor<MainMarkingVisitor>>(
            self,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_fixed_array(
        &self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker =
            MutablePage::from_heap_object(self.heap.isolate(), object.base).marking_progress_tracker();
        if self.concrete_visitor().can_update_values_in_heap() && progress_tracker.is_enabled() {
            self.visit_fixed_array_with_progress_tracker(map, object, progress_tracker)
        } else {
            HeapVisitor::<MainMarkingVisitor>::visit_fixed_array_3::<HeapVisitor<MainMarkingVisitor>>(
                self,
                map,
                object,
                maybe_object_size,
            )
        }
    }

    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        &self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize {
        self.local_weak_objects.ephemeron_hash_tables_local.push(table);
        let use_key_to_values = !self.key_to_values.is_null();
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let key_slot = table.raw_field_of_element_at(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                        { ENTRY_SIZE },
                        { ELEMENTS_START_INDEX },
                    >(i) as u32,
                );
                let key = cast::<HeapObject, Object, _, TaggedHeapObject>(
                    table.key_at_with_tag::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(i, RELAXED_LOAD),
                );
                self.concrete_visitor()
                    .record_slot::<_, { RecordYoungSlot::Yes as u8 }, true>(table.base, key_slot, key);
                let value_slot = table.raw_field_of_element_at(ObjectHashTableBase::<
                    EphemeronHashTable,
                    EphemeronHashTableShape,
                >::entry_to_value_index(i) as u32);
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::process_ephemeron.
                // DCHECK(!HeapLayout::in_writable_shared_space(key));
                if MarkingHelper::is_marked_or_always_live_marking_state(
                    self.heap,
                    self.concrete_visitor().marking_state(),
                    key,
                ) {
                    self.visit_pointer(table.base, value_slot);
                } else {
                    let value_obj = table.value_at(i);
                    if is_heap_object(value_obj) {
                        let value = cast::<HeapObject, Object, _, TaggedHeapObject>(value_obj);
                        self.concrete_visitor()
                            .record_slot::<_, { RecordYoungSlot::No as u8 }, false>(table.base, value_slot, value);
                        let target_worklist = MarkingHelper::should_mark_object(self.heap, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if self.concrete_visitor().marking_state().is_unmarked(value) {
                            if !use_key_to_values {
                                self.local_weak_objects.next_ephemerons_local.push(Ephemeron { key, value });
                            } else {
                                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_3::<
                                    TaggedHeapObject,
                                    RawHashSetIteratorHeapObject,
                                >(&*self.key_to_values, key.p())
                                .first;
                                it.arrow().second.push_back(value);
                            }
                        }
                    }
                }
            }
            begin.inc();
        }
        *Ptr::to(&mut table.safe_size_from_map(map)).value_move() as usize
    }

    #[inline(always)]
    pub unsafe fn visit_js_weak_ref(
        &self,
        map: Tagged<Map>,
        weak_ref: Tagged<JSWeakRef>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if is_heap_object_heap_object(weak_ref.target().base) {
            let target =
                cast::<HeapObject, Union3<Symbol, JSReceiver, Undefined>, _, TaggedHeapObject>(weak_ref.target());
            if MarkingHelper::is_marked_or_always_live_marking_state(
                self.heap,
                self.concrete_visitor().marking_state(),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the visit_js_weak_ref above
                // didn't visit it.
                let slot = CompressedObjectSlot::from_tagged_impl(weak_ref.target.p().cast());
                self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                    weak_ref.base,
                    slot,
                    target,
                );
            } else {
                // JSWeakRef points to a potentially dead object. We have to process them
                // when we know the liveness of the whole transitive closure.
                self.local_weak_objects.js_weak_refs_local.push(weak_ref);
            }
        }
        HeapVisitor::<MainMarkingVisitor>::visit_js_weak_ref_3::<HeapVisitor<MainMarkingVisitor>>(
            self,
            map,
            weak_ref,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_weak_cell(
        &self,
        map: Tagged<Map>,
        weak_cell: Tagged<WeakCell>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = weak_cell.relaxed_target();
        let unregister_token = weak_cell.relaxed_unregister_token();
        if MarkingHelper::is_marked_or_always_live_marking_state(
            self.heap,
            self.concrete_visitor().marking_state(),
            target,
        ) && MarkingHelper::is_marked_or_always_live_marking_state(
            self.heap,
            self.concrete_visitor().marking_state(),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::from_tagged_impl(weak_cell.target.p().cast());
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::from_tagged_impl(weak_cell.unregister_token.p().cast());
            self.concrete_visitor().record_slot::<_, { RecordYoungSlot::No as u8 }, false>(
                weak_cell.base,
                slot,
                unregister_token,
            );
        } else {
            // WeakCell points to a potentially dead object or a dead unregister
            // token. We have to process them when we know the liveness of the whole
            // transitive closure.
            self.local_weak_objects.weak_cells_local.push(weak_cell);
        }
        HeapVisitor::<MainMarkingVisitor>::visit_weak_cell_3::<HeapVisitor<MainMarkingVisitor>>(
            self,
            map,
            weak_cell,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_map(
        &self,
        meta_map: Tagged<Map>,
        map: Tagged<Map>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<MainMarkingVisitor>::visit_map_3::<HeapVisitor<MainMarkingVisitor>>(
            self,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_transition_array(
        &self,
        map: Tagged<Map>,
        array: Tagged<TransitionArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        self.local_weak_objects.transition_arrays_local.push(array);
        HeapVisitor::<MainMarkingVisitor>::visit_transition_array_3::<HeapVisitor<MainMarkingVisitor>>(
            self,
            map,
            array,
            maybe_object_size,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBaseVtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>),
    pub visit_pointers: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize),
    pub _of: PhantomData<ConcreteVisitor>,
}

pub static MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBaseVtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingVisitorBaseVtable::<ConcurrentMarkingVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
        visit_embedded_pointer: |p0, p1, p2| unsafe { (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2)) },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            (*p0).visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        _of: PhantomData,
    },
},));

pub static MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBaseVtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingVisitorBaseVtable::<MainMarkingVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_custom_weak_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointer: |p0, p1, p2| unsafe { (*p0).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2)) },
        visit_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
        visit_embedded_pointer: |p0, p1, p2| unsafe { (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2)) },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            (*p0).visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        _of: PhantomData,
    },
},));

pub trait ProcessStrongHeapObjectCompressedObjectSlot: Sized {
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

/// This is the common base class for main and concurrent full marking visitors.
/// Derived class are expected to provide the same methods as for
/// MarkingVisitorBase except for those defined in this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase<ConcreteVisitor> {
    pub base: MarkingVisitorBase<ConcreteVisitor>,
    pub marking_state: Ptr<MarkingState>,
    pub _of: PhantomData<ConcreteVisitor>,
}

rt::derives!([ConcreteVisitor: Copy] FullMarkingVisitorBase<ConcreteVisitor>, base: MarkingVisitorBase<ConcreteVisitor>);

impl<ConcreteVisitor: Copy> FullMarkingVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorBase::<ConcreteVisitor>::destroy(self); }

    #[inline]
    pub unsafe fn can_update_values_in_heap(&self) -> bool { true }

    #[inline]
    pub unsafe fn marking_state(&self) -> Ptr<MarkingState> { self.marking_state }

    pub unsafe fn mark_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let tag_range = slot.tag_range();
        let handle = slot.relaxed_load_handle();
        // We must not see an uninitialized 'self' indirect pointer as we might
        // otherwise fail to mark the table entry as alive.
        // DCHECK_NE(handle, NULL_TRUSTED_POINTER_HANDLE);
        let use_shared_table = is_shared_trusted_pointer_type(tag_range);
        // DCHECK_EQ(use_shared_table, HeapLayout::in_writable_shared_space(host));
        let table: Ptr<TrustedPointerTable> =
            if use_shared_table { self.shared_trusted_pointer_table } else { self.trusted_pointer_table };
        let space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>> = if use_shared_table {
            self.heap.isolate().shared_trusted_pointer_space()
        } else {
            self.heap.trusted_pointer_space()
        };
        table.mark(space, handle);
    }
}

impl FullMarkingVisitorBase<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn construct(
        &self,
        local_marking_worklists: Ptr<MarkingWorklistsLocal>,
        local_weak_objects: Ptr<WeakObjectsLocal>,
        heap: Ptr<Heap>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *self.p().cast::<MarkingVisitorBase<ConcurrentMarkingVisitor>>().m() =
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::new(
                local_marking_worklists,
                local_weak_objects,
                heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                code_flushing_increase,
            );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FULL_MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE));
        self.m().marking_state = heap.marking_state();
    }
}

impl FullMarkingVisitorBase<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn construct(
        &self,
        local_marking_worklists: Ptr<MarkingWorklistsLocal>,
        local_weak_objects: Ptr<WeakObjectsLocal>,
        heap: Ptr<Heap>,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *self.p().cast::<MarkingVisitorBase<MainMarkingVisitor>>().m() = MarkingVisitorBase::<MainMarkingVisitor>::new(
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FULL_MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE));
        self.m().marking_state = heap.marking_state();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBaseVtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>),
    pub visit_pointers: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub visit_trusted_pointer_table_entry:
        unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize),
    pub _of: PhantomData<ConcreteVisitor>,
}

pub static FULL_MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBaseVtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FullMarkingVisitorBaseVtable::<ConcurrentMarkingVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_pointers_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_external_pointer(rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>).visit_map_pointer(rt::same_bytes(p1))
        },
        _of: PhantomData,
    },
},));

pub static FULL_MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBaseVtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FullMarkingVisitorBaseVtable::<MainMarkingVisitor> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_pointers_compressed_maybe_object_slot(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_external_pointer(rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_trusted_pointer(
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>).visit_map_pointer(rt::same_bytes(p1))
        },
        _of: PhantomData,
    },
},));

impl MarkingVisitorBase<ConcurrentMarkingVisitor> {
    pub unsafe fn process_strong_heap_object<T: Copy>(
        &self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot(host, slot, heap_object);
    }
}

impl MarkingVisitorBase<MainMarkingVisitor> {
    pub unsafe fn process_strong_heap_object<T: Copy>(
        &self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        heap_object: TaggedHeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::initialization_memory_fence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::should_mark_object()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::from_heap_object_heap_object(heap_object).is_marking() && is_free_space_or_filler(heap_object)
        {
            self.heap.isolate().push_params_and_die(
                c"marking non-marking free space or filler".p(),
                Ptr::new(host.map().base.base.ptr() as *mut rt::c_void),
                Ptr::new(host.arrow().address() as *mut rt::c_void),
                Ptr::new(slot.address() as *mut rt::c_void),
                Ptr::new(BasePage::from_heap_object_isolate(self.heap.isolate(), heap_object).owner().identity()
                    as usize as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
            );
        }
        self.mark_object(host, heap_object, *target_worklist.value());
        self.concrete_visitor().record_slot(host, slot, heap_object);
    }
}

rt::forward!(MarkingVisitorBase<ConcurrentMarkingVisitor> as ProcessStrongHeapObject: process_strong_heap_object(&self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_compressed_heap_object_slot);
rt::forward!(MarkingVisitorBase<ConcurrentMarkingVisitor> as ProcessStrongHeapObjectCompressedObjectSlot: process_strong_heap_object(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_compressed_object_slot);
rt::forward!(MarkingVisitorBase<ConcurrentMarkingVisitor> as ProcessStrongHeapObjectProtectedMaybeObjectSlot: process_strong_heap_object(&self, host: TaggedHeapObject, slot: ProtectedMaybeObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_protected_maybe_object_slot);

impl<T: Copy> ProcessStrongHeapObjectInstructionStreamSlot<T, OffHeapCompressedObjectSlot<T>>
    for MarkingVisitorBase<ConcurrentMarkingVisitor>
{
    #[inline(always)]
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        heap_object: TaggedHeapObject,
    ) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::process_strong_heap_object::<T>(self, host, slot, heap_object)
    }
}

rt::forward!(MarkingVisitorBase<MainMarkingVisitor> as ProcessStrongHeapObject: process_strong_heap_object(&self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_compressed_heap_object_slot);
rt::forward!(MarkingVisitorBase<MainMarkingVisitor> as ProcessStrongHeapObjectCompressedObjectSlot: process_strong_heap_object(&self, host: TaggedHeapObject, slot: CompressedObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_compressed_object_slot);
rt::forward!(MarkingVisitorBase<MainMarkingVisitor> as ProcessStrongHeapObjectProtectedMaybeObjectSlot: process_strong_heap_object(&self, host: TaggedHeapObject, slot: ProtectedMaybeObjectSlot, heap_object: TaggedHeapObject) = Self::process_strong_heap_object_protected_maybe_object_slot);

impl<T: Copy> ProcessStrongHeapObjectInstructionStreamSlot<T, OffHeapCompressedObjectSlot<T>>
    for MarkingVisitorBase<MainMarkingVisitor>
{
    #[inline(always)]
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        heap_object: TaggedHeapObject,
    ) {
        MarkingVisitorBase::<MainMarkingVisitor>::process_strong_heap_object::<T>(self, host, slot, heap_object)
    }
}

rt::forward!(MarkingVisitorBase<ConcurrentMarkingVisitor> as ProcessWeakHeapObject: process_weak_heap_object(&self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, heap_object: TaggedHeapObject) = Self::process_weak_heap_object_compressed_heap_object_slot);
rt::forward!(MarkingVisitorBase<ConcurrentMarkingVisitor> as ProcessWeakHeapObjectProtectedMaybeObjectSlot: process_weak_heap_object(&self, host: TaggedHeapObject, slot: ProtectedMaybeObjectSlot, heap_object: TaggedHeapObject) = Self::process_weak_heap_object_protected_maybe_object_slot);
rt::forward!(MarkingVisitorBase<MainMarkingVisitor> as ProcessWeakHeapObject: process_weak_heap_object(&self, host: TaggedHeapObject, slot: CompressedHeapObjectSlot, heap_object: TaggedHeapObject) = Self::process_weak_heap_object_compressed_heap_object_slot);
rt::forward!(MarkingVisitorBase<MainMarkingVisitor> as ProcessWeakHeapObjectProtectedMaybeObjectSlot: process_weak_heap_object(&self, host: TaggedHeapObject, slot: ProtectedMaybeObjectSlot, heap_object: TaggedHeapObject) = Self::process_weak_heap_object_protected_maybe_object_slot);

pub trait ProcessStrongHeapObject: Sized {
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

pub trait ProcessStrongHeapObjectProtectedMaybeObjectSlot: Sized {
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

pub trait ProcessWeakHeapObject: Sized {
    unsafe fn process_weak_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

pub trait ProcessWeakHeapObjectProtectedMaybeObjectSlot: Sized {
    unsafe fn process_weak_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

pub trait ProcessStrongHeapObjectInstructionStreamSlot<T, THeapObjectSlot>: Sized {
    unsafe fn process_strong_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: THeapObjectSlot,
        heap_object: TaggedHeapObject,
    );
}

pub trait VisitJsFunction: Sized {
    unsafe fn visit_js_function(
        &self,
        map: Tagged<Map>,
        object: Tagged<JSFunction>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

pub trait VisitSharedFunctionInfo: Sized {
    unsafe fn visit_shared_function_info(
        &self,
        map: Tagged<Map>,
        object: Tagged<SharedFunctionInfo>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

pub const MAX_QUEUED_WORKLIST_ITEMS: usize = 8;
