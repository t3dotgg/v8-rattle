// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-visitor-inl.h, src/heap/marking-visitor.h

use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, NULL_EXTERNAL_POINTER_HANDLE, is_shared_external_pointer_type,
};
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{JSDispatchHandle, SafeHeapObjectSize, eq_2};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    ACQUIRE_LOAD, CodeFlushMode, HeapObjectReferenceType, NULL_JS_DISPATCH_HANDLE, RELAXED_LOAD, RecordYoungSlot,
    TrustedPointerMode, is_baseline_code_flushing_enabled, is_byte_code_flushing_enabled, is_flushing_disabled,
    is_force_flushing_enabled,
};
use crate::src::common::ptr_compr::{
    DecompressTagged, ExternalCodeCompressionScheme, MainCage, TrustedSpaceCompressionScheme,
};
use crate::src::copies::base::logging::cmp_eq_impl_array_buffer_extension_age;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{ConcurrentHeapVisitor, HeapVisitor, MaybeObjectSize, VisitMapPointer};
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
    cast, is_union_tagged, trusted_cast, try_cast, try_cast_tagged_union, unchecked_cast_union_2,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::function_kind::is_resumable_function;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_object::{
    HeapObject, is_bytecode_array_heap_object, is_code, is_descriptor_array_heap_object, is_free_space_or_filler,
    is_map_heap_object, is_shared_function_info, is_transition_array,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, ArrayBufferExtensionAge};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSReceiver};
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::map::{Map, VisitorId};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::{is_heap_object, is_heap_object_heap_object};
use crate::src::objects::objects::{CastTraitsCode, Object};
use crate::src::objects::objects_body_descriptors::{
    DescriptorArrayBodyDescriptor, FixedArrayBodyDescriptor, SuffixRangeBodyDescriptor, VisitCppHeapPointer,
    VisitExternalPointer, VisitInstructionStreamPointer, VisitJsDispatchTableEntry,
    VisitPointerCompressedMaybeObjectSlot_2, VisitPointer_2, VisitPointersCompressedMaybeObjectSlot_2, VisitPointers_2,
    VisitProtectedPointer, VisitProtectedPointerProtectedMaybeObjectSlot, VisitTrustedPointer,
    VisitTrustedPointerTableEntry,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, SlotBase, TrustedPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionInterpreterData};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, Union, Union3, Union4};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTableSpace;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTableSpace};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::is_shared_trusted_pointer_type;
use crate::src::utils::utils::saturate_add;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapHeapObject, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetHeapObject, RawHashSetIteratorHeapObject,
};
use rt::offset_of;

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
/// - RecordRelocSlot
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
    pub local_marking_worklists: *mut MarkingWorklistsLocal,
    pub local_weak_objects: *mut WeakObjectsLocal,
    pub key_to_values: *mut FlatHashMapHeapObject,
    pub heap: *mut Heap,
    pub mark_compact_epoch: u32,
    pub code_flush_mode: EnumSet<CodeFlushMode>,
    pub should_keep_ages_unchanged: bool,
    pub code_flushing_increase: u16,
    pub external_pointer_table: *mut ExternalPointerTable,
    pub shared_external_pointer_table: *mut ExternalPointerTable,
    pub shared_external_pointer_space: *mut ExternalPointerTableSpace,
    pub cpp_heap_pointer_table: *mut CppHeapPointerTable,
    pub trusted_pointer_table: *mut TrustedPointerTable,
    pub shared_trusted_pointer_table: *mut TrustedPointerTable,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl MarkingVisitorBase<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentHeapVisitor::<ConcurrentMarkingVisitor>::destroy_concurrent_marking_visitor(
            this as *mut ConcurrentHeapVisitor<ConcurrentMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(
        local_marking_worklists: *mut MarkingWorklistsLocal,
        local_weak_objects: *mut WeakObjectsLocal,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<ConcurrentMarkingVisitor>::from_concurrent_marking_visitor(Heap::isolate(
                heap,
            )),
            local_marking_worklists,
            local_weak_objects,
            key_to_values: std::ptr::null_mut::<FlatHashMapHeapObject>(),
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
            external_pointer_table: Isolate::external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_table: Isolate::shared_external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_space: Isolate::shared_external_pointer_space(Heap::isolate(heap)),
            cpp_heap_pointer_table: Isolate::cpp_heap_pointer_table(Heap::isolate(heap)),
            trusted_pointer_table: Isolate::trusted_pointer_table(Heap::isolate(heap)),
            shared_trusted_pointer_table: Isolate::shared_trusted_pointer_table(Heap::isolate(heap)),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn visit_js_global_proxy(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSGlobalProxy>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::increment_js_global_proxy_count(Heap::tracer((*this).heap));
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_js_global_proxy_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_fixed_array(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker = MutablePage::marking_progress_tracker(MutablePage::from_heap_object(
            Heap::isolate((*this).heap),
            object.base,
        ));
        if FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::can_update_values_in_heap(HeapVisitor::<
            ConcurrentMarkingVisitor,
        >::concrete_visitor(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
        )
            as *mut FullMarkingVisitorBase<ConcurrentMarkingVisitor>)
            && MarkingProgressTracker::is_enabled(progress_tracker)
        {
            Self::visit_fixed_array_with_progress_tracker(this, map, object, progress_tracker)
        } else {
            HeapVisitor::<ConcurrentMarkingVisitor>::visit_fixed_array_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                map,
                object,
                maybe_object_size,
            )
        }
    }

    #[inline(always)]
    pub unsafe fn visit_map(
        this: *mut Self,
        meta_map: Tagged<Map>,
        map: Tagged<Map>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_map_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_transition_array(
        this: *mut Self,
        map: Tagged<Map>,
        array: Tagged<TransitionArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        WorklistLocal::<Tagged<TransitionArray>, 64>::push(
            &raw mut (*(*this).local_weak_objects).transition_arrays_local,
            array,
        );
        HeapVisitor::<ConcurrentMarkingVisitor>::visit_transition_array_2::<HeapVisitor<ConcurrentMarkingVisitor>>(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            map,
            array,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConcurrentHeapVisitor::<MainMarkingVisitor>::destroy_main_marking_visitor(
            this as *mut ConcurrentHeapVisitor<MainMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn new(
        local_marking_worklists: *mut MarkingWorklistsLocal,
        local_weak_objects: *mut WeakObjectsLocal,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<MainMarkingVisitor>::from_main_marking_visitor(Heap::isolate(heap)),
            local_marking_worklists,
            local_weak_objects,
            key_to_values: std::ptr::null_mut::<FlatHashMapHeapObject>(),
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
            external_pointer_table: Isolate::external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_table: Isolate::shared_external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_space: Isolate::shared_external_pointer_space(Heap::isolate(heap)),
            cpp_heap_pointer_table: Isolate::cpp_heap_pointer_table(Heap::isolate(heap)),
            trusted_pointer_table: Isolate::trusted_pointer_table(Heap::isolate(heap)),
            shared_trusted_pointer_table: Isolate::shared_trusted_pointer_table(Heap::isolate(heap)),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn set_key_to_values(this: *mut Self, key_to_values: *mut FlatHashMapHeapObject) {
        (*this).key_to_values = key_to_values;
    }

    #[inline(always)]
    pub unsafe fn visit_js_global_proxy(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSGlobalProxy>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::increment_js_global_proxy_count(Heap::tracer((*this).heap));
        HeapVisitor::<MainMarkingVisitor>::visit_js_global_proxy_3::<HeapVisitor<MainMarkingVisitor>>(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            map,
            object,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_fixed_array(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker = MutablePage::marking_progress_tracker(MutablePage::from_heap_object(
            Heap::isolate((*this).heap),
            object.base,
        ));
        if FullMarkingVisitorBase::<MainMarkingVisitor>::can_update_values_in_heap(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                as *mut FullMarkingVisitorBase<MainMarkingVisitor>,
        ) && MarkingProgressTracker::is_enabled(progress_tracker)
        {
            Self::visit_fixed_array_with_progress_tracker(this, map, object, progress_tracker)
        } else {
            HeapVisitor::<MainMarkingVisitor>::visit_fixed_array_3::<HeapVisitor<MainMarkingVisitor>>(
                this as *mut HeapVisitor<MainMarkingVisitor>,
                map,
                object,
                maybe_object_size,
            )
        }
    }

    #[inline(always)]
    pub unsafe fn visit_map(
        this: *mut Self,
        meta_map: Tagged<Map>,
        map: Tagged<Map>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<MainMarkingVisitor>::visit_map_3::<HeapVisitor<MainMarkingVisitor>>(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_transition_array(
        this: *mut Self,
        map: Tagged<Map>,
        array: Tagged<TransitionArray>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        WorklistLocal::<Tagged<TransitionArray>, 64>::push(
            &raw mut (*(*this).local_weak_objects).transition_arrays_local,
            array,
        );
        HeapVisitor::<MainMarkingVisitor>::visit_transition_array_3::<HeapVisitor<MainMarkingVisitor>>(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            map,
            array,
            maybe_object_size,
        )
    }
}

impl<ConcreteVisitor: Copy> MarkingVisitorBase<ConcreteVisitor> {
    /// ObjectVisitor overrides.
    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject)
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let map = HeapObject::map(host.arrow());
        Self::process_strong_heap_object_compressed_object_slot(
            this,
            host,
            HeapObject::map_slot(host.arrow()),
            map.base,
        );
    }

    #[inline(always)]
    pub unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot)
    where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_pointers_impl_compressed_object_slot(this, host, p, p.base.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointer_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        p: CompressedMaybeObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_pointers_impl(this, host, p, p.base.add(1));
    }

    #[inline(always)]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_pointers_impl_compressed_object_slot(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_pointers_impl(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot)
    where
        ConcreteVisitor: RecordSlot<InstructionStreamSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_strong_pointer_impl::<ExternalCodeCompressionScheme>(this, host.base, slot);
    }

    #[inline]
    pub unsafe fn visit_custom_weak_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Weak list pointers should be ignored during marking. The lists are
        // reconstructed after GC.
    }

    #[inline(always)]
    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot)
    where
        ConcreteVisitor: RecordSlot<ProtectedPointerSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_strong_pointer_impl::<TrustedSpaceCompressionScheme>(this, host.base, slot);
    }

    #[inline(always)]
    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        Self::visit_pointers_impl_protected_maybe_object_slot(this, host.base, slot, slot.base.base.add(1));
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
    pub unsafe fn mark_object(
        this: *mut Self,
        retainer: TaggedHeapObject,
        object: TaggedHeapObject,
        target_worklist: WorklistTarget,
    ) -> bool {
        MarkingHelper::try_mark_and_push(
            (*this).heap,
            (*this).local_marking_worklists,
            FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(HeapVisitor::<ConcreteVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcreteVisitor>,
            )
                as *const FullMarkingVisitorBase<ConcreteVisitor>),
            target_worklist,
            object,
        )
    }

    pub unsafe fn process_strong_heap_object(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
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
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(heap_object))
            && is_free_space_or_filler(heap_object)
        {
            Isolate::push_params_and_die(
                Heap::isolate((*this).heap),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::from_heap_object_isolate(
                    Heap::isolate((*this).heap),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::mark_object(this, host, heap_object, *optional::<WorklistTarget>::value(&raw const target_worklist));
        <ConcreteVisitor as RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn process_strong_heap_object_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedObjectSlot,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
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
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(heap_object))
            && is_free_space_or_filler(heap_object)
        {
            Isolate::push_params_and_die(
                Heap::isolate((*this).heap),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::from_heap_object_isolate(
                    Heap::isolate((*this).heap),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::mark_object(this, host, heap_object, *optional::<WorklistTarget>::value(&raw const target_worklist));
        <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn process_strong_heap_object_protected_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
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
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(heap_object))
            && is_free_space_or_filler(heap_object)
        {
            Isolate::push_params_and_die(
                Heap::isolate((*this).heap),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::from_heap_object_isolate(
                    Heap::isolate((*this).heap),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::mark_object(this, host, heap_object, *optional::<WorklistTarget>::value(&raw const target_worklist));
        <ConcreteVisitor as RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn process_strong_heap_object_off_heap_compressed_object_slot<T: Copy>(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<OffHeapCompressedObjectSlot<T>, { RecordYoungSlot::No as u8 }, false>,
    {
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
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::is_marking(MemoryChunk::from_heap_object_heap_object(heap_object))
            && is_free_space_or_filler(heap_object)
        {
            Isolate::push_params_and_die(
                Heap::isolate((*this).heap),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::from_heap_object_isolate(
                    Heap::isolate((*this).heap),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::mark_object(this, host, heap_object, *optional::<WorklistTarget>::value(&raw const target_worklist));
        <ConcreteVisitor as RecordSlot<OffHeapCompressedObjectSlot<T>, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), host, slot, heap_object);
    }

    #[inline(always)]
    pub unsafe fn is_trivial_weak_reference_value(host: TaggedHeapObject, heap_object: TaggedHeapObject) -> bool {
        !is_map_heap_object(heap_object)
            || !(is_map_heap_object(host) || is_transition_array(host) || is_descriptor_array_heap_object(host))
    }

    /// method template arguments
    pub unsafe fn process_weak_heap_object(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                as *const FullMarkingVisitorBase<ConcreteVisitor>,
        ))
        .base
        .is_marked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            <ConcreteVisitor as RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            if Self::is_trivial_weak_reference_value(host, heap_object) {
                WorklistLocal::<HeapObjectAndSlot, 64>::push(
                    &raw mut (*(*this).local_weak_objects).weak_references_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            } else {
                WorklistLocal::<HeapObjectAndSlot, 64>::push(
                    &raw mut (*(*this).local_weak_objects).weak_references_non_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            }
        }
    }

    pub unsafe fn process_weak_heap_object_protected_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: TaggedHeapObject,
    ) where
        ConcreteVisitor: RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                as *const FullMarkingVisitorBase<ConcreteVisitor>,
        ))
        .base
        .is_marked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            <ConcreteVisitor as RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), host, slot, heap_object);
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            WorklistLocal::<TrustedObjectAndSlot, 64>::push(
                &raw mut (*(*this).local_weak_objects).weak_references_trusted_local,
                TrustedObjectAndSlot { heap_object: host, slot },
            );
        }
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn visit_pointers_impl(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let mut slot = start;
        while slot.base.lt(end.base) {
            'next: {
                let mut object =
                    TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::new();
                let optional_object = HeapVisitor::<ConcreteVisitor>::get_object_filter_read_only_and_smi_fast(
                    this as *const HeapVisitor<ConcreteVisitor>,
                    slot,
                );
                if !optional_object.to_bool() {
                    break 'next;
                }
                TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::assign::<
                    TaggedObject,
                    Object,
                >(&raw mut object, *optional::<TaggedObject>::deref(&raw const optional_object));
                let mut heap_object = TaggedHeapObject::new();
                if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::process_strong_heap_object(this, host, CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                } else if CompressedMaybeObjectSlot::CAN_BE_WEAK && object.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                    Self::process_weak_heap_object(this, host, CompressedHeapObjectSlot::with_slot::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase::<CompressedMaybeObjectSlot, u32, 4>::inc(
                &raw mut slot as *mut SlotBase<CompressedMaybeObjectSlot, u32, 4>,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let mut slot = start;
        while slot.base.lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor::<ConcreteVisitor>::get_object_filter_read_only_and_smi_fast_compressed_object_slot(
                        this as *const HeapVisitor<ConcreteVisitor>,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                let object = *optional::<TaggedObject>::deref(&raw const optional_object);
                let mut heap_object = TaggedHeapObject::new();
                if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::CAN_BE_WEAK_STRONG }>(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::process_strong_heap_object(this, host, CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base), heap_object);
                } else if CompressedObjectSlot::CAN_BE_WEAK && object.base.get_heap_object_if_weak_strong(&raw mut heap_object) {
                    Self::process_weak_heap_object(this, host, CompressedHeapObjectSlot::with_slot::<CompressedObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase::<CompressedObjectSlot, u32, 4>::inc(&raw mut slot as *mut SlotBase<CompressedObjectSlot, u32, 4>);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_pointers_impl_protected_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) where
        ConcreteVisitor: RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let mut slot = start;
        while slot.base.base.lt(end.base.base) {
            // The fast check doesn't support the trusted cage, so skip it.
            let object = slot.base.relaxed_load();
            let mut heap_object = TaggedHeapObject::new();
            if object.base.get_heap_object_if_strong::<{ TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, usize>::CAN_BE_WEAK_WEAK }>(&raw mut heap_object) {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                Self::process_strong_heap_object_protected_maybe_object_slot(this, host, slot, heap_object);
            } else if ProtectedMaybeObjectSlot::CAN_BE_WEAK && object.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                Self::process_weak_heap_object_protected_maybe_object_slot(this, host, slot, heap_object);
            }
            SlotBase::<ProtectedMaybeObjectSlot, u32, 4>::inc(
                &raw mut slot as *mut SlotBase<ProtectedMaybeObjectSlot, u32, 4>,
            );
        }
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn visit_strong_pointer_impl<T: Copy>(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
    ) where
        T: DecompressTagged,
        ConcreteVisitor: RecordSlot<OffHeapCompressedObjectSlot<T>, { RecordYoungSlot::No as u8 }, false>,
    {
        let object = slot.base.relaxed_load();
        let mut heap_object = TaggedHeapObject::new();
        if object.base.get_heap_object_with_result_strong(&raw mut heap_object) {
            Self::process_strong_heap_object_off_heap_compressed_object_slot::<T>(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo)
    where
        ConcreteVisitor: RecordRelocSlot,
    {
        let object = RelocInfo::target_object(rinfo);
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, object);
        if !target_worklist.to_bool() {
            return;
        }
        if !(*FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                as *const FullMarkingVisitorBase<ConcreteVisitor>,
        ))
        .base
        .is_marked(object)
        {
            let code = unchecked_cast_union_2::<Union<Smi, Code>, Tagged<Code>>(InstructionStream::raw_code(
                host.arrow(),
                ACQUIRE_LOAD,
            ));
            if Code::is_weak_object(code.arrow(), object) {
                WorklistLocal::<HeapObjectAndCode, 64>::push(
                    &raw mut (*(*this).local_weak_objects).weak_objects_in_code_local,
                    HeapObjectAndCode { heap_object: object, code },
                );
            } else {
                Self::mark_object(
                    this,
                    host.base,
                    object,
                    *optional::<WorklistTarget>::value(&raw const target_worklist),
                );
            }
        }
        <ConcreteVisitor as RecordRelocSlot>::record_reloc_slot(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
            host,
            rinfo,
            object,
        );
    }

    #[inline(always)]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo)
    where
        ConcreteVisitor: RecordRelocSlot,
    {
        let target = InstructionStream::from_target_address(RelocInfo::target_address(rinfo));
        let target_worklist = MarkingHelper::should_mark_object((*this).heap, target.base);
        if !target_worklist.to_bool() {
            return;
        }
        Self::mark_object(this, host.base, target.base, *optional::<WorklistTarget>::value(&raw const target_worklist));
        <ConcreteVisitor as RecordRelocSlot>::record_reloc_slot(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
            host,
            rinfo,
            target.base,
        );
    }

    #[inline(always)]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let handle = slot.relaxed_load_handle();
        let table: *mut ExternalPointerTable;
        let space: *mut ExternalPointerTableSpace;
        if is_shared_external_pointer_type(slot.tag_range()) {
            table = (*this).shared_external_pointer_table;
            space = (*this).shared_external_pointer_space;
        } else {
            table = (*this).external_pointer_table;
            space = if HeapLayout::in_young_generation_heap_object(host) {
                Heap::young_external_pointer_space((*this).heap)
            } else {
                Heap::old_external_pointer_space((*this).heap)
            };
        }
        ExternalPointerTable::mark(table, space, handle, slot.base.address(), slot.tag_range());
        if !slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG)) {
            return;
        }
        let maybe_extension = ExternalPointerTable::get(table, handle, slot.tag_range());
        if maybe_extension != 0 {
            let extension = maybe_extension as *mut ArrayBufferExtension;
            let _cmp = cmp_eq_impl_array_buffer_extension_age(
                if space == Heap::young_external_pointer_space((*this).heap) {
                    ArrayBufferExtensionAge::Young
                } else {
                    ArrayBufferExtensionAge::Old
                },
                ArrayBufferExtension::age(extension),
            );
            rt::check!(_cmp, v8_fatal, c"space == heap_->young_external_pointer_space() ? ArrayBufferExtension::Age::kYoung : ArrayBufferExtension::Age::kOld == extension->age()");
            ArrayBufferExtension::mark(extension);
        }
    }

    #[inline(always)]
    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        // It's crucial to only load the handle here once and avoid a double-fetch to
        // make sure that a handle (slot) has its corresponding object marked as well.
        let handle = slot.relaxed_load_handle();
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let table = (*this).cpp_heap_pointer_table;
        let space = Heap::cpp_heap_pointer_space((*this).heap);
        CppHeapPointerTable::mark(table, space, handle, slot.base.address());
        let cpp_heap_pointer = CppHeapPointerTable::get(table, handle, ANY_CPP_HEAP_POINTER);
        if cpp_heap_pointer != 0 {
            CppMarkingState::mark_and_push(
                MarkingWorklistsLocal::cpp_marking_state((*this).local_marking_worklists),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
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
            let value = TrustedPointerSlot::relaxed_load_allow_unpublished(
                &raw const slot,
                IsolateForSandbox::new::<Isolate>(Heap::isolate((*this).heap)),
            );
            if is_heap_object(value) {
                let obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value);
                let target_worklist = MarkingHelper::should_mark_object((*this).heap, obj);
                if !target_worklist.to_bool() {
                    return;
                }
                Self::mark_object(this, host, obj, *optional::<WorklistTarget>::value(&raw const target_worklist));
            }
        }
    }

    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        FullMarkingVisitorBase::<ConcreteVisitor>::mark_pointer_table_entry(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                as *mut FullMarkingVisitorBase<ConcreteVisitor>,
            host,
            slot,
        );
    }

    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap));
        if JSDispatchTable::is_marked(jdt, handle) {
            return;
        }
        JSDispatchTable::mark(jdt, handle);
        // The code objects referenced from a dispatch table entry are treated as weak
        // references for the purpose of bytecode/baseline flushing, so they are not
        // marked here. See also visit_js_function below.
    }

    pub unsafe fn visit_js_dispatch_table_entry_instruction_stream(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        handle: JSDispatchHandle,
    ) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap));
        if JSDispatchTable::is_marked(jdt, handle) {
            return;
        }
        let code = unchecked_cast_union_2::<Union<Smi, Code>, Tagged<Code>>(InstructionStream::raw_code(
            host.arrow(),
            ACQUIRE_LOAD,
        ));
        if Code::is_weak_object_in_optimized_code_js_dispatch_handle(code.arrow(), handle) {
            WorklistLocal::<DispatchHandleAndCode, 64>::push(
                &raw mut (*(*this).local_weak_objects).weak_dispatch_handles_in_code_local,
                DispatchHandleAndCode { dispatch_handle: handle, code },
            );
            return;
        }
        JSDispatchTable::mark(jdt, handle);
    }

    // ===========================================================================
    // Object participating in bytecode flushing =================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_js_function(
        this: *mut Self,
        map: Tagged<Map>,
        js_function: Tagged<JSFunction>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        HeapVisitor<ConcreteVisitor>: VisitJsFunction,
    {
        if Self::should_flush_baseline_code(this, js_function) {
            return <HeapVisitor<ConcreteVisitor> as VisitJsFunction>::visit_js_function(
                this as *mut HeapVisitor<ConcreteVisitor>,
                map,
                js_function,
                maybe_object_size,
            );
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = JSFunction::dispatch_handle(js_function.arrow());
        if !eq_2::<JSDispatchHandleAliasTag>(handle, NULL_JS_DISPATCH_HANDLE) {
            // See `process_strong_heap_object()` for synchronization details.
            let mut code = JSDispatchTable::get_code(Isolate::js_dispatch_table(Heap::isolate((*this).heap)), handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::should_mark_object((*this).heap, code.base);
            if target_worklist.to_bool() {
                Self::mark_object(
                    this,
                    js_function.base,
                    code.base,
                    *optional::<WorklistTarget>::value(&raw const target_worklist),
                );
            }
        }
        // TODO(mythria): Consider updating the check for should_flush_baseline_code to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if is_byte_code_flushing_enabled((*this).code_flush_mode) {
            // At this point the JSFunction is fully initialized which is guaranteed by
            // the marking protocol. However, due to deserialization we may observe
            // fields still as `Smi::uninitialized_deserialization_value()` which is not
            // a valid bailout condition for the `TrustedCast()`.

            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = TaggedObject::from_tagged_impl(
                <TaggedMember<SharedFunctionInfo>>::acquire_load::<Tagged<SharedFunctionInfo>>(
                    &raw const (*js_function.arrow()).shared_function_info,
                )
                .base
                .base,
            );
            let mut sfi = <Tagged<SharedFunctionInfo>>::new();
            if !try_cast::<
                TaggedObject,
                Tagged<SharedFunctionInfo>,
                SharedFunctionInfo,
                Object,
                (),
                (),
                (),
                (),
                (),
                (),
                false,
            >(maybe_sfi, &raw mut sfi)
            {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code = JSFunction::raw_code_with_tag(
                js_function.arrow(),
                IsolateForSandbox::new::<Isolate>(Heap::isolate((*this).heap)),
                ACQUIRE_LOAD,
            );
            let mut code = <Tagged<Code>>::new();
            if !try_cast_tagged_union::<Union<Smi, Code>, TaggedObject, Tagged<Code>, Code, CastTraitsCode, ()>(
                maybe_code,
                &raw mut code,
            ) {}
            if !sfi.base.is_null()
                && !code.base.is_null()
                && JSFunction::needs_reset_due_to_flushed_bytecode_with_sfi(
                    js_function.arrow(),
                    Heap::isolate((*this).heap),
                    sfi,
                    code,
                )
            {
                WorklistLocal::<Tagged<JSFunction>, 64>::push(
                    &raw mut (*(*this).local_weak_objects).flushed_js_functions_local,
                    js_function,
                );
            }
        }
        <HeapVisitor<ConcreteVisitor> as VisitJsFunction>::visit_js_function(
            this as *mut HeapVisitor<ConcreteVisitor>,
            map,
            js_function,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_shared_function_info(
        this: *mut Self,
        map: Tagged<Map>,
        shared_info: Tagged<SharedFunctionInfo>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<ProtectedPointerSlot, { RecordYoungSlot::No as u8 }, false>,
        HeapVisitor<ConcreteVisitor>: VisitSharedFunctionInfo,
    {
        let can_flush_bytecode = Self::has_bytecode_array_for_flushing(this, shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !(*this).should_keep_ages_unchanged {
            Self::make_older(this, shared_info);
        }
        if !can_flush_bytecode || !Self::should_flush_code(this, shared_info) {
            // If the SharedFunctionInfo doesn't have old bytecode visit the function
            // data strongly.

            Self::visit_trusted_pointer(
                this,
                shared_info.base,
                HeapObject::raw_trusted_pointer_field(
                    shared_info.arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
                    SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
                ),
                TrustedPointerMode::Strong,
            );
            Self::visit_pointer(
                this,
                shared_info.base,
                HeapObject::raw_field(
                    shared_info.arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
                ),
            );
        } else if !is_byte_code_flushing_enabled((*this).code_flush_mode) {
            // If bytecode flushing is disabled but baseline code flushing is enabled
            // then we have to visit the bytecode but not the baseline code.
            let baseline_code = SharedFunctionInfo::baseline_code(shared_info.arrow(), ACQUIRE_LOAD);
            // Visit the bytecode hanging off baseline code.
            Self::visit_protected_pointer(
                this,
                <Tagged<TrustedObject>>::from_tagged::<Code>(baseline_code),
                TrustedObject::raw_protected_pointer_field(
                    baseline_code.arrow() as *const TrustedObject,
                    Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
                ),
            );
            WorklistLocal::<Tagged<SharedFunctionInfo>, 64>::push(
                &raw mut (*(*this).local_weak_objects).code_flushing_candidates_local,
                shared_info,
            );
        } else {
            // In other cases, record as a flushing candidate since we have old
            // bytecode.
            WorklistLocal::<Tagged<SharedFunctionInfo>, 64>::push(
                &raw mut (*(*this).local_weak_objects).code_flushing_candidates_local,
                shared_info,
            );
        }
        <HeapVisitor<ConcreteVisitor> as VisitSharedFunctionInfo>::visit_shared_function_info(
            this as *mut HeapVisitor<ConcreteVisitor>,
            map,
            shared_info,
            maybe_object_size,
        )
    }

    pub unsafe fn has_bytecode_array_for_flushing(this: *const Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        if HeapLayout::in_read_only_space(sfi.base) {
            return false;
        }
        if is_flushing_disabled((*this).code_flush_mode) {
            return false;
        }
        // TODO(rmcilroy): Enable bytecode flushing for resumable functions.
        if is_resumable_function(SharedFunctionInfo::kind(sfi.arrow()))
            || !SharedFunctionInfo::allows_lazy_compilation(sfi.arrow())
        {
            return false;
        }
        // Get a snapshot of the function data field if it is discardable. Note, this
        // is done this way since this function can be called by the concurrent
        // marker.
        let mut data = TaggedUnionInterpreterData::new();
        if !SharedFunctionInfo::can_discard_compiled(sfi.arrow(), &raw mut data) {
            return false;
        }
        if is_union_tagged::<
            Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>,
            TaggedHeapObject,
            Code,
            CastTraitsCode,
            (),
        >(data)
        {
            let baseline_code = trusted_cast::<
                TaggedUnionInterpreterData,
                Tagged<Code>,
                Code,
                Union4<BytecodeArray, InterpreterData, Code, UncompiledDataWithPreparseData>,
            >(data);
            // If baseline code flushing isn't enabled and we have baseline data on SFI
            // we cannot flush baseline / bytecode.
            if !is_baseline_code_flushing_enabled((*this).code_flush_mode) {
                return false;
            }
            TaggedUnionInterpreterData::assign::<
                TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                Union<BytecodeArray, InterpreterData>,
            >(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.arrow()));
        } else if !is_byte_code_flushing_enabled((*this).code_flush_mode) {
            // If bytecode flushing isn't enabled and there is no baseline code there is
            // nothing to flush.
            return false;
        }
        // TODO(leszeks): Support flushing of InterpreterData.
        is_bytecode_array_heap_object(data.base)
    }

    /// Methods needed for supporting code flushing.
    pub unsafe fn should_flush_code(this: *const Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        // This method is used both for flushing bytecode and baseline code.
        // During last resort GCs and stress testing we consider all code old.
        Self::is_old(this, sfi) || is_force_flushing_enabled((*this).code_flush_mode)
    }

    pub unsafe fn is_old(this: *const Self, sfi: Tagged<SharedFunctionInfo>) -> bool {
        SharedFunctionInfo::age(sfi.arrow()) as i32 >= V8_FLAGS.bytecode_old_time.to_i32()
    }

    pub unsafe fn make_older(this: *const Self, sfi: Tagged<SharedFunctionInfo>) {
        if (*this).code_flushing_increase == 0 {
            return;
        }
        let mut current_age: u16 = 0;
        let mut updated_age: u16 = 0;
        loop {
            current_age = SharedFunctionInfo::age(sfi.arrow());
            // When the age is 0, it was reset by the function prologue in
            // Ignition/Sparkplug. But that might have been some time after the last
            // full GC. So in this case we don't increment the value like we normally
            // would but just set the age to 1. All non-0 values can be incremented as
            // expected (we add the number of seconds since the last GC) as they were
            // definitely last executed before the last full GC.
            updated_age =
                if current_age == 0 { 1i32 } else { saturate_add(current_age, (*this).code_flushing_increase) as i32 }
                    as u16;
            if SharedFunctionInfo::compare_exchange_age(sfi.arrow(), current_age, updated_age) == current_age {
                break;
            }
        }
    }

    pub unsafe fn should_flush_baseline_code(this: *const Self, js_function: Tagged<JSFunction>) -> bool {
        if !is_baseline_code_flushing_enabled((*this).code_flush_mode) {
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
        let maybe_code = JSFunction::raw_code_with_tag(
            js_function.arrow(),
            IsolateForSandbox::new::<Isolate>(Heap::isolate((*this).heap)),
            ACQUIRE_LOAD,
        )
        .base;
        if !is_code(maybe_code) {
            return false;
        }
        let code = trusted_cast::<TaggedObject, Tagged<Code>, Code, Object>(maybe_code);
        if !matches!(Code::kind(code.arrow()), CodeKind::BASELINE) {
            return false;
        }
        let shared = cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(maybe_shared);
        Self::has_bytecode_array_for_flushing(this, shared) && Self::should_flush_code(this, shared)
    }

    // ===========================================================================
    // Fixed arrays that need incremental processing =============================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_fixed_array_with_progress_tracker(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<FixedArray>,
        progress_tracker: *mut MarkingProgressTracker,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        let size = FixedArrayBodyDescriptor::size_of(map, object.base) as usize;
        let chunk = MarkingProgressTracker::get_next_chunk_to_mark(progress_tracker);
        let total_chunks = MarkingProgressTracker::total_number_of_chunks(progress_tracker);
        let start: usize;
        let end: usize;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::should_mark_object((*this).heap, object.base);
            if target_worklist.to_bool() {
                let scheduled_chunks = total_chunks.min(MAX_QUEUED_WORKLIST_ITEMS);
                for _ in 1..scheduled_chunks {
                    MarkingWorklistsLocal::push((*this).local_marking_worklists, object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    MarkingWorklistsLocal::share_work((*this).local_marking_worklists);
                }
            }
            HeapVisitor::<ConcreteVisitor>::visit_map_pointer_if_needed_3::<
                { VisitorId::VisitFixedArray as u32 },
                MarkingVisitorBase<ConcreteVisitor>,
            >(
                HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                    as *mut HeapVisitor<ConcreteVisitor>,
                object.base,
            );
            start = SuffixRangeBodyDescriptor::<8>::START_OFFSET as usize;
            end = size.min(MarkingProgressTracker::CHUNK_SIZE);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::CHUNK_SIZE);
            end = size.min(start.wrapping_add(MarkingProgressTracker::CHUNK_SIZE));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(MAX_QUEUED_WORKLIST_ITEMS) < total_chunks {
            let target_worklist = MarkingHelper::should_mark_object((*this).heap, object.base);
            if target_worklist.to_bool() {
                MarkingWorklistsLocal::push((*this).local_marking_worklists, object.base);
                MarkingWorklistsLocal::share_work((*this).local_marking_worklists);
            }
        }
        if start < end {
            Self::visit_pointers(
                this,
                object.base,
                HeapObject::raw_field(
                    cast::<Tagged<FixedArray>, TaggedHeapObject, HeapObject, FixedArray>(object).arrow(),
                    start as i32,
                ),
                HeapObject::raw_field(
                    cast::<Tagged<FixedArray>, TaggedHeapObject, HeapObject, FixedArray>(object).arrow(),
                    end as i32,
                ),
            );
        }
        end.wrapping_sub(start)
    }

    // ===========================================================================
    // Weak JavaScript objects ===================================================
    // ===========================================================================

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        this: *mut Self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::Yes as u8 }, true>
            + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        WorklistLocal::<Tagged<EphemeronHashTable>, 64>::push(
            &raw mut (*(*this).local_weak_objects).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values = !(*this).key_to_values.is_null();
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let key_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(i) as u32,
                    );
                let key = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(HashTable::<
                    EphemeronHashTable,
                    EphemeronHashTableShape,
                >::key_at_with_tag(
                    table.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
                    i,
                    RELAXED_LOAD,
                ));
                <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::Yes as u8 }, true>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), table.base, key_slot, key);
                let value_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i)
                            as u32,
                    );
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::process_ephemeron.
                if MarkingHelper::is_marked_or_always_live_marking_state(
                    (*this).heap,
                    FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
                        HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                            as *const FullMarkingVisitorBase<ConcreteVisitor>,
                    ),
                    key,
                ) {
                    Self::visit_pointer(this, table.base, value_slot);
                } else {
                    let value_obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::value_at(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                    if is_heap_object(value_obj) {
                        let value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value_obj);
                        <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), table.base, value_slot, value);
                        let target_worklist = MarkingHelper::should_mark_object((*this).heap, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
                            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                                as *const FullMarkingVisitorBase<ConcreteVisitor>,
                        ))
                        .base
                        .is_unmarked(value)
                        {
                            if !use_key_to_values {
                                WorklistLocal::<Ephemeron, 64>::push(
                                    &raw mut (*(*this).local_weak_objects).next_ephemerons_local,
                                    Ephemeron { key, value },
                                );
                            } else {
                                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_2::<
                                    TaggedHeapObject,
                                    RawHashSetIteratorHeapObject,
                                    SmallVector<TaggedHeapObject, 1>,
                                    pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                                    FlatHashMapPolicyBase,
                                >(
                                    (*this).key_to_values as *mut raw_hash_map<RawHashSetHeapObject>,
                                    &raw const key,
                                )
                                .first;
                                <SmallVector<TaggedHeapObject, 1>>::push_back(
                                    &raw mut (*RawHashSetIteratorHeapObject::arrow(&raw const it)).second,
                                    value,
                                );
                            }
                        }
                    }
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        *SafeHeapObjectSize::value_move(&mut HeapObject::safe_size_from_map(table.arrow() as *const HeapObject, map))
            as usize
    }

    #[inline(always)]
    pub unsafe fn visit_js_weak_ref(
        this: *mut Self,
        map: Tagged<Map>,
        weak_ref: Tagged<JSWeakRef>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
        HeapVisitor<ConcreteVisitor>: VisitJsWeakRef,
    {
        if is_heap_object_heap_object(JSWeakRef::target(weak_ref.arrow()).base) {
            let target = cast::<
                TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>,
                TaggedHeapObject,
                HeapObject,
                Union3<Symbol, JSReceiver, Undefined>,
            >(JSWeakRef::target(weak_ref.arrow()));
            if MarkingHelper::is_marked_or_always_live_marking_state(
                (*this).heap,
                FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
                    HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                        as *const FullMarkingVisitorBase<ConcreteVisitor>,
                ),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the visit_js_weak_ref above
                // didn't visit it.
                let slot = CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*weak_ref.arrow()).target
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                );
                <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), weak_ref.base, slot, target);
            } else {
                // JSWeakRef points to a potentially dead object. We have to process them
                // when we know the liveness of the whole transitive closure.
                WorklistLocal::<Tagged<JSWeakRef>, 64>::push(
                    &raw mut (*(*this).local_weak_objects).js_weak_refs_local,
                    weak_ref,
                );
            }
        }
        <HeapVisitor<ConcreteVisitor> as VisitJsWeakRef>::visit_js_weak_ref(
            this as *mut HeapVisitor<ConcreteVisitor>,
            map,
            weak_ref,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn visit_weak_cell(
        this: *mut Self,
        map: Tagged<Map>,
        weak_cell: Tagged<WeakCell>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
        HeapVisitor<ConcreteVisitor>: VisitWeakCell,
    {
        let target = WeakCell::relaxed_target(weak_cell.arrow());
        let unregister_token = WeakCell::relaxed_unregister_token(weak_cell.arrow());
        if MarkingHelper::is_marked_or_always_live_marking_state(
            (*this).heap,
            FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(HeapVisitor::<ConcreteVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcreteVisitor>,
            )
                as *const FullMarkingVisitorBase<ConcreteVisitor>),
            target,
        ) && MarkingHelper::is_marked_or_always_live_marking_state(
            (*this).heap,
            FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(HeapVisitor::<ConcreteVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcreteVisitor>,
            )
                as *const FullMarkingVisitorBase<ConcreteVisitor>),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::from_tagged_impl(
                &raw mut (*weak_cell.arrow()).target
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            );
            <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(
                HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::from_tagged_impl(
                &raw mut (*weak_cell.arrow()).unregister_token
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            );
            <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(
                HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>),
                weak_cell.base,
                slot,
                unregister_token,
            );
        } else {
            // WeakCell points to a potentially dead object or a dead unregister
            // token. We have to process them when we know the liveness of the whole
            // transitive closure.
            WorklistLocal::<Tagged<WeakCell>, 64>::push(
                &raw mut (*(*this).local_weak_objects).weak_cells_local,
                weak_cell,
            );
        }
        <HeapVisitor<ConcreteVisitor> as VisitWeakCell>::visit_weak_cell(
            this as *mut HeapVisitor<ConcreteVisitor>,
            map,
            weak_cell,
            maybe_object_size,
        )
    }

    // ===========================================================================
    // Custom weakness in descriptor arrays and transition arrays ================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn visit_descriptor_array(
        this: *mut Self,
        map: Tagged<Map>,
        array: Tagged<DescriptorArray>,
        p3: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        HeapVisitor::<ConcreteVisitor>::visit_map_pointer_if_needed_3::<
            { VisitorId::VisitDescriptorArray as u32 },
            MarkingVisitorBase<ConcreteVisitor>,
        >(this as *mut HeapVisitor<ConcreteVisitor>, array.base);
        let size = DescriptorArrayBodyDescriptor::size_of(map, array.base);
        Self::visit_pointers(
            this,
            array.base,
            DescriptorArray::get_first_pointer_slot(array.arrow()),
            DescriptorArray::get_descriptor_slot(array.arrow(), 0),
        );
        Self::visit_pointers_compressed_maybe_object_slot(
            this,
            array.base,
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(
                DescriptorArray::get_descriptor_slot(array.arrow(), 0).base,
            ),
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(
                DescriptorArray::get_descriptor_slot(
                    array.arrow(),
                    DescriptorArray::number_of_all_descriptors(array.arrow()) as i32,
                )
                .base,
            ),
        );
        size as usize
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
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBaseVtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBaseVtable::<ConcurrentMarkingVisitor> {
        destroy: MarkingVisitorBase::<ConcurrentMarkingVisitor>::destroy,
        delete: |p0| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_instruction_stream_pointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_custom_weak_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_code_target(p0, rt::same_bytes(p1), p2)
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_cpp_heap_pointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer(
                p0,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer_protected_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer_table_entry(
                p0,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry_instruction_stream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_map_pointer(p0, rt::same_bytes(p1))
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBaseVtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBaseVtable::<MainMarkingVisitor> {
        destroy: MarkingVisitorBase::<MainMarkingVisitor>::destroy,
        delete: |p0| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointers_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_instruction_stream_pointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_custom_weak_pointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointer_compressed_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_code_target(p0, rt::same_bytes(p1), p2)
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_external_pointer(p0, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_trusted_pointer(
                p0,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_protected_pointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_protected_pointer_protected_maybe_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_js_dispatch_table_entry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_js_dispatch_table_entry_instruction_stream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_map_pointer(p0, rt::same_bytes(p1))
        },
        _of: std::marker::PhantomData,
    },
},));

impl<ConcreteVisitor: Copy> VisitMapPointer for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_map_pointer(this, host)
    }
}

impl<ConcreteVisitor: Copy> VisitPointer_2 for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_pointer(this, host, p)
    }
}

impl<ConcreteVisitor: Copy> VisitPointerCompressedMaybeObjectSlot_2 for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_pointer_compressed_maybe_object_slot(this, host, p)
    }
}

impl<ConcreteVisitor: Copy> VisitPointers_2 for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_pointers(this, host, start, end)
    }
}

impl<ConcreteVisitor: Copy> VisitPointersCompressedMaybeObjectSlot_2 for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_pointers_compressed_maybe_object_slot(this, host, start, end)
    }
}

impl<ConcreteVisitor: Copy> VisitInstructionStreamPointer for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<InstructionStreamSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_instruction_stream_pointer(this, host, slot)
    }
}

impl<ConcreteVisitor: Copy> VisitProtectedPointer for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<ProtectedPointerSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_protected_pointer(this, host, slot)
    }
}

impl<ConcreteVisitor: Copy> VisitProtectedPointerProtectedMaybeObjectSlot for MarkingVisitorBase<ConcreteVisitor>
where
    ConcreteVisitor: RecordSlot<ProtectedMaybeObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_protected_pointer_protected_maybe_object_slot(this, host, slot)
    }
}

/// This is the common base class for main and concurrent full marking visitors.
/// Derived class are expected to provide the same methods as for
/// MarkingVisitorBase except for those defined in this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase<ConcreteVisitor> {
    pub base: MarkingVisitorBase<ConcreteVisitor>,
    pub marking_state: *mut MarkingState,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

impl FullMarkingVisitorBase<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::destroy(
            this as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklistsLocal,
        local_weak_objects: *mut WeakObjectsLocal,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>) =
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::new(
                local_marking_worklists,
                local_weak_objects,
                heap,
                mark_compact_epoch,
                code_flush_mode,
                should_keep_ages_unchanged,
                code_flushing_increase,
            );
        *(this as *mut *const rt::Table) = rt::table!(FULL_MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE);
        (*this).marking_state = Heap::marking_state(heap);
    }
}

impl FullMarkingVisitorBase<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MarkingVisitorBase::<MainMarkingVisitor>::destroy(this as *mut MarkingVisitorBase<MainMarkingVisitor>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklistsLocal,
        local_weak_objects: *mut WeakObjectsLocal,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<CodeFlushMode>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase<MainMarkingVisitor>) = MarkingVisitorBase::<MainMarkingVisitor>::new(
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) = rt::table!(FULL_MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE);
        (*this).marking_state = Heap::marking_state(heap);
    }
}

impl<ConcreteVisitor: Copy> FullMarkingVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn can_update_values_in_heap(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn marking_state(this: *const Self) -> *mut MarkingState { (*this).marking_state }

    pub unsafe fn mark_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let tag_range = slot.tag_range();
        let handle = slot.relaxed_load_handle();
        // We must not see an uninitialized 'self' indirect pointer as we might
        // otherwise fail to mark the table entry as alive.
        let use_shared_table = is_shared_trusted_pointer_type(tag_range);
        let table: *mut TrustedPointerTable = if use_shared_table {
            (*this).base.shared_trusted_pointer_table
        } else {
            (*this).base.trusted_pointer_table
        };
        let space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864> = if use_shared_table {
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).base.heap))
        } else {
            Heap::trusted_pointer_space((*this).base.heap)
        };
        TrustedPointerTable::mark(table, space, handle);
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
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static FULL_MARKING_VISITOR_BASE_CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBaseVtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBaseVtable::<ConcurrentMarkingVisitor> {
        destroy: FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::destroy,
        delete: |p0| unsafe {
            FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointers_compressed_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_instruction_stream_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_custom_weak_pointers(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_pointer_compressed_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_code_target(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_embedded_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_external_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_cpp_heap_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_trusted_pointer_table_entry(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::visit_map_pointer(
                p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static FULL_MARKING_VISITOR_BASE_MAIN_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBaseVtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBaseVtable::<MainMarkingVisitor> {
        destroy: FullMarkingVisitorBase::<MainMarkingVisitor>::destroy,
        delete: |p0| unsafe {
            FullMarkingVisitorBase::<MainMarkingVisitor>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointers(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointers_compressed_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_instruction_stream_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_custom_weak_pointers(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_pointer_compressed_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_code_target(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_embedded_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_external_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_cpp_heap_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_trusted_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
                TrustedPointerMode::from_raw(p3),
            )
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_protected_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_trusted_pointer_table_entry(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_js_dispatch_table_entry(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::visit_map_pointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub trait RecordSlot<TSlot, const RECORD_YOUNG: u8, const N: bool>: Sized {
    unsafe fn record_slot(this: *mut Self, object: TaggedHeapObject, slot: TSlot, target: TaggedHeapObject);
}

pub trait RecordRelocSlot: Sized {
    unsafe fn record_reloc_slot(
        this: *mut Self,
        host: Tagged<InstructionStream>,
        rinfo: *mut RelocInfo,
        target: TaggedHeapObject,
    );
}

impl<ConcreteVisitor: Copy> VisitExternalPointer for MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_external_pointer(this, host, slot)
    }
}

impl<ConcreteVisitor: Copy> VisitCppHeapPointer for MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_cpp_heap_pointer(this, host, slot)
    }
}

impl<ConcreteVisitor: Copy> VisitTrustedPointer for MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_trusted_pointer(this, host, slot, mode)
    }
}

impl<ConcreteVisitor: Copy> VisitTrustedPointerTableEntry for MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_trusted_pointer_table_entry(this, host, slot)
    }
}

impl<ConcreteVisitor: Copy> VisitJsDispatchTableEntry for MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        MarkingVisitorBase::<ConcreteVisitor>::visit_js_dispatch_table_entry(this, host, handle)
    }
}

pub trait VisitJsFunction: Sized {
    unsafe fn visit_js_function(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSFunction>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

pub trait VisitSharedFunctionInfo: Sized {
    unsafe fn visit_shared_function_info(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<SharedFunctionInfo>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

pub const MAX_QUEUED_WORKLIST_ITEMS: usize = 8;

pub trait VisitJsWeakRef: Sized {
    unsafe fn visit_js_weak_ref(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<JSWeakRef>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

pub trait VisitWeakCell: Sized {
    unsafe fn visit_weak_cell(
        this: *mut Self,
        map: Tagged<Map>,
        object: Tagged<WeakCell>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize;
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/marking_visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
