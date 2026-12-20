// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/scavenger.cc, src/heap/scavenger.h

use crate::include::v8_callbacks::crash_key_size;
use crate::include::v8_internal::{MB, TagRange, kArrayBufferExtensionTag};
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle, JobHandle_vtable, JobTask, Platform, Platform_vtable, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort___wrap_iter_pair_usize_usize_ptr;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_usize_0,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_fn_667c0, __Cr_function_fn_e5c12};
use crate::lib::__hash_table::{__hash_const_iterator_938d, __hash_iterator, __hash_iterator_7535, __hash_node_3bf9};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_usize_usize_ptr,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_JobHandle, unique_ptr_QuarantinedPageSweeper,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair, pair_0cf4, pair_b12d};
use crate::lib::__vector::vector::{
    PinnedObjects, vector_4946, vector_6a07, vector_b750, vector_pair_usize_usize, vector_unique_ptr_Scavenger,
};
use crate::lib::source_location::{
    __Cr_source_location___impl_value_ca912, __Cr_source_location___impl_value_d88da, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_5a3f,
    unordered_map_9342, unordered_map_MemoryChunk_ptr_0661,
};
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_cba87};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::code_memory_access::{ThreadIsolation, WritableJitAllocation, WritableJitPage};
use crate::src::common::globals::{
    AllocationSpace, GarbageCollector, NEW_LO_SPACE, NEW_SPACE, OLD_SPACE, SHARED_SPACE, TrustedPointerMode,
    compaction_space_kind, garbage_collector, kRelaxedLoad, kRelaxedStore, kTaggedSize, thread_kind,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_JobTask_0, make_unique_ScavengerJobTask_8024, make_unique_Scavenger_0,
};
use crate::src::copies::lib::tuple::{get_0_17f7, get_1_e628, get_2_58fe};
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::array_buffer_sweeper::{
    ArrayBufferSweeper, array_buffer_sweeper_sweeping_type, array_buffer_sweeper_treat_all_young_as_promoted,
};
use crate::src::heap::base::basic_slot_set::{KEEP_SLOT, REMOVE_SLOT, SlotCallbackResult};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::base::worklist::{
    Worklist, Worklist_Local, Worklist_Tagged_EphemeronHashTable_128, Worklist_Tagged_EphemeronHashTable_128_Local,
    Worklist_Tagged_JSWeakRef_64, Worklist_Tagged_JSWeakRef_64_Local, Worklist_Tagged_WeakCell_64,
    Worklist_Tagged_WeakCell_64_Local,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::conservative_stack_visitor::ConservativeStackVisitorBase;
use crate::src::heap::ephemeron_remembered_set::EphemeronRememberedSet;
use crate::src::heap::evacuation_allocator::EvacuationAllocator;
use crate::src::heap::free_list::kDoNotLinkCategory;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope};
use crate::src::heap::heap::{
    ClearStaleLeftTrimmedPointerVisitor, Heap, Heap_StackScanMode, WeakObjectRetainer, heap_iterate_roots_mode,
    heap_stack_scan_mode,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{HeapVisitor, MaybeObjectSize, NewSpaceVisitor};
use crate::src::heap::index_generator::IndexGenerator;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::{LargeObjectSpace, NewLargeObjectSpace, OldLargeObjectSpace};
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::{MutablePage, OLD_TO_NEW};
use crate::src::heap::new_spaces::{NewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldGenerationMemoryChunkIterator, OldSpace, PagedSpaceBase};
use crate::src::heap::parallel_work_item::ParallelWorkItem;
use crate::src::heap::remembered_set::{RememberedSet, UpdateTypedSlotHelper};
use crate::src::heap::slot_set::SlotType;
use crate::src::heap::spaces::{PageIteratorImpl, Space, Space_vtable};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock, ZapValue};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, GCSafeCast, SbxCast_MutablePage_BasePage, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::ArrayBufferExtension;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::map::{
    Map, ObjectFields, kVisitSeqOneByteString, kVisitSeqTwoByteString, kVisitShortcutCandidate, kVisitThinString,
    object_fields,
};
use crate::src::objects::map_word::MapWord;
use crate::src::objects::maybe_object::{
    UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot, UpdateHeapObjectReferenceSlot_FullHeapObjectSlot,
};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullHeapObjectSlot, FullMaybeObjectSlot, FullObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_CompressedObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8,
    TrustedPointerSlot, internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String_, ThinString};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{HeapObjectReference, Union_Symbol_JSReceiver_Undefined};
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::compactible_external_entity_table::evacuate_mark_mode;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::utils::utils::{PrintIsolate, TimedScope};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_i32_Hash_i32_e113};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
    raw_hash_set_FlatHashSetPolicy_i32_iterator,
};

pub unsafe fn AddToRememberedSet<const kType: u32, const N: usize>(
    heap: *const Heap,
    host: Tagged_HeapObject,
    slot: usize,
) {
    let chunk = MemoryChunk::FromHeapObject_HeapObject(host);
    let page = SbxCast_MutablePage_BasePage(
        MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate(heap)),
        SourceLocation::CurrentIfDebug(),
    );
    RememberedSet::<kType>::internal_Insert_MutablePage_ptr_usize_95_e484f::<N>(page, MemoryChunk::Offset(chunk, slot));
}

pub unsafe fn HeapObjectWillBeOld(heap: *const Heap, object: Tagged_HeapObject) -> bool {
    if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
        return true;
    }
    if HeapLayout::InAnyLargeSpace(object) {
        return true;
    }
    if HeapLayout::IsSelfForwarded(object)
        && BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), object))
    {
        return true;
    }
    false
}

#[inline(always)]
pub unsafe fn IsUnscavengedHeapObject(object: Tagged_Object) -> bool {
    Heap::InFromPage(object)
        && !HeapObject::map_word_RelaxedLoadTag(
            Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
            kRelaxedLoad,
        )
        .IsForwardingAddress()
}

pub unsafe fn IsUnscavengedHeapObjectSlot(heap: *mut Heap, p: FullObjectSlot) -> bool {
    IsUnscavengedHeapObject(p.op_deref())
}

pub unsafe fn IsUnscavengedHeapObjectSlot_plain(p0: *mut Heap, p1: usize) -> bool {
    IsUnscavengedHeapObjectSlot(p0, rt::same_bytes(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor {
    pub _empty: u8,
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn Process(
        heap: *mut Heap,
        js_weak_refs: *mut Worklist_Tagged_JSWeakRef_64,
        weak_cells: *mut Worklist_Tagged_WeakCell_64,
    ) {
        let mut weak_object_retainer = ScavengerWeakObjectsProcessor_Retainer::new(heap);
        // Iterate the weak list of dirty finalization registries. Dead registries
        // are dropped from the list, and addresses of live scavenged registries are
        // updated.
        Heap::ProcessDirtyJSFinalizationRegistries(heap, &raw mut weak_object_retainer as *mut WeakObjectRetainer);
        // Clear the target field of JSWeakRef if the target is dead.
        Self::ProcessJSWeakRefs(heap, js_weak_refs);
        // For each WeakCell:
        // 1) If the target is dead, clear the target field, mark the finalization
        // registry as dirty, and schedule it to be cleaned up (in a task). 2) If
        // the unregister token is dead, clear the token field and remove the cell
        // from the registry's token-to-cell map.
        Self::ProcessWeakCells(heap, weak_cells);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_Retainer {
    pub base: WeakObjectRetainer,
    pub heap_: *const Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_Retainer_vtable {
    pub destroy: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer),
    pub delete: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer),
    pub RetainAs: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer, usize) -> Tagged_Object,
    pub ShouldRecordSlots: unsafe fn(*const ScavengerWeakObjectsProcessor_Retainer) -> bool,
    pub RecordSlot: unsafe fn(*mut ScavengerWeakObjectsProcessor_Retainer, usize, usize, usize),
}

pub static ScavengerWeakObjectsProcessor_Retainer_VTABLE: rt::Const<(
    rt::VTable<ScavengerWeakObjectsProcessor_Retainer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerWeakObjectsProcessor_Retainer_vtable {
        destroy: ScavengerWeakObjectsProcessor_Retainer::dtor,
        delete: |p0| unsafe {
            ScavengerWeakObjectsProcessor_Retainer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RetainAs: |p0, p1| unsafe { ScavengerWeakObjectsProcessor_Retainer::RetainAs(p0, rt::same_bytes(p1)) },
        ShouldRecordSlots: ScavengerWeakObjectsProcessor_Retainer::ShouldRecordSlots,
        RecordSlot: |p0, p1, p2, p3| unsafe {
            ScavengerWeakObjectsProcessor_Retainer::RecordSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
    },
},));

impl ScavengerWeakObjectsProcessor_Retainer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakObjectRetainer::dtor(this as *mut WeakObjectRetainer); }

    #[inline]
    pub unsafe fn new(heap: *const Heap) -> Self {
        let mut this = Self { base: WeakObjectRetainer::new(), heap_: heap };
        this.base.vptr = &raw const ScavengerWeakObjectsProcessor_Retainer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn RetainAs(this: *mut Self, object: Tagged_Object) -> Tagged_Object {
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(heap_object.base)) {
            return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
        }
        if !Heap::InFromPage_Tagged_HeapObject(heap_object) {
            return object;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(heap_object.op_arrow(), kRelaxedLoad);
        let retained_as = map_word.ToForwardingAddress(heap_object);
        Tagged_Object::new_TaggedImpl_1_usize(retained_as.base)
    }

    #[inline]
    pub unsafe fn ShouldRecordSlots(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn RecordSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        object: Tagged_HeapObject,
    ) {
        // `JSFinalizationRegistry` objects are generally long living and thus are
        // unlikely to be young.
        if HeapObjectWillBeOld((*this).heap_, host) && !HeapObjectWillBeOld((*this).heap_, object) {
            AddToRememberedSet::<0, 0>((*this).heap_, host, slot.base.address());
        }
    }
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_0dd2e(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object = map_word.ToForwardingAddress(object);
                // `host` is younger than `object`, but in rare cases
                // `host` could be promoted to old gen while `object` remains in
                // young gen. For such cases a write barrier is needed to update the
                // old-to-new remembered set.
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet::<0, 0>(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet::<3, 3>(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_b1963(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object = map_word.ToForwardingAddress(object);
                // `host` is younger than `object`, but in rare cases
                // `host` could be promoted to old gen while `object` remains in
                // young gen. For such cases a write barrier is needed to update the
                // old-to-new remembered set.
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet::<0, 0>(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet::<3, 3>(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_2393b(
        heap: *const Heap,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        dead_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253,
    ) {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if Heap::InFromPage_Tagged_HeapObject(object) {
            if IsUnscavengedHeapObject(Tagged_Object::new_TaggedImpl_1_usize(object.base)) {
                // The object is dead.
                ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253::call(&raw const dead_callback, host, object);
            } else {
                // The object is alive.
                let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
                let new_object = map_word.ToForwardingAddress(object);
                // `host` is younger than `object`, but in rare cases
                // `host` could be promoted to old gen while `object` remains in
                // young gen. For such cases a write barrier is needed to update the
                // old-to-new remembered set.
                slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
                if HeapObjectWillBeOld(heap, host) {
                    if !HeapObjectWillBeOld(heap, new_object) {
                        AddToRememberedSet::<0, 0>(heap, host, slot.base.address());
                    } else if HeapLayout::InWritableSharedSpace(new_object) {
                        AddToRememberedSet::<3, 3>(heap, host, slot.base.address());
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ProcessJSWeakRefs(heap: *mut Heap, js_weak_refs: *mut Worklist_Tagged_JSWeakRef_64) {
        let on_dead_target_callback = ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda { heap };
        let mut local_js_weak_refs = Worklist_Tagged_JSWeakRef_64_Local::new(js_weak_refs);
        let _local_js_weak_refs = rt::guard(&raw mut local_js_weak_refs);
        let mut js_weak_ref = internal_Tagged_c3d49::<JSWeakRef, Tagged_HeapObject>::new();
        while Worklist_Tagged_JSWeakRef_64_Local::Pop(&raw mut local_js_weak_refs, &raw mut js_weak_ref) {
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_0dd2e(
                heap,
                js_weak_ref.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                ),
                on_dead_target_callback,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessor_ProcessJSWeakRefs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, p2: Tagged_HeapObject) {
        JSWeakRef::set_target(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSWeakRef>(
                host,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<
                Undefined,
            >(ReadOnlyRoots::new_Isolate_ptr(Heap::isolate((*this).heap)).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
    }
}

impl ScavengerWeakObjectsProcessor {
    #[inline]
    pub unsafe fn ProcessWeakCells(heap: *mut Heap, weak_cells: *mut Worklist_Tagged_WeakCell_64) {
        let on_slot_updated_callback = ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 { heap };
        let on_dead_target_callback =
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 { heap, on_slot_updated_callback };
        let on_dead_unregister_token_callback =
            ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 { heap, on_slot_updated_callback };
        let mut local_weak_cells = Worklist_Tagged_WeakCell_64_Local::new(weak_cells);
        let _local_weak_cells = rt::guard(&raw mut local_weak_cells);
        let mut weak_cell = internal_Tagged_c3d49::<WeakCell, Tagged_HeapObject>::new();
        while Worklist_Tagged_WeakCell_64_Local::Pop(&raw mut local_weak_cells, &raw mut weak_cell) {
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_b1963(
                heap,
                weak_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                ),
                on_dead_target_callback,
            );
            Self::internal_ProcessField_Lambda_Heap_ptr_Tagged_HeapObject_CompressedObjectSlot_2393b(
                heap,
                weak_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
                ),
                on_dead_unregister_token_callback,
            );
        }
        Heap::PostFinalizationRegistryCleanupTaskIfNeeded(heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 {
    pub heap: *mut Heap,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        if HeapObjectWillBeOld((*this).heap, object) && !HeapObjectWillBeOld((*this).heap, target) {
            AddToRememberedSet::<0, 0>((*this).heap, object, slot.base.address());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_232 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, p2: Tagged_HeapObject) {
        let weak_cell = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakCell>(
            host,
            SourceLocation::CurrentIfDebug(),
        );
        // The WeakCell is liove but its value is dead. WeakCell retains the
        // JSFinalizationRegistry, so it's also guaranteed to be live.
        let finalization_registry =
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
                WeakCell::finalization_registry(weak_cell.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
        if !JSFinalizationRegistry::scheduled_for_cleanup(finalization_registry.op_arrow()) {
            {
                rt::temp!(t_1, __Cr_function_fn_667c0);
                Heap::EnqueueDirtyJSFinalizationRegistry(
                    (*this).heap,
                    finalization_registry,
                    {
                        __Cr_function_fn_667c0::__Cr_ctor_Lambda_void_Lambda_647_8950d(
                            t_1.p(),
                            (*this).on_slot_updated_callback,
                        );
                        t_1.live()
                    },
                    SKIP_WRITE_BARRIER_FOR_GC,
                );
            }
        }
        // We're modifying the pointers in WeakCell and JSFinalizationRegistry
        // during GC; thus we need to record the slots it writes. The normal
        // write barrier is not enough, since it's disabled before GC.
        WeakCell::internal_Nullify_Lambda_Isolate_ptr_Lambda_306_ac363(
            weak_cell.op_arrow(),
            Heap::isolate((*this).heap),
            (*this).on_slot_updated_callback,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 {
    pub heap: *mut Heap,
    pub on_slot_updated_callback: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
}

impl ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_253 {
    #[inline]
    pub unsafe fn call(this: *const Self, host: Tagged_HeapObject, dead_unregister_token: Tagged_HeapObject) {
        let weak_cell = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WeakCell>(
            host,
            SourceLocation::CurrentIfDebug(),
        );
        // The unregister token is dead. Remove any corresponding entries in
        // the key map. Multiple WeakCell with the same token will have all
        // their unregister_token field set to undefined when processing the
        // first WeakCell. Like above, we're modifying pointers during GC, so
        // record the slots.
        let finalization_registry =
            internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
                WeakCell::finalization_registry(weak_cell.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
        JSFinalizationRegistry::internal_RemoveUnregisterToken_Lambda_Tagged_HeapObject_Isolate_ptr_RemoveUnregisterT_5c5b1(finalization_registry.op_arrow(), dead_unregister_token, Heap::isolate((*this).heap), JSFinalizationRegistry::kKeepMatchedCellsInRegistry, (*this).on_slot_updated_callback, SKIP_WRITE_BARRIER_FOR_GC);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger {
    pub heap_: *mut Heap,
    pub local_empty_chunks_: Worklist_Local<*mut MutablePage, 64>,
    pub local_copied_list_: Worklist_Local<Scavenger_ScavengedObjectListEntry, 256>,
    pub local_promoted_list_: Worklist_Local<Scavenger_ScavengedObjectListEntry, 256>,
    pub local_ephemeron_table_list_: Worklist_Tagged_EphemeronHashTable_128_Local,
    pub local_js_weak_refs_list_: Worklist_Tagged_JSWeakRef_64_Local,
    pub local_weak_cells_list_: Worklist_Tagged_WeakCell_64_Local,
    pub local_ephemeron_remembered_set_: unordered_map_5a3f,
    pub local_surviving_new_large_objects_: unordered_map_9342,
    pub copied_size_: usize,
    pub promoted_size_: usize,
    pub allocator_: EvacuationAllocator,
    pub rng_: __Cr_optional_15d95<RandomNumberGenerator>,
    pub is_logging_: bool,
    pub shared_string_table_: bool,
    pub mark_shared_heap_: bool,
    pub shortcut_strings_: bool,
    pub should_handle_weak_objects_weakly_: bool,
    pub promote_all_young_objects_: bool,
}

impl rt::Destroy for Scavenger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Scavenger) { Scavenger::dtor(this) }
}

impl Scavenger {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        EvacuationAllocator::dtor(&raw mut (*this).allocator_);
        unordered_map_9342::__Cr_dtor_0fbf7(&raw mut (*this).local_surviving_new_large_objects_);
        unordered_map_5a3f::__Cr_dtor_63646(&raw mut (*this).local_ephemeron_remembered_set_);
        Worklist_Tagged_WeakCell_64_Local::dtor(&raw mut (*this).local_weak_cells_list_);
        Worklist_Tagged_JSWeakRef_64_Local::dtor(&raw mut (*this).local_js_weak_refs_list_);
        Worklist_Tagged_EphemeronHashTable_128_Local::dtor(&raw mut (*this).local_ephemeron_table_list_);
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::dtor(&raw mut (*this).local_promoted_list_);
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::dtor(&raw mut (*this).local_copied_list_);
        Worklist_Local::<*mut MutablePage, 64>::dtor(&raw mut (*this).local_empty_chunks_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengedObjectListEntry {
    pub heap_object: Tagged_HeapObject,
    pub map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub size: StrongAlias<HeapObjectSizeTag, u32>,
}

impl Scavenger_ScavengedObjectListEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            heap_object: Tagged_HeapObject::new(),
            map: internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new(),
            size: rt::zeroed!(StrongAlias<HeapObjectSizeTag, u32>),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).heap_object = (*p1).heap_object;
        (*this).map = (*p1).map;
        (*this).size = (*p1).size;
        this
    }
}

impl Scavenger {
    #[inline]
    pub unsafe fn bytes_copied(this: *const Self) -> usize { (*this).copied_size_ }

    #[inline]
    pub unsafe fn bytes_promoted(this: *const Self) -> usize { (*this).promoted_size_ }

    #[inline]
    pub unsafe fn promote_all_young_objects(this: *const Self) -> bool { (*this).promote_all_young_objects_ }
}

pub type Scavenger_PromotionHeapChoice = u32;
impl Scavenger {
    pub const kPromoteIntoLocalHeap: Scavenger_PromotionHeapChoice = 0;
    pub const kPromoteIntoSharedHeap: Scavenger_PromotionHeapChoice = 1;

    /// Number of objects to process before interrupting for potentially waking
    /// up other tasks.
    pub const kInterruptThreshold: i32 = 128;

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap_ }

    #[inline(always)]
    pub unsafe fn ShouldHandleWeakObjectsWeakly(this: *const Self) -> bool {
        (*this).should_handle_weak_objects_weakly_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase<ConcreteVisitor, const kExpectedObjectAge: i32> {
    pub base: NewSpaceVisitor<ConcreteVisitor>,
    pub scavenger_: *mut Scavenger,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerObjectVisitorBase_vtable<ConcreteVisitor, const kExpectedObjectAge: i32> {
    pub destroy: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>),
    pub delete: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>),
    pub VisitPointers:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize, usize),
    pub VisitPointers_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize, usize),
    pub VisitInstructionStreamPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitCustomWeakPointers:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitCustomWeakPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitEphemeron:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, i32, usize, usize),
    pub VisitCodeTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, *mut RelocInfo),
    pub VisitExternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, *mut RelocInfo),
    pub VisitInternalReference:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, *mut RelocInfo),
    pub VisitOffHeapTarget:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, *mut RelocInfo),
    pub VisitExternalPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitTrustedPointer: unsafe fn(
        *mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>,
        usize,
        TrustedPointerSlot,
        TrustedPointerMode,
    ),
    pub VisitProtectedPointer:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitProtectedPointer_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, u32),
    pub VisitJSDispatchTableEntry_2:
        unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>, usize),
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_vtable<ScavengerCopiedObjectVisitor, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_vtable::<ScavengerCopiedObjectVisitor, 1> {
        destroy: ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_dtor_aae85,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_dtor_aae85(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0b759(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_05ece(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitInstructionStreamPointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0426f(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitCodeTarget(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitEmbeddedPointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitMapPointer(
                p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1> {
    #[inline]
    pub unsafe fn internal_dtor_aae85(this: *mut Self) {
        NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::internal_dtor_9c202(
            this as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_new_Scavenger_ptr_8dfb4(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::internal_new_Isolate_ptr_208c9(Heap::isolate(
                Scavenger::heap(scavenger),
            )),
            scavenger_: scavenger,
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerObjectVisitorBase_ScavengerCopiedObjectVisitor_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0b759(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_960db(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_05ece(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_91948(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0426f(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        if Scavenger::ShouldHandleWeakObjectsWeakly((*this).scavenger_) {
            return;
        }
        // Strongify the weak pointers.
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_960db(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
    ) {
        let handle = slot.Relaxed_LoadHandle();
        let heap = Scavenger::heap((*this).scavenger_);
        let table = Isolate::external_pointer_table(Heap::isolate(heap));
        // For survivor objects, mark their EPT entries when they are
        // copied. Scavenger then sweeps the young EPT space at the end of
        // collection, reclaiming unmarked EPT entries.
        ExternalPointerTable::Mark(
            table,
            Heap::young_external_pointer_space(heap),
            handle,
            slot.base.address(),
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().op_eq(TagRange::new(kArrayBufferExtensionTag)) {
                ExternalPointerTable::Get(table, handle, TagRange::new(kArrayBufferExtensionTag))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::YoungMark(array_buffer_extension);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_fc993(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordJSWeakRefIfNeeded_1((*this).scavenger_, object);
        HeapVisitor::<ScavengerCopiedObjectVisitor>::internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_46db6(&raw mut (*(this as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_98407(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordWeakCellIfNeeded_1((*this).scavenger_, object);
        HeapVisitor::<ScavengerCopiedObjectVisitor>::internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_97997(&raw mut (*(this as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_91948(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object = HeapVisitor::<ScavengerCopiedObjectVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(&raw const (*this).base.base.base, slot);
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(*__Cr_optional_15d95::<
                        Tagged_Object,
                    >::__Cr_op_deref_const_d5249(
                        &raw const optional_object
                    ));
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    ScavengerCopiedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerCopiedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_960db(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor::<ScavengerCopiedObjectVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        &raw const (*this).base.base.base,
                        slot,
                    );
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                        &raw mut heap_object,
                    )
                {
                    ScavengerCopiedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerCopiedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }
}

pub static ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_VTABLE: rt::Const<(
    rt::VTable<ScavengerObjectVisitorBase_vtable<ScavengerPromotedObjectVisitor, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerObjectVisitorBase_vtable::<ScavengerPromotedObjectVisitor, 0> {
        destroy: ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_dtor_f2358,
        delete: |p0| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_dtor_f2358(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_35cfa(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_50539(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitInstructionStreamPointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_edd90(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::VisitEphemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitCodeTarget: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitCodeTarget(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitEmbeddedPointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitExternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitInternalReference: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitOffHeapTarget: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitExternalPointer: |p0, p1, p2| unsafe {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitMapPointer(
                p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0> {
    #[inline]
    pub unsafe fn internal_dtor_f2358(this: *mut Self) {
        NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::internal_dtor_04559(
            this as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_new_Scavenger_ptr_4a45f(scavenger: *mut Scavenger) -> Self {
        let mut this = Self {
            base: NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::internal_new_Isolate_ptr_913c7(Heap::isolate(
                Scavenger::heap(scavenger),
            )),
            scavenger_: scavenger,
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerObjectVisitorBase_ScavengerPromotedObjectVisitor_0_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_35cfa(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_6da4b(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_50539(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_5b6e9(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_edd90(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        if Scavenger::ShouldHandleWeakObjectsWeakly((*this).scavenger_) {
            return;
        }
        // Strongify the weak pointers.
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_6da4b(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
    ) {
        let mut handle = slot.Relaxed_LoadHandle();
        let heap = Scavenger::heap((*this).scavenger_);
        let table = Isolate::external_pointer_table(Heap::isolate(heap));
        // When promoting, we evacuate the entry from new to old space.
        // Entries in the young EPT space are allocated unmarked and Scavenger
        // never runs during incremental marking, so the entry must be unmarked.
        handle = ExternalPointerTable::Evacuate(
            table,
            Heap::young_external_pointer_space(heap),
            Heap::old_external_pointer_space(heap),
            handle,
            slot.base.address(),
            evacuate_mark_mode::kLeaveUnmarked,
            slot.tag_range(),
        );
        let array_buffer_extension: *mut ArrayBufferExtension =
            if slot.tag_range().op_eq(TagRange::new(kArrayBufferExtensionTag)) {
                ExternalPointerTable::Get(table, handle, TagRange::new(kArrayBufferExtensionTag))
                    as *mut ArrayBufferExtension
            } else {
                std::ptr::null_mut::<ArrayBufferExtension>()
            };
        if !array_buffer_extension.is_null() {
            ArrayBufferExtension::YoungMarkPromoted(array_buffer_extension);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_1a8f1(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordJSWeakRefIfNeeded_0((*this).scavenger_, object);
        HeapVisitor::<ScavengerPromotedObjectVisitor>::internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_26517(&raw mut (*(this as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_be645(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
        maybe_size: MaybeObjectSize,
    ) -> usize {
        Scavenger::RecordWeakCellIfNeeded_0((*this).scavenger_, object);
        HeapVisitor::<ScavengerPromotedObjectVisitor>::internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_5af38(&raw mut (*(this as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>)).base.base, map, object, maybe_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_5b6e9(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object = HeapVisitor::<ScavengerPromotedObjectVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(&raw const (*this).base.base.base, slot);
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(*__Cr_optional_15d95::<
                        Tagged_Object,
                    >::__Cr_op_deref_const_d5249(
                        &raw const optional_object
                    ));
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    ScavengerPromotedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerPromotedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_6da4b(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object = HeapVisitor::<ScavengerPromotedObjectVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(&raw const (*this).base.base.base, slot);
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                // Treat weak references as strong.
                if object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                        &raw mut heap_object,
                    )
                {
                    ScavengerPromotedObjectVisitor::HandleSlot_CompressedHeapObjectSlot(
                        this as *mut ScavengerPromotedObjectVisitor,
                        host,
                        CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }
}

impl<ConcreteVisitor: Copy, const kExpectedObjectAge: i32>
    ScavengerObjectVisitorBase<ConcreteVisitor, kExpectedObjectAge>
{
    #[inline(always)]
    pub unsafe fn UsePrecomputedObjectSize() -> bool { true }

    #[inline(always)]
    pub unsafe fn Cast<T: Copy>(
        object: Tagged_HeapObject,
        heap: *const Heap,
    ) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        GCSafeCast::<T>(Tagged_Object::new_TaggedImpl_1_usize(object.base), heap)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCopiedObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerCopiedObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerCopiedObjectVisitor, usize),
}

pub static ScavengerCopiedObjectVisitor_VTABLE: rt::Const<(rt::VTable<ScavengerCopiedObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerCopiedObjectVisitor_vtable {
            destroy: ScavengerCopiedObjectVisitor::dtor,
            delete: |p0| unsafe {
                ScavengerCopiedObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0b759(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_05ece(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0426f(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(p0 as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl ScavengerCopiedObjectVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScavengerObjectVisitorBase::<Self, 1>::internal_dtor_aae85(this as *mut ScavengerObjectVisitorBase<Self, 1>);
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this =
            Self { base: ScavengerObjectVisitorBase::<Self, 1>::internal_new_Scavenger_ptr_8dfb4(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerCopiedObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        // Register table with the scavenger, so it can take care of the weak keys
        // later. This allows to only iterate the tables' values, which are treated
        // as strong independently of whether the key is live.
        Scavenger::AddEphemeronHashTable((*this).base.scavenger_, table);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let value_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i) as u32,
            );
            ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, table.base, value_slot);
            InternalIndex::op_inc(&raw mut begin_1);
        }
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSizeFromMap(
            table.op_arrow() as *const HeapObject,
            map,
        )) as usize
    }

    #[inline(always)]
    pub unsafe fn HandleSlot_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(heap_object) {
            Scavenger::ScavengeObject_CompressedHeapObjectSlot_0((*this).base.scavenger_, slot, heap_object);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor {
    pub base: ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerPromotedObjectVisitor_vtable {
    pub destroy: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub delete: unsafe fn(*mut ScavengerPromotedObjectVisitor),
    pub VisitPointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ScavengerPromotedObjectVisitor, usize),
}

pub static ScavengerPromotedObjectVisitor_VTABLE: rt::Const<(rt::VTable<ScavengerPromotedObjectVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScavengerPromotedObjectVisitor_vtable {
            destroy: ScavengerPromotedObjectVisitor::dtor,
            delete: |p0| unsafe {
                ScavengerPromotedObjectVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_35cfa(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_50539(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitInstructionStreamPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitCustomWeakPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_edd90(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ScavengerPromotedObjectVisitor::VisitEphemeron(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitCodeTarget(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitEmbeddedPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(p0 as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitTrustedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitMapPointer(
                    p0 as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },));

impl ScavengerPromotedObjectVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScavengerObjectVisitorBase::<Self, 0>::internal_dtor_f2358(this as *mut ScavengerObjectVisitorBase<Self, 0>);
    }

    #[inline]
    pub unsafe fn new(scavenger: *mut Scavenger) -> Self {
        let mut this =
            Self { base: ScavengerObjectVisitorBase::<Self, 0>::internal_new_Scavenger_ptr_4a45f(scavenger) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ScavengerPromotedObjectVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline(always)]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        obj: Tagged_HeapObject,
        entry: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    ) {
        ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, obj, value);
        if HeapLayout::InYoungGeneration(key.op_deref()) {
            // We cannot check the map here, as it might be a large object.
            Scavenger::RememberPromotedEphemeron(
                (*this).base.scavenger_,
                internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj),
                entry,
            );
        } else {
            ObjectVisitor::VisitPointer(&raw mut (*this).base.base.base.base.base.base, obj, key);
        }
    }

    #[inline(always)]
    pub unsafe fn HandleSlot_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        mut target: Tagged_HeapObject,
    ) {
        if Heap::InFromPage_Tagged_HeapObject(target) {
            let result = Scavenger::ScavengeObject_CompressedHeapObjectSlot_0((*this).base.scavenger_, slot, target);
            slot.op_deref()
                .base
                .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut target,
                );
            if result == KEEP_SLOT {
                // Sweeper is stopped during scavenge, so we can directly
                // insert into its remembered set here.
                AddToRememberedSet::<0, 0>((*this).base.base.base.base.heap_, host, slot.base.address());
                return;
            }
        }
        if HeapLayout::InWritableSharedSpace(target) {
            AddToRememberedSet::<3, 3>((*this).base.base.base.base.heap_, host, slot.base.address());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask {
    pub base: JobTask,
    pub heap_: *mut Heap,
    pub scavengers_: *mut vector_unique_ptr_Scavenger,
    pub old_to_new_chunks_: vector_b750,
    pub remaining_memory_chunks_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub generator_: IndexGenerator,
    pub copied_list_: *const Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    pub promoted_list_: *const Worklist<Scavenger_ScavengedObjectListEntry, 256>,
    pub trace_id_: usize,
    pub estimate_concurrency_: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerJobTask_vtable {
    pub destroy: unsafe fn(*mut ScavengerJobTask),
    pub delete: unsafe fn(*mut ScavengerJobTask),
    pub Run: unsafe fn(*mut ScavengerJobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ScavengerJobTask, usize) -> usize,
}

pub static ScavengerJobTask_VTABLE: rt::Const<(rt::VTable<ScavengerJobTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerJobTask_vtable {
        destroy: ScavengerJobTask::dtor,
        delete: |p0| unsafe {
            ScavengerJobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ScavengerJobTask::Run,
        GetMaxConcurrency: ScavengerJobTask::GetMaxConcurrency,
    },
},));

impl ScavengerJobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ScavengerJobTask_VTABLE.0.0.slots as *const rt::Table;
        IndexGenerator::dtor(&raw mut (*this).generator_);
        vector_b750::__Cr_dtor_6810b(&raw mut (*this).old_to_new_chunks_);
        JobTask::dtor(this as *mut JobTask);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        scavengers: *mut vector_unique_ptr_Scavenger,
        old_to_new_chunks: *mut vector_b750,
        copied_list: *const Worklist<Scavenger_ScavengedObjectListEntry, 256>,
        promoted_list: *const Worklist<Scavenger_ScavengedObjectListEntry, 256>,
        estimate_concurrency: *mut __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    ) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr = &raw const ScavengerJobTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).scavengers_ = scavengers;
        (*this).old_to_new_chunks_ = vector_b750::__Cr_new_T_8c437(old_to_new_chunks);
        (*this).remaining_memory_chunks_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(vector_b750::size(
                &raw const (*this).old_to_new_chunks_,
            ));
        IndexGenerator::ctor(&raw mut (*this).generator_, vector_b750::size(&raw const (*this).old_to_new_chunks_));
        (*this).copied_list_ = copied_list;
        (*this).promoted_list_ = promoted_list;
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize;
        (*this).estimate_concurrency_ = estimate_concurrency;
    }

    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            (*this).estimate_concurrency_ as *mut __Cr___atomic_base_b8bb1<usize>,
            1,
            memory_order_relaxed,
        );
        let scavenger = (*vector_unique_ptr_Scavenger::op_index(
            (*this).scavengers_,
            ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate) as usize,
        ))
        .get();
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_PARALLEL,
                thread_kind::kMain,
            ));
            Self::ProcessItems(this, delegate, scavenger);
        } else {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_BACKGROUND_SCAVENGE_PARALLEL,
                thread_kind::kBackground,
            ));
            Self::ProcessItems(this, delegate, scavenger);
        }
    }

    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        // We need to account for local segments held by worker_count in addition to
        // GlobalPoolSize() of copied_list_, pinned_list_ and promoted_list_.
        let wanted_num_workers = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_memory_chunks_.base.base,
            memory_order_relaxed,
        )
        .max(
            worker_count
                .wrapping_add(Worklist::<Scavenger_ScavengedObjectListEntry, 256>::Size((*this).copied_list_))
                .wrapping_add(Worklist::<Scavenger_ScavengedObjectListEntry, 256>::Size((*this).promoted_list_)),
        );
        if !Heap::ShouldUseBackgroundThreads((*this).heap_) || Heap::ShouldOptimizeForBattery((*this).heap_) {
            return wanted_num_workers.min(1);
        }
        vector_unique_ptr_Scavenger::size((*this).scavengers_).min(wanted_num_workers)
    }

    pub unsafe fn ProcessItems(this: *mut Self, delegate: *mut JobDelegate, scavenger: *mut Scavenger) {
        let mut scavenging_time: f64 = 0.0;
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut scavenging_time));
            Self::ConcurrentScavengePages(this, scavenger);
            Scavenger::Process(scavenger, delegate);
        }
        if (*v8_flags.p()).trace_parallel_scavenge.to_bool() {
            PrintIsolate(
                Heap::isolate((*this).heap_) as *mut rt::c_void,
                c"scavenge[%p]: time=%.2f copied=%zu promoted=%zu\n".as_ptr(),
                rt::va!(
                    this as *mut rt::c_void,
                    scavenging_time,
                    Scavenger::bytes_copied(scavenger),
                    Scavenger::bytes_promoted(scavenger)
                ),
            );
        }
    }

    pub unsafe fn ConcurrentScavengePages(this: *mut Self, scavenger: *mut Scavenger) {
        while __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).remaining_memory_chunks_.base.base,
            memory_order_relaxed,
        ) > 0
        {
            let mut index = IndexGenerator::GetNext(&raw mut (*this).generator_);
            if !index.__Cr_to_bool_const_b2e93() {
                return;
            }
            let mut i = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut index);
            while i < vector_b750::size(&raw const (*this).old_to_new_chunks_) {
                let work_item = vector_b750::op_index(&raw mut (*this).old_to_new_chunks_, i);
                if !ParallelWorkItem::TryAcquire(&raw mut (*work_item).first) {
                    break;
                }
                Scavenger::ScavengePage(scavenger, (*work_item).second);
                if __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
                    &raw mut (*this).remaining_memory_chunks_.base,
                    1,
                    memory_order_relaxed,
                ) <= 1
                {
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PinnedObjectEntry {
    pub address: usize,
    pub map_word: MapWord,
    pub size: StrongAlias<HeapObjectSizeTag, u32>,
    pub metadata: *mut MutablePage,
}

/// Quarantined pages must be swept before the next GC. If the next GC uses
/// conservative scanning and encounters a stale object left over from a
/// previous GC, this can result in memory corruptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper {
    pub heap_: *mut Heap,
    pub job_handle_: unique_ptr_JobHandle,
}

impl ScavengerCollector_QuarantinedPageSweeper {
    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap_: heap, job_handle_: unique_ptr_JobHandle::new_157() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::IsSweeping(this) {
            Self::FinishSweeping(this);
        }
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
    }

    #[inline]
    pub unsafe fn IsSweeping(this: *const Self) -> bool { !(*this).job_handle_.get().is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper_JobTask {
    pub base: JobTask,
    pub heap_: *mut Heap,
    pub trace_id_: usize,
    pub should_zap_: bool,
    pub pinned_objects_: PinnedObjects,
    pub is_done_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub pinned_object_per_page_: unordered_map_MemoryChunk_ptr_0661,
    pub next_page_iterator_: __hash_map_iterator<__hash_iterator<*mut __hash_node_3bf9>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable {
    pub destroy: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask),
    pub delete: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask),
    pub Run: unsafe fn(*mut ScavengerCollector_QuarantinedPageSweeper_JobTask, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ScavengerCollector_QuarantinedPageSweeper_JobTask, usize) -> usize,
}

pub static ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE: rt::Const<(
    rt::VTable<ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScavengerCollector_QuarantinedPageSweeper_JobTask_vtable {
        destroy: ScavengerCollector_QuarantinedPageSweeper_JobTask::dtor,
        delete: |p0| unsafe {
            ScavengerCollector_QuarantinedPageSweeper_JobTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ScavengerCollector_QuarantinedPageSweeper_JobTask::Run,
        GetMaxConcurrency: ScavengerCollector_QuarantinedPageSweeper_JobTask::GetMaxConcurrency,
    },
},));

impl ScavengerCollector_QuarantinedPageSweeper_JobTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE.0.0.slots as *const rt::Table;
        unordered_map_MemoryChunk_ptr_0661::__Cr_dtor_9c003(&raw mut (*this).pinned_object_per_page_);
        PinnedObjects::__Cr_dtor_6810b(&raw mut (*this).pinned_objects_);
        JobTask::dtor(this as *mut JobTask);
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        (if __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).is_done_.base,
            memory_order_relaxed,
        ) {
            0i32
        } else {
            1i32
        }) as usize
    }
}

impl ScavengerCollector {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        (*this).quarantined_page_sweeper_ = make_unique_T_712::<ScavengerCollector_QuarantinedPageSweeper>(
            ScavengerCollector_QuarantinedPageSweeper::new(heap),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_QuarantinedPageSweeper::__Cr_dtor_f6201(&raw mut (*this).quarantined_page_sweeper_);
    }
}

/// Helper class for updating weak global handles. There's no additional scavenge
/// processing required here as this phase runs after actual scavenge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor {
    pub base: RootVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesWeakRootsUpdatingVisitor_vtable {
    pub destroy: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub delete: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor),
    pub VisitRootPointers: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut GlobalHandlesWeakRootsUpdatingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const GlobalHandlesWeakRootsUpdatingVisitor) -> GarbageCollector,
}

pub static GlobalHandlesWeakRootsUpdatingVisitor_VTABLE: rt::Const<(
    rt::VTable<GlobalHandlesWeakRootsUpdatingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GlobalHandlesWeakRootsUpdatingVisitor_vtable {
        destroy: GlobalHandlesWeakRootsUpdatingVisitor::dtor,
        delete: |p0| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            GlobalHandlesWeakRootsUpdatingVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl GlobalHandlesWeakRootsUpdatingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new() };
        this.base.vptr = &raw const GlobalHandlesWeakRootsUpdatingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::UpdatePointer(this, p);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::UpdatePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn UpdatePointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.op_deref();
        // The object may be in the old generation as global handles over
        // approximates the list of young nodes. This checks also bails out for
        // Smis.
        if !HeapLayout::InYoungGeneration(object) {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        // TODO(chromium:1336158): Turn the following CHECKs into DCHECKs after
        // flushing out potential issues.
        rt::check!(Heap::InFromPage_Tagged_HeapObject(heap_object), V8_Fatal, c"Heap::InFromPage(heap_object)");
        let first_word = HeapObject::map_word_RelaxedLoadTag(heap_object.op_arrow(), kRelaxedLoad);
        rt::check!(first_word.IsForwardingAddress(), V8_Fatal, c"first_word.IsForwardingAddress()");
        let dest = first_word.ToForwardingAddress(heap_object);
        if heap_object.base.op_eq::<1>(dest.base) {
            return;
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(FullHeapObjectSlot::new_T::<FullObjectSlot>(p.base), dest);
        // The destination object should be in the "to" space. However, it could
        // also be a large string if the original object was a shortcut candidate.
    }
}

/// Remove this crashkey after chromium:1010312 is fixed.
pub static g_dump_type_crash_key_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static g_active_heap_dumps: rt::Global<usize> = rt::Global::new(0);

pub unsafe fn GetDumpTypeCrashKey() -> *mut rt::c_void {
    if GetDumpTypeCrashKey_key_guard.begin() {
        *GetDumpTypeCrashKey_key.p() = V8::AllocateCrashKey(c"dump-type".as_ptr(), crash_key_size::Size32);
        GetDumpTypeCrashKey_key_guard.end();
    }
    *GetDumpTypeCrashKey_key.p()
}

pub static GetDumpTypeCrashKey_key: rt::Global<*mut rt::c_void> = rt::Global::zeroed();

pub static GetDumpTypeCrashKey_key_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ScopedFullHeapCrashKey {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).active_ = V8::HasCrashKeyCallbacks();
        if !(*this).active_ {
            return;
        }
        let _guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_dump_type_crash_key_mutex.p())));
        let v_2 = *g_active_heap_dumps.p();
        *g_active_heap_dumps.p() = v_2.wrapping_add(1);
        if v_2 == 0 {
            V8::SetCrashKey(
                GetDumpTypeCrashKey(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"heap".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            if !(*this).active_ {
                return;
            }
            let _guard =
                rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(g_dump_type_crash_key_mutex.p())));
            *g_active_heap_dumps.p() = (*g_active_heap_dumps.p()).wrapping_sub(1);
            if *g_active_heap_dumps.p() == 0 {
                V8::SetCrashKey(
                    GetDumpTypeCrashKey(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        }
    }
}

/// A conservative stack scanning visitor implementation that:
/// 1) Filters out non-young objects, and
/// 2) Use the marking bitmap as a temporary object start bitmap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitor {
    pub base: ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungGenerationConservativeStackVisitor_vtable {
    pub destroy: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub delete: unsafe fn(*mut YoungGenerationConservativeStackVisitor),
    pub VisitPointer: unsafe fn(*mut YoungGenerationConservativeStackVisitor, *const rt::c_void),
}

impl rt::Destroy for YoungGenerationConservativeStackVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungGenerationConservativeStackVisitor) {
        YoungGenerationConservativeStackVisitor::dtor(this)
    }
}

pub static YoungGenerationConservativeStackVisitor_VTABLE: rt::Const<(
    rt::VTable<YoungGenerationConservativeStackVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungGenerationConservativeStackVisitor_vtable {
        destroy: YoungGenerationConservativeStackVisitor::dtor,
        delete: |p0| unsafe {
            YoungGenerationConservativeStackVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: |p0, p1| unsafe {
            ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::internal_VisitPointer_void_ptr_67e00(p0 as *mut ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>, p1)
        },
    },
},));

impl YoungGenerationConservativeStackVisitor {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, root_visitor: *mut RootVisitor) {
        *(this as *mut ConservativeStackVisitorBase<Self>) =
            ConservativeStackVisitorBase::<Self>::internal_new_Isolate_ptr_RootVisitor_ptr_afb3e(isolate, root_visitor);
        (*this).base.base.vptr =
            &raw const YoungGenerationConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const YoungGenerationConservativeStackVisitor_VTABLE.0.0.slots as *const rt::Table;
        let range_1 = SemiSpaceNewSpace::from_space(Heap::semi_space_new_space(Isolate::heap((*this).isolate_)));
        let mut begin_1 = SemiSpace::begin(range_1);
        let end_1 = SemiSpace::end(range_1);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            MarkingBitmap::Clear_1(MutablePage::marking_bitmap(page as *mut MutablePage));
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
        ConservativeStackVisitorBase::<Self>::internal_dtor_ed616(this as *mut ConservativeStackVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn FilterPage(chunk: *const MemoryChunk) -> bool { MemoryChunk::IsFromPage(chunk) }

    #[inline]
    pub unsafe fn FilterLargeObject(object: Tagged_HeapObject, map_word: MapWord) -> bool {
        !HeapLayout::IsSelfForwarded_MapWord(object, map_word)
    }

    #[inline]
    pub unsafe fn FilterNormalObject(object: Tagged_HeapObject, map_word: MapWord, bitmap: *mut MarkingBitmap) -> bool {
        if map_word.IsForwardingAddress() {
            return false;
        }
        MarkBit::Set_1(&mut MarkingBitmap::MarkBitFromAddress_MarkingBitmap_ptr_usize(
            bitmap,
            HeapObject::address(object.op_arrow()),
        ));
        true
    }

    #[inline]
    pub unsafe fn HandleObjectFound(object: Tagged_HeapObject, object_size: usize, bitmap: *mut MarkingBitmap) {
        let object_address = HeapObject::address(object.op_arrow());
        if object_address.wrapping_add(object_size)
            < BasePage::area_end(NormalPage::FromHeapObject(object) as *const BasePage)
        {
            MarkBit::Set_1(&mut MarkingBitmap::MarkBitFromAddress_MarkingBitmap_ptr_usize(
                bitmap,
                object_address.wrapping_add(object_size),
            ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase<ConcreteVisitor> {
    pub base: RootVisitor,
    pub heap_: *const Heap,
    pub scavenger_: *mut Scavenger,
    pub pinned_objects_: *mut PinnedObjects,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPinningVisitorBase_vtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>),
    pub VisitRootPointers: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, Root, *const i8, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, usize, usize),
    pub Synchronize: unsafe fn(*mut ObjectPinningVisitorBase<ConcreteVisitor>, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ObjectPinningVisitorBase<ConcreteVisitor>) -> GarbageCollector,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_vtable<ConservativeObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_vtable::<ConservativeObjectPinningVisitor> {
        destroy: ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_dtor_ab11c,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_dtor_ab11c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2c721(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_14047(p0, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        _of: std::marker::PhantomData,
    },
},));

impl ObjectPinningVisitorBase<ConservativeObjectPinningVisitor> {
    #[inline]
    pub unsafe fn local_dtor_ab11c(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn local_new_Heap_ptr_Scavenger_ref_PinnedObjects_ref_9e1c2(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut PinnedObjects,
    ) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            heap_: heap,
            scavenger_: scavenger,
            pinned_objects_: pinned_objects,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const ObjectPinningVisitorBase_ConservativeObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_14047(
        this: *mut Self,
        root: Root,
        description: *const i8,
        p: FullObjectSlot,
    ) {
        ConservativeObjectPinningVisitor::HandlePointer(this as *mut ConservativeObjectPinningVisitor, p);
    }

    #[inline]
    pub unsafe fn local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2c721(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            ConservativeObjectPinningVisitor::HandlePointer(this as *mut ConservativeObjectPinningVisitor, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }
}

pub static ObjectPinningVisitorBase_PreciseObjectPinningVisitor_VTABLE: rt::Const<(
    rt::VTable<ObjectPinningVisitorBase_vtable<PreciseObjectPinningVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectPinningVisitorBase_vtable::<PreciseObjectPinningVisitor> {
        destroy: ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_dtor_b8860,
        delete: |p0| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_dtor_b8860(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_a67ed(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_0f5b0(p0, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        _of: std::marker::PhantomData,
    },
},));

impl ObjectPinningVisitorBase<PreciseObjectPinningVisitor> {
    #[inline]
    pub unsafe fn local_dtor_b8860(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn local_new_Heap_ptr_Scavenger_ref_PinnedObjects_ref_9f1e8(
        heap: *const Heap,
        scavenger: *mut Scavenger,
        pinned_objects: *mut PinnedObjects,
    ) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            heap_: heap,
            scavenger_: scavenger,
            pinned_objects_: pinned_objects,
            _of: std::marker::PhantomData,
        };
        this.base.vptr =
            &raw const ObjectPinningVisitorBase_PreciseObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_0f5b0(
        this: *mut Self,
        root: Root,
        description: *const i8,
        p: FullObjectSlot,
    ) {
        PreciseObjectPinningVisitor::HandlePointer(this as *mut PreciseObjectPinningVisitor, p);
    }

    #[inline]
    pub unsafe fn local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_a67ed(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            PreciseObjectPinningVisitor::HandlePointer(this as *mut PreciseObjectPinningVisitor, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }
}

impl<ConcreteVisitor: Copy> ObjectPinningVisitorBase<ConcreteVisitor> {
    #[inline]
    pub unsafe fn HandleHeapObject(this: *mut Self, object: Tagged_HeapObject) {
        if Scavenger::PromoteIfLargeObject((*this).scavenger_, object) {
            // Large objects are not moved and thus don't require pinning. Instead,
            // we scavenge large pages eagerly to keep them from being reclaimed (if
            // the page is only reachable from stack).
            return;
        }
        let chunk = MemoryChunk::FromHeapObject_HeapObject(object);
        let metadata = SbxCast_MutablePage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate((*this).heap_)),
            SourceLocation::CurrentIfDebug(),
        );
        let object_address = object.address();
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        let object_size = HeapObject::SafeSizeFromMap(object.op_arrow(), map_word.ToMap());
        PinnedObjects::__Cr_push_back_T_6da8b(
            (*this).pinned_objects_,
            &mut PinnedObjectEntry { address: object_address, map_word, size: object_size, metadata },
        );
        if !BasePage::is_quarantined(metadata as *const BasePage) {
            BasePage::set_is_quarantined(metadata as *mut BasePage, true);
            if (*v8_flags.p()).scavenger_promote_quarantined_pages.to_bool()
                && (Scavenger::promote_all_young_objects((*this).scavenger_)
                    || SemiSpaceNewSpace::ShouldPageBePromoted(Heap::semi_space_new_space((*this).heap_), chunk))
            {
                BasePage::set_will_be_promoted(metadata as *mut BasePage, true);
            }
        }
        Scavenger::PinAndPushObject((*this).scavenger_, metadata, object, map_word);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub delete: unsafe fn(*mut ConservativeObjectPinningVisitor),
    pub VisitRootPointers: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ConservativeObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ConservativeObjectPinningVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut ConservativeObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ConservativeObjectPinningVisitor) -> GarbageCollector,
}

pub static ConservativeObjectPinningVisitor_VTABLE: rt::Const<(rt::VTable<ConservativeObjectPinningVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeObjectPinningVisitor_vtable {
            destroy: ConservativeObjectPinningVisitor::dtor,
            delete: |p0| unsafe {
                ConservativeObjectPinningVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2c721(p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase::<ConservativeObjectPinningVisitor>::local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_14047(p0 as *mut ObjectPinningVisitorBase<ConservativeObjectPinningVisitor>, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ConservativeObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectPinningVisitorBase::<Self>::local_dtor_ab11c(this as *mut ObjectPinningVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self {
            base: ObjectPinningVisitorBase::<Self>::local_new_Heap_ptr_Scavenger_ref_PinnedObjects_ref_9e1c2(
                heap,
                scavenger,
                pinned_objects,
            ),
        };
        this.base.base.vptr = &raw const ConservativeObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        ObjectPinningVisitorBase::<Self>::HandleHeapObject(
            this as *mut ObjectPinningVisitorBase<Self>,
            Cast_HeapObject_Object_Tagged(p.op_deref(), SourceLocation::CurrentIfDebug()),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor {
    pub base: ObjectPinningVisitorBase<PreciseObjectPinningVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreciseObjectPinningVisitor_vtable {
    pub destroy: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub delete: unsafe fn(*mut PreciseObjectPinningVisitor),
    pub VisitRootPointers: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut PreciseObjectPinningVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut PreciseObjectPinningVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut PreciseObjectPinningVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const PreciseObjectPinningVisitor) -> GarbageCollector,
}

pub static PreciseObjectPinningVisitor_VTABLE: rt::Const<(rt::VTable<PreciseObjectPinningVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreciseObjectPinningVisitor_vtable {
            destroy: PreciseObjectPinningVisitor::dtor,
            delete: |p0| unsafe {
                PreciseObjectPinningVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_a67ed(p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                ObjectPinningVisitorBase::<PreciseObjectPinningVisitor>::local_VisitRootPointer_Root_i8_ptr_FullObjectSlot_0f5b0(p0 as *mut ObjectPinningVisitorBase<PreciseObjectPinningVisitor>, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl PreciseObjectPinningVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ObjectPinningVisitorBase::<Self>::local_dtor_b8860(this as *mut ObjectPinningVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn new(heap: *const Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) -> Self {
        let mut this = Self {
            base: ObjectPinningVisitorBase::<Self>::local_new_Heap_ptr_Scavenger_ref_PinnedObjects_ref_9f1e8(
                heap,
                scavenger,
                pinned_objects,
            ),
        };
        this.base.base.vptr = &raw const PreciseObjectPinningVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.op_deref();
        if !object.base.IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>() {
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        if !MemoryChunk::IsFromPage(MemoryChunk::FromHeapObject_HeapObject(heap_object)) {
            return;
        }
        if HeapLayout::IsSelfForwarded(heap_object) {
            return;
        }
        ObjectPinningVisitorBase::<Self>::HandleHeapObject(this as *mut ObjectPinningVisitorBase<Self>, heap_object);
    }
}

/// A visitor for treating precise references conservatively (by passing them to
/// the conservative stack visitor). This visitor is used for streesing object
/// pinning in Scavenger.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor {
    pub base: RootVisitor,
    pub stack_visitor_: *mut YoungGenerationConservativeStackVisitor,
    pub rng_: *mut RandomNumberGenerator,
    pub stressing_threshold_: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreatConservativelyVisitor_vtable {
    pub destroy: unsafe fn(*mut TreatConservativelyVisitor),
    pub delete: unsafe fn(*mut TreatConservativelyVisitor),
    pub VisitRootPointers: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut TreatConservativelyVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut TreatConservativelyVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut TreatConservativelyVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const TreatConservativelyVisitor) -> GarbageCollector,
}

pub static TreatConservativelyVisitor_VTABLE: rt::Const<(rt::VTable<TreatConservativelyVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TreatConservativelyVisitor_vtable {
            destroy: TreatConservativelyVisitor::dtor,
            delete: |p0| unsafe {
                TreatConservativelyVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                TreatConservativelyVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                TreatConservativelyVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl TreatConservativelyVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(v: *mut YoungGenerationConservativeStackVisitor, heap: *mut Heap) -> Self {
        let mut this = Self {
            base: RootVisitor::new(),
            stack_visitor_: v,
            rng_: Isolate::fuzzer_rng(Heap::isolate(heap)),
            stressing_threshold_: 0.0,
        };
        this.base.vptr = &raw const TreatConservativelyVisitor_VTABLE.0.0.slots as *const rt::Table;
        this.stressing_threshold_ = if (*v8_flags.p()).stress_scavenger_conservative_object_pinning_random.to_bool() {
            RandomNumberGenerator::NextDouble(this.rng_)
        } else {
            0.0
        };
        this
    }

    #[inline]
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::HandlePointer(this, p);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::HandlePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn HandlePointer(this: *mut Self, p: FullObjectSlot) {
        if RandomNumberGenerator::NextDouble((*this).rng_) < (*this).stressing_threshold_ {
            return;
        }
        let object = p.op_deref();
        ConservativeStackVisitorBase::<YoungGenerationConservativeStackVisitor>::internal_VisitPointer_void_ptr_67e00(
            (*this).stack_visitor_ as *mut ConservativeStackVisitorBase<YoungGenerationConservativeStackVisitor>,
            object.base.ptr() as *mut rt::c_void,
        );
    }
}

pub unsafe fn PinObjectsConservative(
    heap: *mut Heap,
    scavenger: *mut Scavenger,
    pinned_objects: *mut PinnedObjects,
    stack_scan_mode: Heap_StackScanMode,
) {
    let isolate = Heap::isolate(heap);
    let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
        Heap::tracer(heap),
        GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_CONSERVATIVE,
        thread_kind::kMain,
    ));
    let mut conservative_pinning_visitor = ConservativeObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    // Scavenger reuses the page's marking bitmap as a temporary object
    // start bitmap. Stack scanning will incrementally build the map as it
    // searches through pages.
    rt::local!(stack_visitor, YoungGenerationConservativeStackVisitor);
    YoungGenerationConservativeStackVisitor::ctor(
        stack_visitor,
        isolate,
        &raw mut conservative_pinning_visitor.base.base,
    );
    let _stack_visitor = rt::guard(stack_visitor);
    // Marker was already set by Heap::CollectGarbage.
    Heap::IterateConservativeStackRoots(heap, stack_visitor as *mut StackVisitor, stack_scan_mode);
    if (*v8_flags.p()).stress_scavenger_conservative_object_pinning.to_bool() {
        let mut handles_visitor = TreatConservativelyVisitor::new(stack_visitor, heap);
        Heap::IterateRootsForPrecisePinning(heap, &raw mut handles_visitor as *mut RootVisitor);
    }
}

pub unsafe fn PinObjectsPrecise(heap: *mut Heap, scavenger: *mut Scavenger, pinned_objects: *mut PinnedObjects) {
    let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
        Heap::tracer(heap),
        GCTracer_Scope::SCAVENGER_SCAVENGE_PIN_OBJECTS_PRECISE,
        thread_kind::kMain,
    ));
    let mut precise_pinning_visitor = PreciseObjectPinningVisitor::new(heap, scavenger, pinned_objects);
    rt::local!(left_trim_visitor, ClearStaleLeftTrimmedPointerVisitor);
    ClearStaleLeftTrimmedPointerVisitor::ctor(left_trim_visitor, heap, &raw mut precise_pinning_visitor.base.base);
    Heap::IterateRootsForPrecisePinning(heap, left_trim_visitor as *mut RootVisitor);
}

pub unsafe fn RestorePinnedObjects(new_space: *mut SemiSpaceNewSpace, pinned_objects: *const PinnedObjects) {
    // Restore the maps of quarantined objects. We use the iteration over
    // quarantined objects to split them based on pages. This will be used below
    // for sweeping the quarantined pages (since there are no markbits).
    let mut quarantined_objects_size: usize = 0;
    let mut begin_1 = PinnedObjects::begin_const(pinned_objects);
    let end_1 = PinnedObjects::end_const(pinned_objects);
    while !__Cr_op_eq_T_T_1f82b::<PinnedObjectEntry>(begin_1, end_1) {
        let parts = begin_1.op_deref();
        let object = HeapObject::FromAddress((*parts).address);
        HeapObject::set_map_word(object.op_arrow(), (*parts).map_word.ToMap(), kRelaxedStore);
        if !BasePage::will_be_promoted((*parts).metadata as *const BasePage) {
            quarantined_objects_size = quarantined_objects_size
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*parts).size) as usize);
        }
        __wrap_iter::<*const PinnedObjectEntry>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    SemiSpaceNewSpace::SetQuarantinedSize(new_space, quarantined_objects_size);
}

pub unsafe fn QuarantinePinnedPages(new_space: *mut SemiSpaceNewSpace) {
    let mut next_page = SemiSpace::first_page(SemiSpaceNewSpace::from_space(new_space));
    while !next_page.is_null() {
        let current_page = next_page;
        next_page = NormalPage::next_page(current_page);
        if !BasePage::is_quarantined(current_page as *const BasePage) {
            continue;
        }
        if BasePage::will_be_promoted(current_page as *const BasePage) {
            // free list categories will be relinked by the quarantined page sweeper
            // after sweeping is done.
            NewSpace::PromotePageToOldSpace(new_space as *mut NewSpace, current_page, kDoNotLinkCategory);
        } else {
            SemiSpaceNewSpace::MoveQuarantinedPage(new_space, current_page);
        }
    }
}

impl ScavengerCollector_QuarantinedPageSweeper_JobTask {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, pinned_objects: *const PinnedObjects) {
        *(this as *mut JobTask) = JobTask::new();
        (*this).base.vptr =
            &raw const ScavengerCollector_QuarantinedPageSweeper_JobTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).trace_id_ = this as usize ^ GCTracer::CurrentEpoch(Heap::tracer((*this).heap_)) as usize;
        (*this).should_zap_ = ShouldZapGarbage();
        PinnedObjects::__Cr_ctor_T_b7b0f(&raw mut (*this).pinned_objects_, pinned_objects);
        (*this).is_done_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).pinned_object_per_page_ = unordered_map_MemoryChunk_ptr_0661::new();
        (*this).next_page_iterator_ = __hash_map_iterator::<__hash_iterator<*mut __hash_node_3bf9>>::new();
    }

    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        let _current_isolate_scope = rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*this).heap_)));
        let is_main_thread = ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate)
            && Heap::IsMainThread((*this).heap_);
        let _gc_tracer_scope4 = rt::scoped(GCTracer_Scope::new(
            Heap::tracer((*this).heap_),
            GCTracer_Scope::SCAVENGER_BACKGROUND_QUARANTINED_PAGE_SWEEPING,
            if is_main_thread { thread_kind::kMain } else { thread_kind::kBackground },
        ));
        if unordered_map_MemoryChunk_ptr_0661::empty(&raw const (*this).pinned_object_per_page_) {
            // Populate the per page map.
            for entry in rt::each(
                PinnedObjects::begin(&raw mut (*this).pinned_objects_).__i_,
                PinnedObjects::end(&raw mut (*this).pinned_objects_).__i_,
            ) {
                let chunk = MemoryChunk::FromAddress((*entry).address);
                let objects_for_page = unordered_map_MemoryChunk_ptr_0661::op_index_MemoryChunk_ptr_ref(
                    &raw mut (*this).pinned_object_per_page_,
                    &raw const chunk,
                );
                vector_pair_usize_usize::emplace_back_usize_ref_u32_ref(
                    objects_for_page,
                    (*entry).address,
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*entry).size),
                );
            }
            // Initialize the iterator.
            (*this).next_page_iterator_ =
                unordered_map_MemoryChunk_ptr_0661::begin(&raw mut (*this).pinned_object_per_page_);
        }
        // Sweep all quarantined pages.
        while !__Cr_op_eq_T_T_95895::<*mut MemoryChunk, vector_pair_usize_usize>(
            (*this).next_page_iterator_,
            unordered_map_MemoryChunk_ptr_0661::end(&raw mut (*this).pinned_object_per_page_),
        ) {
            if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                return;
            }
            let chunk = (*(*this).next_page_iterator_.op_arrow()).first;
            let page = MemoryChunk::Metadata_Isolate_ptr(chunk, Heap::isolate((*this).heap_)) as *mut NormalPage;
            if BasePage::owner_identity(page as *const BasePage) == NEW_SPACE {
                {
                    rt::temp!(t_1, __Cr_function_fn_e5c12);
                    __Cr_function_fn_e5c12::ctor_fn_void(t_1.p(), Some(Self::CreateFillerFreeSpaceHandler));
                    Self::SweepPage(
                        this,
                        t_1.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator_.op_arrow()).second,
                    );
                }
            } else {
                let _guard =
                    rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(page as *mut MutablePage)));
                // If for some reason the page is swept twice, this DCHECK will fail.
                let filler_size_on_page: usize = {
                    rt::temp!(t_2, __Cr_function_fn_e5c12);
                    __Cr_function_fn_e5c12::ctor_fn_void(t_2.p(), Some(Self::AddToFreeListFreeSpaceHandler));
                    Self::SweepPage(
                        this,
                        t_2.live(),
                        chunk,
                        page,
                        &raw mut (*(*this).next_page_iterator_.op_arrow()).second,
                    )
                };
                let old_space = MutablePage::owner(page as *const MutablePage) as *mut OldSpace;
                OldSpace::RelinkQuarantinedPageFreeList(old_space, page, filler_size_on_page);
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_3bf9>>::op_post_inc(
                &raw mut (*this).next_page_iterator_,
                0,
            );
        }
        __atomic_base_bool_0::store(&raw mut (*this).is_done_.base, true, memory_order_relaxed);
        unordered_map_MemoryChunk_ptr_0661::__Cr_clear_c4f11(&raw mut (*this).pinned_object_per_page_);
        PinnedObjects::__Cr_clear_b473f(&raw mut (*this).pinned_objects_);
    }

    pub unsafe fn CreateFillerFreeSpaceHandler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            ZapBlock(address, size, ZapValue());
        }
        Heap::CreateFillerObjectAt(
            heap,
            address,
            size as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
    }

    pub unsafe fn AddToFreeListFreeSpaceHandler(heap: *mut Heap, address: usize, size: usize, should_zap: bool) {
        if should_zap {
            ZapBlock(address, size, ZapValue());
        }
        let old_space = Heap::old_space(heap);
        PagedSpaceBase::FreeDuringSweep(old_space as *mut PagedSpaceBase, address, size);
    }

    pub unsafe fn SweepPage(
        this: *mut Self,
        free_space_handler: *mut __Cr_function_fn_e5c12,
        chunk: *mut MemoryChunk,
        page: *mut NormalPage,
        pinned_objects_on_page: *mut vector_pair_usize_usize,
    ) -> usize {
        let mut start = BasePage::area_start(page as *const BasePage);
        sort___wrap_iter_pair_usize_usize_ptr(
            vector_pair_usize_usize::begin(pinned_objects_on_page),
            vector_pair_usize_usize::end(pinned_objects_on_page),
        );
        let mut filler_size_on_page: usize = 0;
        let mut begin_1 = vector_pair_usize_usize::begin(pinned_objects_on_page);
        let end_1 = vector_pair_usize_usize::end(pinned_objects_on_page);
        while !__Cr_op_eq_T_T_bc68b::<pair<usize, usize>>(begin_1, end_1) {
            let parts = begin_1.op_deref() as *const pair<usize, usize>;
            let object_adress = __Cr_get_T_604_b0417::<usize, usize>(parts);
            let object_size = __Cr_get_T_604_94f2d::<usize, usize>(parts);
            if start != *object_adress {
                let filler_size = (*object_adress).wrapping_sub(start);
                __Cr_function_fn_e5c12::call(
                    free_space_handler,
                    (*this).heap_,
                    start,
                    filler_size,
                    (*this).should_zap_,
                );
                filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
            }
            start = (*object_adress).wrapping_add(*object_size);
            __wrap_iter_pair_usize_usize_ptr::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        let end = BasePage::area_end(page as *const BasePage);
        if start != end {
            let filler_size = end.wrapping_sub(start);
            __Cr_function_fn_e5c12::call(free_space_handler, (*this).heap_, start, filler_size, (*this).should_zap_);
            filler_size_on_page = filler_size_on_page.wrapping_add(filler_size);
        }
        filler_size_on_page
    }
}

impl ScavengerCollector_QuarantinedPageSweeper {
    pub unsafe fn StartSweeping(this: *mut Self, pinned_objects: *const PinnedObjects) {
        let mut job = make_unique_JobTask_0((*this).heap_, pinned_objects);
        let _job = rt::guard(&raw mut job);
        unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(&raw mut (*this).job_handle_, &mut rt::scoped(Platform::PostJob(V8::GetCurrentPlatform(), task_priority::kUserVisible, __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ScavengerCollector_QuarantinedPageSweeper_JobTask>(&raw mut job), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca912.p() }))).0);
    }

    pub unsafe fn FinishSweeping(this: *mut Self) {
        let this_1 = (*this).job_handle_.op_arrow();
        ((**(this_1 as *const *const JobHandle_vtable)).Join)(this_1);
        unique_ptr_JobHandle::reset_JobHandle_ptr(&raw mut (*this).job_handle_, std::ptr::null_mut::<JobHandle>());
    }
}

/// Helper class for turning the scavenger into an object visitor that is also
/// filtering out non-HeapObjects and objects which do not reside in new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor {
    pub base: RootVisitor,
    pub scavenger_: *mut Scavenger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootScavengeVisitor_vtable {
    pub destroy: unsafe fn(*mut RootScavengeVisitor),
    pub delete: unsafe fn(*mut RootScavengeVisitor),
    pub VisitRootPointers: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut RootScavengeVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut RootScavengeVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut RootScavengeVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const RootScavengeVisitor) -> GarbageCollector,
}

impl rt::Destroy for RootScavengeVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut RootScavengeVisitor) { RootScavengeVisitor::dtor(this) }
}

pub static RootScavengeVisitor_VTABLE: rt::Const<(rt::VTable<RootScavengeVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootScavengeVisitor_vtable {
            destroy: RootScavengeVisitor::dtor,
            delete: |p0| unsafe {
                RootScavengeVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootScavengeVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootScavengeVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: RootScavengeVisitor::collector,
        },
    },));

impl RootScavengeVisitor {
    #[inline]
    pub unsafe fn collector(this: *const Self) -> GarbageCollector { garbage_collector::SCAVENGER }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor {
    #[inline]
    pub unsafe fn Process(heap: *mut Heap, ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128) {
        Self::ClearYoungEphemerons(ephemeron_table_list);
        Self::ClearOldEphemerons(heap);
    }

    /// Clear ephemeron entries from EphemeronHashTables in new-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn ClearYoungEphemerons(ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128) {
        Worklist_Tagged_EphemeronHashTable_128::Iterate_Lambda(
            ephemeron_table_list,
            ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda { _empty: 0 },
        );
        Worklist_Tagged_EphemeronHashTable_128::Clear(ephemeron_table_list);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda {
    pub _empty: u8,
}

impl ScavengerEphemeronProcessor_ClearYoungEphemerons_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>) {
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                    TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                        table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                            { kEntrySize },
                            { kElementsStartIndex },
                        >(i) as u32,
                    )
                    .base,
                );
                let key = key_slot.ToHeapObject();
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::InFromPage_Tagged_HeapObject(key) {
                    break 'next;
                }
                // Checking whether an object is a hole without static roots requires a
                // valid MapWord which is not guaranteed here in case we are looking at
                // a forward pointer.
                let map_word = HeapObject::map_word_RelaxedLoadTag(key.op_arrow(), kRelaxedLoad);
                if !map_word.IsForwardingAddress() {
                    // If the key is not forwarded, then it's dead.
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::RemoveEntry(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    key_slot.StoreHeapObject(map_word.ToForwardingAddress(key));
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }
}

impl ScavengerEphemeronProcessor {
    /// Clear ephemeron entries from EphemeronHashTables in old-space whenever the
    /// entry has a dead new-space key.
    #[inline]
    pub unsafe fn ClearOldEphemerons(heap: *mut Heap) {
        let table_map = EphemeronRememberedSet::tables(Heap::ephemeron_remembered_set(heap));
        let mut it = unordered_map_5a3f::begin(table_map);
        while !__Cr_op_eq_T_T_95895::<
            internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
            flat_hash_set_i32_Hash_i32_e113,
        >(it, unordered_map_5a3f::end(table_map))
        {
            let table = (*it.op_arrow()).first;
            let indices = &raw mut (*it.op_arrow()).second;
            let mut iti = container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::begin::<i32>(
                indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            );
            while container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<i32>, i32>(
                &raw const iti,
                &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::end::<i32>(
                    indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
                ),
            ) {
                // Keys in EphemeronHashTables must be heap objects.
                let key_slot = CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(
                    TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                        table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                            { kEntrySize },
                            { kElementsStartIndex },
                        >(InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::container_internal_op_deref_const_e3293(
                                &raw const iti,
                            ) as usize,
                        )) as u32,
                    )
                    .base,
                );
                let key = key_slot.ToHeapObject();
                // If the key is not young, we don't need it in the remembered set.
                if !HeapLayout::InYoungGeneration_Tagged_HeapObject(key) {
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::container_internal_erase_iterator_9df0f::<i32>(indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>, raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0));
                }
                // If the key is not in the from page, it's not being scavenged.
                if !Heap::InFromPage_Tagged_HeapObject(key) {
                    continue;
                }
                // Checking whether an object is a hole without static roots requires a
                // valid MapWord which is not guaranteed here in case we are looking at
                // a forward pointer.
                let map_word = HeapObject::map_word_RelaxedLoadTag(key.op_arrow(), kRelaxedLoad);
                if !map_word.IsForwardingAddress() {
                    // If the key is not forwarded, then it's dead.
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::RemoveEntry(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        InternalIndex::new(
                            *raw_hash_set_FlatHashSetPolicy_i32_iterator::container_internal_op_deref_const_e3293(
                                &raw const iti,
                            ) as usize,
                        ),
                    );
                    container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::container_internal_erase_iterator_9df0f::<i32>(indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>, raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0));
                } else {
                    // Otherwise, we need to update the key slot to the forwarded address.
                    let forwarded = map_word.ToForwardingAddress(key);
                    key_slot.StoreHeapObject(forwarded);
                    if !HeapLayout::InYoungGeneration_Tagged_HeapObject(forwarded) {
                        // If the key was promoted out of new space, we don't need to keep
                        // it in the remembered set.
                        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::container_internal_erase_iterator_9df0f::<i32>(indices as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>, raw_hash_set_FlatHashSetPolicy_i32_iterator::op_post_inc(&raw mut iti, 0));
                    } else {
                        raw_hash_set_FlatHashSetPolicy_i32_iterator::op_inc(&raw mut iti);
                    }
                }
            }
            if container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::empty(
                indices as *const container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            ) {
                it = unordered_map_5a3f::__Cr_erase_T_d10a5(table_map, it);
            } else {
                __hash_map_iterator::<__hash_iterator_7535>::op_inc(&raw mut it);
            }
        }
    }
}

pub unsafe fn SweepArrayBufferExtensions(heap: *mut Heap) {
    ArrayBufferSweeper::RequestSweep(
        Heap::array_buffer_sweeper(heap),
        array_buffer_sweeper_sweeping_type::kYoung,
        if {
            let this_1 = Heap::new_space(heap) as *const Space;
            ((**(this_1 as *const *const Space_vtable)).SizeOfObjects)(this_1)
        } == 0
        {
            array_buffer_sweeper_treat_all_young_as_promoted::kYes
        } else {
            array_buffer_sweeper_treat_all_young_as_promoted::kNo
        },
    );
}

/// Returns true if all surviving young objects should be promoted in this
/// scavenge. If most of the young generation survived the previous scavenge,
/// objects surviving this scavenge are likely to survive the next one too.
/// Promoting them right away avoids copying them first within the young
/// generation and later again into the old generation.
pub unsafe fn ShouldPromoteAllYoungObjects(heap: *mut Heap) -> bool {
    if !(*v8_flags.p()).scavenger_high_survival_promotion.to_bool() {
        return false;
    }
    if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
        return false;
    }
    if !Heap::HasHighYoungGenerationSurvivalRate(heap) {
        return false;
    }
    if Heap::ShouldReduceMemory(heap) || Heap::ShouldOptimizeForMemoryUsage(heap) {
        return false;
    }
    Heap::CanPromoteYoungAndExpandOldGeneration(heap, 0)
}

pub unsafe fn NumberOfScavengeTasks(heap: *mut Heap) -> i32 {
    // The maximum number of scavenger tasks including the main thread. The actual
    // number of tasks is determined at runtime.
    if !(*v8_flags.p()).parallel_scavenge.to_bool() {
        return 1;
    }
    let num_scavenge_tasks =
        (SemiSpaceNewSpace::TotalCapacity(SemiSpaceNewSpace::From(Heap::new_space(heap))) as i32 / MB).wrapping_add(1);
    if NumberOfScavengeTasks_num_cores_guard.begin() {
        let this_1 = V8::GetCurrentPlatform();
        *NumberOfScavengeTasks_num_cores.p() =
            ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1).wrapping_add(1);
        NumberOfScavengeTasks_num_cores_guard.end();
    }
    let mut tasks = num_scavenge_tasks
        .min(NumberOfScavengeTasks_kMaxScavengerTasks)
        .min(*NumberOfScavengeTasks_num_cores.p())
        .max(1);
    if !Heap::CanPromoteYoungAndExpandOldGeneration(heap, tasks.wrapping_mul(NormalPage::kPageSize) as usize) {
        // Optimize for memory usage near the heap limit.
        tasks = 1;
    }
    tasks
}

/// The maximum number of scavenger tasks including the main thread. The actual
/// number of tasks is determined at runtime.
pub const NumberOfScavengeTasks_kMaxScavengerTasks: i32 = 8;

pub static NumberOfScavengeTasks_num_cores: rt::Global<i32> = rt::Global::zeroed();

pub static NumberOfScavengeTasks_num_cores_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Returns the size of all surviving new large objects.
pub unsafe fn HandleSurvivingNewLargeObjects(
    heap: *mut Heap,
    surviving_new_large_objects: *const vector_6a07,
) -> usize {
    let mut surviving_size: usize = 0;
    for surviving_object_map in rt::each(
        vector_6a07::begin_const(surviving_new_large_objects).__i_,
        vector_6a07::end_const(surviving_new_large_objects).__i_,
    ) {
        let mut begin_2 = unordered_map_9342::begin_const(surviving_object_map);
        let end_2 = unordered_map_9342::end_const(surviving_object_map);
        while !__Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, internal_Tagged_c3d49<Map, Tagged_HeapObject>>(begin_2, end_2)
        {
            let update_info = begin_2.op_deref();
            let object = (*update_info).first;
            let map = (*update_info).second;
            // Order is important here. We have to re-install the map to have access
            // to meta-data like size during page promotion.
            HeapObject::set_map_word(object.op_arrow(), map, kRelaxedStore);
            surviving_size = surviving_size.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut HeapObject::SafeSizeFromMap(object.op_arrow(), map),
            ) as usize);
            let page = LargePage::FromHeapObject(Heap::isolate(heap), object);
            rt::check!(BasePage::is_large(page as *const BasePage), V8_Fatal, c"page->is_large()");
            let _cmp = base_CmpEQImpl_T_T_424_cba87(BasePage::owner_identity(page as *const BasePage), NEW_LO_SPACE);
            rt::check!(_cmp, V8_Fatal, c"page->owner_identity() == NEW_LO_SPACE");
            OldLargeObjectSpace::PromoteNewLargeObject(Heap::lo_space(heap), page);
            __hash_map_const_iterator::<__hash_const_iterator_938d>::op_inc(&raw mut begin_2);
        }
    }
    LargeObjectSpace::set_objects_size(Heap::new_lo_space(heap) as *mut LargeObjectSpace, 0);
    surviving_size
}

impl ScavengerCollector {
    /// Performs synchronous parallel garbage collection based on semi-space
    /// copying algorithm.
    pub unsafe fn CollectGarbage(this: *mut Self) {
        let isolate = Heap::isolate((*this).heap_);
        rt::local!(collect_full_heap_dump_if_crash, ScopedFullHeapCrashKey);
        ScopedFullHeapCrashKey::ctor(collect_full_heap_dump_if_crash);
        let _collect_full_heap_dump_if_crash = rt::guard(collect_full_heap_dump_if_crash);
        let new_space = SemiSpaceNewSpace::From(Heap::new_space((*this).heap_));
        SemiSpaceNewSpace::GarbageCollectionPrologue(new_space);
        SemiSpaceNewSpace::SwapSemiSpaces(new_space);
        // We also flip the young generation large object space. All large objects
        // will be in the from space.
        NewLargeObjectSpace::Flip(Heap::new_lo_space((*this).heap_));
        rt::local!(empty_chunks, Worklist<*mut MutablePage, 64>);
        Worklist::<*mut MutablePage, 64>::ctor(empty_chunks);
        let _empty_chunks = rt::guard(empty_chunks);
        rt::local!(copied_list, Worklist<Scavenger_ScavengedObjectListEntry, 256>);
        Worklist::<Scavenger_ScavengedObjectListEntry, 256>::ctor(copied_list);
        let _copied_list = rt::guard(copied_list);
        rt::local!(promoted_list, Worklist<Scavenger_ScavengedObjectListEntry, 256>);
        Worklist::<Scavenger_ScavengedObjectListEntry, 256>::ctor(promoted_list);
        let _promoted_list = rt::guard(promoted_list);
        rt::local!(ephemeron_table_list, Worklist_Tagged_EphemeronHashTable_128);
        Worklist_Tagged_EphemeronHashTable_128::ctor(ephemeron_table_list);
        let _ephemeron_table_list = rt::guard(ephemeron_table_list);
        rt::local!(js_weak_refs_list, Worklist_Tagged_JSWeakRef_64);
        Worklist_Tagged_JSWeakRef_64::ctor(js_weak_refs_list);
        let _js_weak_refs_list = rt::guard(js_weak_refs_list);
        rt::local!(weak_cells_list, Worklist_Tagged_WeakCell_64);
        Worklist_Tagged_WeakCell_64::ctor(weak_cells_list);
        let _weak_cells_list = rt::guard(weak_cells_list);
        let mut pinned_objects = PinnedObjects::new();
        let _pinned_objects = rt::guard(&raw mut pinned_objects);
        let stack_scan_mode = Heap::ConservativeStackScanningModeForMinorGC((*this).heap_);
        let is_using_conservative_stack_scanning =
            stack_scan_mode != heap_stack_scan_mode::kNone && Heap::IsGCWithStack((*this).heap_);
        let is_using_precise_pinning = Heap::ShouldUsePrecisePinningForMinorGC((*this).heap_);
        let should_handle_weak_objects_weakly = (*v8_flags.p()).handle_weak_ref_weakly_in_minor_gc.to_bool()
            && !is_using_conservative_stack_scanning
            && !is_using_precise_pinning;
        let num_scavenge_tasks = NumberOfScavengeTasks((*this).heap_);
        let is_logging = Isolate::log_object_relocation(isolate);
        let promote_all_young_objects = ShouldPromoteAllYoungObjects((*this).heap_);
        // Create a separate scavenger for the main thread to use during root
        // iteration. This runs in parallel with background threads, so it needs
        // its own scavenger to avoid conflicts.
        rt::local!(main_thread_scavenger, Scavenger);
        Scavenger::ctor(
            main_thread_scavenger,
            (*this).heap_,
            is_logging,
            empty_chunks,
            copied_list,
            promoted_list,
            ephemeron_table_list,
            js_weak_refs_list,
            weak_cells_list,
            should_handle_weak_objects_weakly,
            promote_all_young_objects,
        );
        let _main_thread_scavenger = rt::guard(main_thread_scavenger);
        // Create scavengers for the parallel job (background threads + joining
        // thread).
        let mut scavengers = vector_unique_ptr_Scavenger::new();
        let _scavengers = rt::guard(&raw mut scavengers);
        vector_unique_ptr_Scavenger::__Cr_reserve_usize_4df19(&raw mut scavengers, num_scavenge_tasks as usize);
        for _ in 0..num_scavenge_tasks {
            vector_unique_ptr_Scavenger::__Cr_emplace_back_T_1091_e9251(
                &raw mut scavengers,
                &mut rt::scoped(make_unique_Scavenger_0(
                    (*this).heap_,
                    is_logging,
                    empty_chunks,
                    copied_list,
                    promoted_list,
                    ephemeron_table_list,
                    js_weak_refs_list,
                    weak_cells_list,
                    should_handle_weak_objects_weakly,
                    promote_all_young_objects,
                ))
                .0,
            );
        }
        {
            // Identify weak unmodified handles. Requires an unmodified graph.
            let _gc_tracer_scope5 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_IDENTIFY,
                thread_kind::kMain,
            ));
            TracedHandles::ComputeWeaknessForYoungObjects(Isolate::traced_handles(isolate));
        }
        let mut old_to_new_chunks = vector_b750::new();
        let _old_to_new_chunks = rt::guard(&raw mut old_to_new_chunks);
        {
            // We must collect old-to-new pages before starting Scavenge because
            // pages could be removed from the old generation for allocation which
            // hides them from the iteration.
            let _gc_tracer_scope6 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_COLLECT_OLD_TO_NEW_PAGES,
                thread_kind::kMain,
            ));
            OldGenerationMemoryChunkIterator::internal_ForAll_Lambda_Heap_ptr_Lambda_561_0ea50(
                (*this).heap_,
                ScavengerCollector_CollectGarbage_Lambda_1732 { old_to_new_chunks: &raw mut old_to_new_chunks },
            );
        }
        // Pinning objects must be the first step and must happen before
        // scavenging any objects. If we scavenge some object X
        // and move it before all stack-reachable objects are pinned, and we
        // later find that we need to pin X, it will be too late to undo the
        // moving.

        if is_using_conservative_stack_scanning {
            PinObjectsConservative((*this).heap_, main_thread_scavenger, &raw mut pinned_objects, stack_scan_mode);
        }
        if is_using_precise_pinning {
            PinObjectsPrecise((*this).heap_, main_thread_scavenger, &raw mut pinned_objects);
        }
        {
            // Start the parallel scavenger job before iterating roots. This allows
            // background threads to start processing old_to_new pages while the main
            // thread iterates roots in parallel.
            let _gc_tracer_scope7 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_PARALLEL_PHASE,
                thread_kind::kMain,
            ));
            let mut estimate_concurrency =
                __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
            let mut job = make_unique_ScavengerJobTask_8024(
                (*this).heap_,
                &raw mut scavengers,
                &raw mut old_to_new_chunks,
                copied_list,
                promoted_list,
                &raw mut estimate_concurrency,
            );
            let _job = rt::guard(&raw mut job);
            let mut job_handle = Platform::PostJob(
                V8::GetCurrentPlatform(),
                task_priority::kUserBlocking,
                __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ScavengerJobTask>(&raw mut job),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d88da.p() }),
            );
            let _job_handle = rt::guard(&raw mut job_handle);
            // Iterate roots on the main thread while background threads scavenge pages.
            {
                // Copy roots.
                let _gc_tracer_scope8 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::SCAVENGER_SCAVENGE_ROOTS,
                    thread_kind::kMain,
                ));
                rt::local!(root_scavenge_visitor, RootScavengeVisitor);
                RootScavengeVisitor::ctor(root_scavenge_visitor, main_thread_scavenger);
                let _root_scavenge_visitor = rt::guard(root_scavenge_visitor);
                // Scavenger treats all weak roots except for global handles as strong.
                // That is why we don't set skip_weak = true here and instead visit
                // global handles separately.
                let mut options = EnumSet::<i32, i32> { bits_: 783, _of: std::marker::PhantomData };
                if is_using_precise_pinning {
                    EnumSet::<i32, i32>::base_Add_T_ffeb1(
                        &raw mut options,
                        EnumSet::<i32, i32> { bits_: 48, _of: std::marker::PhantomData },
                    );
                }
                Heap::IterateRoots(
                    (*this).heap_,
                    root_scavenge_visitor as *mut RootVisitor,
                    options,
                    heap_iterate_roots_mode::kMainIsolate,
                );
                GlobalHandles::IterateYoungStrongAndDependentRoots(
                    Isolate::global_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
                TracedHandles::IterateYoungRoots(
                    Isolate::traced_handles(isolate),
                    root_scavenge_visitor as *mut RootVisitor,
                );
            }
            // The destructor of RootScavengeVisitor calls Publish(), which publishes
            // the main thread scavenger's local copied and promoted lists to the global
            // worklists, making them available for processing by any worker thread.
            // main_thread_scavenger is not used from this point forward anymore.

            // Notify the job system that more work is available now that root scanning
            // is finished.
            let this_1 = job_handle.op_arrow();
            ((**(this_1 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_1);
            // Join the parallel job: participate in remaining work and wait for
            // completion.
            let this_2 = job_handle.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
            let estimated_concurrency = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const estimate_concurrency.base.base,
                memory_order_relaxed,
            );
            GCTracer::SampleConcurrencyEsimate(
                Heap::tracer((*this).heap_),
                if estimated_concurrency == 0 { 1 } else { estimated_concurrency },
            );
        }
        {
            // Scavenge weak global handles.
            let _gc_tracer_scope9 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_WEAK_GLOBAL_HANDLES_PROCESS,
                thread_kind::kMain,
            ));
            let mut visitor = GlobalHandlesWeakRootsUpdatingVisitor::new();
            GlobalHandles::ProcessWeakYoungObjects(
                Isolate::global_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(IsUnscavengedHeapObjectSlot_plain),
            );
            TracedHandles::ProcessWeakYoungObjects(
                Isolate::traced_handles(isolate),
                &raw mut visitor as *mut RootVisitor,
                Some(IsUnscavengedHeapObjectSlot_plain),
            );
        }
        let surviving_new_large_objects_size: usize = {
            // Finalize parallel scavenging.
            let _gc_tracer_scope10 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_FINALIZE,
                thread_kind::kMain,
            ));
            let mut surviving_new_large_objects = vector_6a07::new();
            let _surviving_new_large_objects = rt::guard(&raw mut surviving_new_large_objects);
            Scavenger::Finalize(main_thread_scavenger, &raw mut surviving_new_large_objects);
            for scavenger in rt::each(
                vector_unique_ptr_Scavenger::begin(&raw mut scavengers).__i_,
                vector_unique_ptr_Scavenger::end(&raw mut scavengers).__i_,
            ) {
                Scavenger::Finalize((*scavenger).op_arrow(), &raw mut surviving_new_large_objects);
            }
            vector_unique_ptr_Scavenger::__Cr_clear_a7826(&raw mut scavengers);
            // Sweep the external pointer table.
            ExternalPointerTable::Sweep(
                Isolate::external_pointer_table(isolate),
                Heap::young_external_pointer_space((*this).heap_),
                Isolate::counters(isolate),
            );
            HandleSurvivingNewLargeObjects((*this).heap_, &raw const surviving_new_large_objects)
        };
        ScavengerEphemeronProcessor::Process((*this).heap_, ephemeron_table_list);
        if should_handle_weak_objects_weakly {
            ScavengerWeakObjectsProcessor::Process((*this).heap_, js_weak_refs_list, weak_cells_list);
        }
        {
            let _gc_tracer_scope11 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_SCAVENGE_RESTORE_AND_QUARANTINE_PINNED,
                thread_kind::kMain,
            ));
            RestorePinnedObjects(new_space, &raw const pinned_objects);
            QuarantinePinnedPages(new_space);
        }
        // Need to free new space LAB that was allocated during scavenge.
        MainAllocator::FreeLinearAllocationArea(HeapAllocator::new_space_allocator(Heap::allocator((*this).heap_)));
        // Since we promote all surviving large objects immediately, all remaining
        // large objects must be dead.
        {
            rt::temp!(t_3, __Cr_function_8eaa9<*mut Tagged_HeapObject, bool>);
            NewLargeObjectSpace::FreeDeadObjects(Heap::new_lo_space((*this).heap_), {
                __Cr_function_8eaa9::<*mut Tagged_HeapObject, bool>::__Cr_ctor_Lambda_void_Lambda_647_4aaaf(
                    t_3.p(),
                    ScavengerCollector_CollectGarbage_Lambda_1873 { _empty: 0 },
                );
                t_3.live()
            });
        }
        SemiSpaceNewSpace::GarbageCollectionEpilogue(new_space);
        // Start sweeping quarantined pages.
        if !PinnedObjects::empty(&raw const pinned_objects) {
            ScavengerCollector_QuarantinedPageSweeper::StartSweeping(
                (*this).quarantined_page_sweeper_.op_arrow(),
                &raw const pinned_objects,
            );
        } else {
            // Sweeping is not started since there are no pages to sweep. Mark sweeping
            // as completed so that the current GC cycle can be stopped since there is
            // no sweeper to mark it has completed later.
            GCTracer::NotifyYoungSweepingCompleted(Heap::tracer((*this).heap_));
        }
        {
            let _gc_tracer_scope12 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_FREE_REMEMBERED_SET,
                thread_kind::kMain,
            ));
            let mut empty_chunks_local = Worklist_Local::<*mut MutablePage, 64>::new(empty_chunks);
            let _empty_chunks_local = rt::guard(&raw mut empty_chunks_local);
            let mut chunk = std::ptr::null_mut::<MutablePage>();
            while Worklist_Local::<*mut MutablePage, 64>::Pop(&raw mut empty_chunks_local, &raw mut chunk) {
                RememberedSet::<0>::CheckPossiblyEmptyBuckets::<0>(chunk);
                RememberedSet::<1>::CheckPossiblyEmptyBuckets::<1>(chunk);
            }
        }
        SweepArrayBufferExtensions((*this).heap_);
        GlobalHandles::UpdateListOfYoungNodes(Isolate::global_handles(isolate));
        TracedHandles::UpdateListOfYoungNodes(Isolate::traced_handles(isolate));
        // Update how much has survived scavenge.
        Heap::IncrementYoungSurvivorsCounter((*this).heap_, Heap::SurvivedYoungObjectSize((*this).heap_));
        // Large objects are not considered as they are not copied by the scavenger.
        Heap::UpdateHighYoungGenerationSurvivalRate(
            (*this).heap_,
            Heap::SurvivedYoungObjectSize((*this).heap_).wrapping_sub(surviving_new_large_objects_size),
        );
        {
            let _gc_tracer_scope13 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*this).heap_),
                GCTracer_Scope::SCAVENGER_RESIZE_NEW_SPACE,
                thread_kind::kMain,
            ));
            Heap::ResizeNewSpace((*this).heap_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_CollectGarbage_Lambda_1732 {
    pub old_to_new_chunks: *mut vector_b750,
}

impl ScavengerCollector_CollectGarbage_Lambda_1732 {
    #[inline]
    pub unsafe fn call(this: *const Self, chunk: *mut MutablePage) {
        if !MutablePage::internal_slot_set_127_3b083::<0>(chunk).is_null()
            || !MutablePage::internal_typed_slot_set_140_b3f8d::<0>(chunk).is_null()
            || !MutablePage::internal_slot_set_127_3b083::<1>(chunk).is_null()
        {
            vector_b750::__Cr_emplace_back_T_T_1091_e37cb((*this).old_to_new_chunks, ParallelWorkItem::new(), chunk);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector_CollectGarbage_Lambda_1873 {
    pub _empty: u8,
}

impl ScavengerCollector_CollectGarbage_Lambda_1873 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged_HeapObject) -> bool { true }
}

impl ScavengerCollector {
    /// Pages may be left in a quarantined state after garbage collection. Objects
    /// on those pages are not actually moving and as such the page has to be
    /// swept which generally happens concurrently. The call here finishes
    /// sweeping, possibly synchronously sweeping such pages as well.
    pub unsafe fn CompleteSweepingQuarantinedPagesIfNeeded(this: *mut Self) {
        if !ScavengerCollector_QuarantinedPageSweeper::IsSweeping((*this).quarantined_page_sweeper_.op_arrow()) {
            return;
        }
        ScavengerCollector_QuarantinedPageSweeper::FinishSweeping((*this).quarantined_page_sweeper_.op_arrow());
        GCTracer::NotifyYoungSweepingCompletedAndStopCycleIfFinished(Heap::tracer((*this).heap_));
    }
}

impl Scavenger {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        is_logging: bool,
        empty_chunks: *mut Worklist<*mut MutablePage, 64>,
        copied_list: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
        promoted_list: *mut Worklist<Scavenger_ScavengedObjectListEntry, 256>,
        ephemeron_table_list: *mut Worklist_Tagged_EphemeronHashTable_128,
        js_weak_refs_list: *mut Worklist_Tagged_JSWeakRef_64,
        weak_cells_list: *mut Worklist_Tagged_WeakCell_64,
        should_handle_weak_objects_weakly: bool,
        promote_all_young_objects: bool,
    ) {
        (*this).heap_ = heap;
        (*this).local_empty_chunks_ = Worklist_Local::<*mut MutablePage, 64>::new(empty_chunks);
        (*this).local_copied_list_ = Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::new(copied_list);
        (*this).local_promoted_list_ = Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::new(promoted_list);
        (*this).local_ephemeron_table_list_ = Worklist_Tagged_EphemeronHashTable_128_Local::new(ephemeron_table_list);
        (*this).local_js_weak_refs_list_ = Worklist_Tagged_JSWeakRef_64_Local::new(js_weak_refs_list);
        (*this).local_weak_cells_list_ = Worklist_Tagged_WeakCell_64_Local::new(weak_cells_list);
        (*this).local_ephemeron_remembered_set_ = unordered_map_5a3f::new();
        (*this).local_surviving_new_large_objects_ = unordered_map_9342::new();
        (*this).copied_size_ = 0;
        (*this).promoted_size_ = 0;
        EvacuationAllocator::ctor(
            &raw mut (*this).allocator_,
            heap,
            compaction_space_kind::kCompactionSpaceForScavenge,
        );
        (*this).rng_ = __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_new_0c043();
        (*this).is_logging_ = is_logging;
        (*this).shared_string_table_ =
            FlagValues::shared_string_table.to_bool() && Isolate::has_shared_space(Heap::isolate(heap));
        (*this).mark_shared_heap_ = Isolate::is_shared_space_isolate(Heap::isolate(heap));
        (*this).shortcut_strings_ = Heap::CanShortcutStringsDuringGC(heap, garbage_collector::SCAVENGER);
        (*this).should_handle_weak_objects_weakly_ = should_handle_weak_objects_weakly;
        (*this).promote_all_young_objects_ = promote_all_young_objects;
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            __Cr_optional_15d95::<RandomNumberGenerator>::emplace_isize_0(
                &raw mut (*this).rng_,
                &mut RandomNumberGenerator::NextInt64(Isolate::fuzzer_rng(Heap::isolate((*this).heap_))),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn ShouldEagerlyProcessPromotedList(this: *const Self) -> bool {
        // Threshold when to prioritize processing of the promoted list. Right
        // now we only look into the regular object list.
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::PushSegmentSize(
            &raw const (*this).local_promoted_list_,
        ) >= Scavenger_ShouldEagerlyProcessPromotedList_kProcessPromotedListThreshold as usize
    }
}

/// Threshold when to prioritize processing of the promoted list. Right
/// now we only look into the regular object list.
pub const Scavenger_ShouldEagerlyProcessPromotedList_kProcessPromotedListThreshold: i32 =
    Worklist::<Scavenger_ScavengedObjectListEntry, 256>::base_kMinSegmentSize_e1d66 / 2;

impl Scavenger {
    #[inline]
    pub unsafe fn SynchronizePageAccess(this: *const Self, object: Tagged_MaybeObject) {}

    /// Tries to allocate a new target and migrate `object` over to it. Returns
    /// false if the space could not be allocated. Will return true if the object
    /// was migrated and the `slot` was updated, independent of whether this
    /// migrate operation copied the object or some other racing operation
    /// succeeded.
    #[inline(always)]
    pub unsafe fn TryMigrateObject_CompressedHeapObjectSlot_Lambda(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: Scavenger_SemiSpaceCopyObject_Lambda<CompressedHeapObjectSlot>,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            Self::SynchronizePageAccess(
                this,
                Tagged_MaybeObject::internal_new_T_674_85e65::<HeapObjectReference>(slot.op_deref()),
            );
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size))
                    .wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, target);
        Scavenger_SemiSpaceCopyObject_Lambda::<CompressedHeapObjectSlot>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn TryMigrateObject_CompressedHeapObjectSlot<const N: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_Lambda<CompressedHeapObjectSlot, N>,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            Self::SynchronizePageAccess(
                this,
                Tagged_MaybeObject::internal_new_T_674_85e65::<HeapObjectReference>(slot.op_deref()),
            );
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size))
                    .wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_Lambda::<CompressedHeapObjectSlot, N>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn TryMigrateObject<const N: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: Scavenger_PromoteObject_Lambda<FullHeapObjectSlot, N>,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size))
                    .wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, target);
        Scavenger_PromoteObject_Lambda::<FullHeapObjectSlot, N>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn PromoteObject_CompressedHeapObjectSlot<const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if PROMOTION_HEAP_CHOICE == Self::kPromoteIntoLocalHeap { OLD_SPACE } else { SHARED_SPACE };
        Self::TryMigrateObject_CompressedHeapObjectSlot::<PROMOTION_HEAP_CHOICE>(
            this,
            map,
            slot,
            object,
            object_size,
            target_space,
            Scavenger_PromoteObject_Lambda::<CompressedHeapObjectSlot, PROMOTION_HEAP_CHOICE> {
                this_: this,
                map,
                object_fields,
                object_size,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline(always)]
    pub unsafe fn PromoteObject<const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        let target_space: AllocationSpace =
            if PROMOTION_HEAP_CHOICE == Self::kPromoteIntoLocalHeap { OLD_SPACE } else { SHARED_SPACE };
        Self::TryMigrateObject::<PROMOTION_HEAP_CHOICE>(
            this,
            map,
            slot,
            object,
            object_size,
            target_space,
            Scavenger_PromoteObject_Lambda::<FullHeapObjectSlot, PROMOTION_HEAP_CHOICE> {
                this_: this,
                map,
                object_fields,
                object_size,
                _of: std::marker::PhantomData,
            },
        )
    }

    /// Different cases for object evacuation.
    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault_CompressedHeapObjectSlot<const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject_CompressedHeapObjectSlot::<PROMOTION_HEAP_CHOICE>(
            this,
            map,
            slot,
            object,
            object_size,
            object_fields,
        ) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_CompressedHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_CompressedHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline(always)]
    pub unsafe fn EvacuateObjectDefault<const PROMOTION_HEAP_CHOICE: u32>(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if Self::HandleLargeObject(this, map, object, object_size, object_fields) {
            return REMOVE_SLOT;
        }
        if !Self::ShouldBePromoted(this, object.address()) {
            // A semi-space copy may fail due to fragmentation. In that case, we
            // try to promote the object.
            if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
                return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
            }
        }
        // We may want to promote this object if the object was already semi-space
        // copied in a previous young generation GC or if the semi-space copy above
        // failed.
        if Self::PromoteObject::<PROMOTION_HEAP_CHOICE>(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        // If promotion failed, we try to copy the object to the other semi-space.
        if Self::SemiSpaceCopyObject_FullHeapObjectSlot(this, map, slot, object, object_size, object_fields) {
            return RememberedSetEntryNeeded_FullHeapObjectSlot((*this).heap_, slot);
        }
        Heap::FatalProcessOutOfMemory(Self::heap(this), c"Scavenger: semi-space copy".as_ptr())
    }

    #[inline(always)]
    pub unsafe fn TryMigrateObject_FullHeapObjectSlot_Lambda(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        source: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        space: AllocationSpace,
        on_success: Scavenger_SemiSpaceCopyObject_Lambda<FullHeapObjectSlot>,
    ) -> bool {
        // GCMole suppression: TryMigrateObject runs inside Scavenger GC and
        // cannot trigger re-entrant GC.
        // We should never reach this path for large objects.
        let mut target = Tagged_HeapObject::new();
        if !EvacuationAllocator::Allocate(
            &raw mut (*this).allocator_,
            space,
            object_size,
            HeapObject::RequiredAlignment_AllocationSpace(space, map),
        )
        .To_HeapObject(&raw mut target)
        {
            return false;
        }
        // This CAS can be relaxed because we do not access the object body if the
        // object was already copied by another thread. We only access the page header
        // of such objects and this is safe because of the memory fence after page
        // header initialization.
        if !HeapObject::relaxed_compare_and_swap_map_word_forwarded(source.op_arrow(), MapWord::FromMap(map), target) {
            // Other task migrated the object.
            EvacuationAllocator::FreeLast(&raw mut (*this).allocator_, space, target, object_size);
            let map_word = HeapObject::map_word_RelaxedLoadTag(source.op_arrow(), kRelaxedLoad);
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, map_word.ToForwardingAddress(source));
            return true;
        }
        // Copy the content of source to target. Note that we do this on purpose
        // *after* the CAS. This avoids copying of the object in the (unlikely)
        // failure case. It also helps us to ensure that we do not rely on non-relaxed
        // memory ordering for the CAS above.
        HeapObject::set_map_word(target.op_arrow(), map, kRelaxedStore);
        Heap::CopyBlock(
            target.address().wrapping_add(kTaggedSize as usize),
            source.address().wrapping_add(kTaggedSize as usize),
            StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_68e01(
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size))
                    .wrapping_sub(kTaggedSize as u32),
            ),
        );
        if (*this).is_logging_ {
            // TODO(425150995): We should have uint versions for allocation to avoid
            // introducing OOBs via sign-extended ints along the way.
            Heap::OnMoveEvent(
                Self::heap(this),
                source,
                target,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as i32,
            );
        }
        UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, target);
        Scavenger_SemiSpaceCopyObject_Lambda::<FullHeapObjectSlot>::call(&raw const on_success, target);
        true
    }

    #[inline(always)]
    pub unsafe fn SemiSpaceCopyObject_CompressedHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        Self::TryMigrateObject_CompressedHeapObjectSlot_Lambda(
            this,
            map,
            slot,
            object,
            object_size,
            NEW_SPACE,
            Scavenger_SemiSpaceCopyObject_Lambda::<CompressedHeapObjectSlot> {
                this_: this,
                map,
                object_fields,
                object_size,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline(always)]
    pub unsafe fn SemiSpaceCopyObject_FullHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: Tagged_HeapObject,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        Self::TryMigrateObject_FullHeapObjectSlot_Lambda(
            this,
            map,
            slot,
            object,
            object_size,
            NEW_SPACE,
            Scavenger_SemiSpaceCopyObject_Lambda::<FullHeapObjectSlot> {
                this_: this,
                map,
                object_fields,
                object_size,
                _of: std::marker::PhantomData,
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_SemiSpaceCopyObject_Lambda<THeapObjectSlot> {
    pub this_: *mut Scavenger,
    pub map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub object_fields: ObjectFields,
    pub object_size: StrongAlias<HeapObjectSizeTag, u32>,
    pub _of: std::marker::PhantomData<THeapObjectSlot>,
}

impl<THeapObjectSlot: Copy> Scavenger_SemiSpaceCopyObject_Lambda<THeapObjectSlot> {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).copied_size_ = (*(*this).this_)
            .copied_size_
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const (*this).object_size) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
                &raw mut (*(*this).this_).local_copied_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_PromoteObject_Lambda<THeapObjectSlot, const PROMOTION_HEAP_CHOICE: u32> {
    pub this_: *mut Scavenger,
    pub map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub object_fields: ObjectFields,
    pub object_size: StrongAlias<HeapObjectSizeTag, u32>,
    pub _of: std::marker::PhantomData<THeapObjectSlot>,
}

impl<THeapObjectSlot: Copy, const PROMOTION_HEAP_CHOICE: u32>
    Scavenger_PromoteObject_Lambda<THeapObjectSlot, PROMOTION_HEAP_CHOICE>
{
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_HeapObject) {
        (*(*this).this_).promoted_size_ =
            (*(*this).this_).promoted_size_.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_const(
                &raw const (*this).object_size,
            ) as usize);
        if (*this).object_fields == object_fields::kMaybePointers {
            Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
                &raw mut (*(*this).this_).local_promoted_list_,
                Scavenger_ScavengedObjectListEntry { heap_object: target, map: (*this).map, size: (*this).object_size },
            );
        }
    }
}

impl Scavenger {
    #[inline(always)]
    pub unsafe fn HandleLargeObject(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: Tagged_HeapObject,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> bool {
        // Quick check first: A large object is the first (and only) object on a data
        // page (code pages have a different offset but are never young). This check
        // avoids the page flag access.
        if MemoryChunk::AddressToOffset(object.address()) as usize != MemoryChunkLayout::ObjectStartOffsetInDataPage() {
            return false;
        }
        // Most objects are already filtered out. Use page flags to filter out regular
        // objects at the beginning of a page.
        if !MemoryChunk::InNewLargeObjectSpace(MemoryChunk::FromHeapObject_HeapObject(object)) {
            return false;
        }
        if HeapObject::relaxed_compare_and_swap_map_word_forwarded(object.op_arrow(), MapWord::FromMap(map), object) {
            unordered_map_9342::insert_pair_b12d_ref(
                &raw mut (*this).local_surviving_new_large_objects_,
                &mut pair_b12d::__Cr_new_T_T_155_a811d(object, map),
            );
            (*this).promoted_size_ = (*this)
                .promoted_size_
                .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as usize);
            if object_fields == object_fields::kMaybePointers {
                Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
                    &raw mut (*this).local_promoted_list_,
                    Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
                );
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn ShouldBePromoted(this: *mut Self, object_address: usize) -> bool {
        if (*this).promote_all_young_objects_ {
            return true;
        }
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            return (*v8_flags.p()).scavenger_chaos_mode_threshold.to_u32()
                > RandomNumberGenerator::NextInt_i32(
                    __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_op_arrow_35013(&raw mut (*this).rng_),
                    100,
                ) as u32;
        }
        SemiSpaceNewSpace::ShouldBePromoted(Heap::semi_space_new_space((*this).heap_), object_address)
    }
}

pub unsafe fn RememberedSetEntryNeeded_CompressedHeapObjectSlot(
    heap: *mut Heap,
    slot: CompressedHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = Tagged_HeapObject::new();
    slot.op_deref()
        .base
        .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        );
    let should_keep_slot = Heap::InToPage(heap_object)
        || (Heap::InFromPage_Tagged_HeapObject(heap_object)
            && !BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), heap_object)));
    if should_keep_slot { KEEP_SLOT } else { REMOVE_SLOT }
}

pub unsafe fn RememberedSetEntryNeeded_FullHeapObjectSlot(
    heap: *mut Heap,
    slot: FullHeapObjectSlot,
) -> SlotCallbackResult {
    let mut heap_object = Tagged_HeapObject::new();
    slot.op_deref()
        .base
        .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
            &raw mut heap_object,
        );
    let should_keep_slot = Heap::InToPage(heap_object)
        || (Heap::InFromPage_Tagged_HeapObject(heap_object)
            && !BasePage::will_be_promoted(BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(heap), heap_object)));
    if should_keep_slot { KEEP_SLOT } else { REMOVE_SLOT }
}

impl Scavenger {
    #[inline]
    pub unsafe fn EvacuateThinString_CompressedHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_ {
            let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                InternalizedString,
            >(ThinString::actual(object.op_arrow()));
            // ThinStrings always refer to internalized strings, which are always in old
            // space.
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, actual.base);
            HeapObject::set_map_word_forwarded(object.op_arrow() as *mut HeapObject, actual.base, kRelaxedStore);
            return REMOVE_SLOT;
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateThinString_FullHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: internal_Tagged_c3d49<ThinString, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_ {
            let actual = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                InternalizedString,
            >(ThinString::actual(object.op_arrow()));
            // ThinStrings always refer to internalized strings, which are always in old
            // space.
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, actual.base);
            HeapObject::set_map_word_forwarded(object.op_arrow() as *mut HeapObject, actual.base, kRelaxedStore);
            return REMOVE_SLOT;
        }
        Self::EvacuateObjectDefault::<0>(this, map, slot, object.base, object_size, object_fields::kMaybePointers)
    }

    #[inline]
    pub unsafe fn EvacuateShortcutCandidate_CompressedHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_
            && ConsString::unchecked_second(object.op_arrow())
                .base
                .op_eq::<1>(ReadOnlyRoots::new(Self::heap(this)).empty_string().base.base.base)
        {
            let first = Cast_HeapObject_Object_Tagged(
                ConsString::unchecked_first(object.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(slot, first);
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(first) {
                HeapObject::set_map_word_forwarded(object.op_arrow() as *mut HeapObject, first, kRelaxedStore);
                return REMOVE_SLOT;
            }
            // Use ScavengeObject to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::ScavengeObject_CompressedHeapObjectSlot_1(this, slot, first);
            HeapObject::set_map_word_forwarded(
                object.op_arrow() as *mut HeapObject,
                slot.ToHeapObject(),
                kRelaxedStore,
            );
            return result;
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields::kMaybePointers,
        )
    }

    #[inline]
    pub unsafe fn EvacuateShortcutCandidate_FullHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: internal_Tagged_c3d49<ConsString, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) -> SlotCallbackResult {
        if (*this).shortcut_strings_
            && ConsString::unchecked_second(object.op_arrow())
                .base
                .op_eq::<1>(ReadOnlyRoots::new(Self::heap(this)).empty_string().base.base.base)
        {
            let first = Cast_HeapObject_Object_Tagged(
                ConsString::unchecked_first(object.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(slot, first);
            if !HeapLayout::InYoungGeneration_Tagged_HeapObject(first) {
                HeapObject::set_map_word_forwarded(object.op_arrow() as *mut HeapObject, first, kRelaxedStore);
                return REMOVE_SLOT;
            }
            // Use ScavengeObject to properly handle special string types like
            // ThinStrings, while disallowing ConsString shortcutting to avoid
            // recursion.
            let result = Self::ScavengeObject_FullHeapObjectSlot_1(this, slot, first);
            HeapObject::set_map_word_forwarded(
                object.op_arrow() as *mut HeapObject,
                slot.ToHeapObject(),
                kRelaxedStore,
            );
            return result;
        }
        Self::EvacuateObjectDefault::<0>(this, map, slot, object.base, object_size, object_fields::kMaybePointers)
    }

    #[inline]
    pub unsafe fn EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: CompressedHeapObjectSlot,
        object: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if (*this).shared_string_table_ {
            return Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<1>(
                this,
                map,
                slot,
                object.base,
                object_size,
                object_fields,
            );
        }
        Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
            this,
            map,
            slot,
            object.base,
            object_size,
            object_fields,
        )
    }

    #[inline]
    pub unsafe fn EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        slot: FullHeapObjectSlot,
        object: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        object_size: StrongAlias<HeapObjectSizeTag, u32>,
        object_fields: ObjectFields,
    ) -> SlotCallbackResult {
        if (*this).shared_string_table_ {
            return Self::EvacuateObjectDefault::<1>(this, map, slot, object.base, object_size, object_fields);
        }
        Self::EvacuateObjectDefault::<0>(this, map, slot, object.base, object_size, object_fields)
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_CompressedHeapObjectSlot_1(
        this: *mut Self,
        slot: CompressedHeapObjectSlot,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::EvacuateThinString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ThinString>(source),
                    size,
                )
            }
            kVisitShortcutCandidate => Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<String_>(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_CompressedHeapObjectSlot_0(
        this: *mut Self,
        slot: CompressedHeapObjectSlot,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::EvacuateThinString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ThinString>(source),
                    size,
                )
            }
            kVisitShortcutCandidate => {
                // At the moment we don't allow weak pointers to cons strings.
                Self::EvacuateShortcutCandidate_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ConsString>(source),
                    size,
                )
            }
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_CompressedHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<String_>(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault_CompressedHeapObjectSlot::<0>(
                this,
                map,
                slot,
                source,
                size,
                Map::ObjectFieldsFrom(visitor_id),
            ),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_FullHeapObjectSlot_1(
        this: *mut Self,
        slot: FullHeapObjectSlot,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::EvacuateThinString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ThinString>(source),
                    size,
                )
            }
            kVisitShortcutCandidate => {
                Self::EvacuateObjectDefault::<0>(this, map, slot, source, size, Map::ObjectFieldsFrom(visitor_id))
            }
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<String_>(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault::<0>(this, map, slot, source, size, Map::ObjectFieldsFrom(visitor_id)),
        }
    }

    #[inline(always)]
    pub unsafe fn EvacuateObject_FullHeapObjectSlot_0(
        this: *mut Self,
        slot: FullHeapObjectSlot,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        source: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        let size = HeapObject::SafeSizeFromMap(source.op_arrow(), map);
        // Cannot use ::cast() below because that would add checks in debug mode
        // that require re-reading the map.
        let visitor_id = Map::visitor_id(map.op_arrow());
        match visitor_id {
            kVisitThinString => {
                // At the moment we don't allow weak pointers to thin strings.
                Self::EvacuateThinString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ThinString>(source),
                    size,
                )
            }
            kVisitShortcutCandidate => {
                // At the moment we don't allow weak pointers to cons strings.
                Self::EvacuateShortcutCandidate_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ConsString>(source),
                    size,
                )
            }
            kVisitSeqOneByteString | kVisitSeqTwoByteString => {
                Self::EvacuateInPlaceInternalizableString_FullHeapObjectSlot(
                    this,
                    map,
                    slot,
                    internal_UncheckedCast_Tagged_HeapObject_244_eea31::<String_>(source),
                    size,
                    Map::ObjectFieldsFrom(kVisitSeqOneByteString),
                )
            }
            _ => Self::EvacuateObjectDefault::<0>(this, map, slot, source, size, Map::ObjectFieldsFrom(visitor_id)),
        }
    }

    /// Scavenges an object |object| referenced from slot |p|. |object| is required
    /// to be in from space.
    #[inline]
    pub unsafe fn ScavengeObject_CompressedHeapObjectSlot_1(
        this: *mut Self,
        p: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest = first_word.ToForwardingAddress(object);
            if dest.base.op_eq::<1>(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_CompressedHeapObjectSlot_1(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_CompressedHeapObjectSlot_0(
        this: *mut Self,
        p: CompressedHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest = first_word.ToForwardingAddress(object);
            if dest.base.op_eq::<1>(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_CompressedHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_CompressedHeapObjectSlot_0(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_FullHeapObjectSlot_1(
        this: *mut Self,
        p: FullHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest = first_word.ToForwardingAddress(object);
            if dest.base.op_eq::<1>(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_FullHeapObjectSlot_1(this, p, map, object)
    }

    #[inline]
    pub unsafe fn ScavengeObject_FullHeapObjectSlot_0(
        this: *mut Self,
        p: FullHeapObjectSlot,
        object: Tagged_HeapObject,
    ) -> SlotCallbackResult {
        // Check whether object was already successfully forwarded by the CAS in
        // MigrateObject. No memory ordering required because we only access the page
        // header of a relocated object. Page header initialization uses a memory
        // fence.
        let first_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        // If the first word is a forwarding address, the object has already been
        // copied.
        if first_word.IsForwardingAddress() {
            let dest = first_word.ToForwardingAddress(object);
            if dest.base.op_eq::<1>(object.base) {
                let metadata = MemoryChunk::Metadata_Isolate_ptr(
                    MemoryChunk::FromHeapObject_HeapObject(object),
                    Heap::isolate(Self::heap(this)),
                ) as *const BasePage;
                return if BasePage::will_be_promoted(metadata) || BasePage::is_large(metadata) {
                    REMOVE_SLOT
                } else {
                    KEEP_SLOT
                };
            }
            UpdateHeapObjectReferenceSlot_FullHeapObjectSlot(p, dest);
            // This load forces us to have memory ordering for the map load above. We
            // need to have the page header properly initialized.
            let chunk = MemoryChunk::FromHeapObject_HeapObject(dest);
            return if !(*chunk).InYoungGeneration() || MemoryChunk::IsLargePage(chunk) {
                REMOVE_SLOT
            } else {
                KEEP_SLOT
            };
        }
        let map = first_word.ToMap();
        // Call the slow part of scavenge object.
        Self::EvacuateObject_FullHeapObjectSlot_0(this, p, map, object)
    }

    /// Potentially scavenges an object referenced from |slot| if it is
    /// indeed a HeapObject and resides in from space.
    #[inline]
    pub unsafe fn CheckAndScavengeObject_CompressedMaybeObjectSlot(
        this: *mut Self,
        heap: *mut Heap,
        slot: CompressedMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object = slot.op_deref();
        if Heap::InFromPage_Tagged_MaybeObject(object) {
            let heap_object = object.base.GetHeapObject::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>();
            let result = Self::ScavengeObject_CompressedHeapObjectSlot_0(
                this,
                CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::InToPage_Tagged_MaybeObject(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        REMOVE_SLOT
    }

    #[inline]
    pub unsafe fn CheckAndScavengeObject_FullMaybeObjectSlot(
        this: *mut Self,
        heap: *mut Heap,
        slot: FullMaybeObjectSlot,
    ) -> SlotCallbackResult {
        let object = slot.op_deref();
        if Heap::InFromPage_Tagged_MaybeObject(object) {
            let heap_object = object.base.GetHeapObject::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>();
            let result = Self::ScavengeObject_FullHeapObjectSlot_0(
                this,
                FullHeapObjectSlot::new_T::<FullMaybeObjectSlot>(slot.base),
                heap_object,
            );
            return result;
        } else if Heap::InToPage_Tagged_MaybeObject(object) {
            // Already updated slot. This can happen e.g. when a slot is found in both
            // the OLD_TO_NEW and OLD_TO_NEW_BACKGROUND remembered sets.
            return KEEP_SLOT;
        }
        // Slots can point to old space if the slot has been updated since it was
        // recorded. We remove the redundant slot now.
        REMOVE_SLOT
    }

    #[inline(always)]
    pub unsafe fn ShouldRecordWeakObject_0(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return false;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.ToForwardingAddress(object);
        slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
        if HeapLayout::InYoungGeneration_Tagged_HeapObject(new_object) {
            // `host` is younger than `object`, but in rare cases `host`
            // could be promoted to old gen while `object` remains in young gen.
            // For such cases it is needed to update the old-to-new remembered set.
            AddToRememberedSet::<0, 0>((*this).heap_, host, slot.base.address());
        }
        false
    }

    #[inline(always)]
    pub unsafe fn ShouldRecordWeakObject_1(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
    ) -> bool {
        let object = Cast_HeapObject_Object_Tagged(slot.load(), SourceLocation::CurrentIfDebug());
        if !HeapLayout::InYoungGeneration_Tagged_HeapObject(object) {
            return false;
        }
        let map_word = HeapObject::map_word_RelaxedLoadTag(object.op_arrow(), kRelaxedLoad);
        if !map_word.IsForwardingAddress() {
            // Not scavenged yet, add to worklist for processing after scavenging.
            return true;
        }
        let new_object = map_word.ToForwardingAddress(object);
        slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_object.base));
        false
    }

    pub unsafe fn RecordJSWeakRefIfNeeded_0(
        this: *mut Self,
        js_weak_ref: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
    ) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        if Self::ShouldRecordWeakObject_0(
            this,
            js_weak_ref.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            ),
        ) {
            Worklist_Tagged_JSWeakRef_64_Local::Push(&raw mut (*this).local_js_weak_refs_list_, js_weak_ref);
        }
    }

    pub unsafe fn RecordJSWeakRefIfNeeded_1(
        this: *mut Self,
        js_weak_ref: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
    ) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        if Self::ShouldRecordWeakObject_1(
            this,
            js_weak_ref.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*js_weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            ),
        ) {
            Worklist_Tagged_JSWeakRef_64_Local::Push(&raw mut (*this).local_js_weak_refs_list_, js_weak_ref);
        }
    }

    pub unsafe fn RecordWeakCellIfNeeded_0(
        this: *mut Self,
        weak_cell: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
    ) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        let should_record_for_target = Self::ShouldRecordWeakObject_0(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            ),
        );
        let should_record_for_unregister_token_ = Self::ShouldRecordWeakObject_0(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
            ),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            Worklist_Tagged_WeakCell_64_Local::Push(&raw mut (*this).local_weak_cells_list_, weak_cell);
        }
    }

    pub unsafe fn RecordWeakCellIfNeeded_1(
        this: *mut Self,
        weak_cell: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
    ) {
        if !Self::ShouldHandleWeakObjectsWeakly(this) {
            return;
        }
        let should_record_for_target = Self::ShouldRecordWeakObject_1(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            ),
        );
        let should_record_for_unregister_token_ = Self::ShouldRecordWeakObject_1(
            this,
            weak_cell.base,
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
            ),
        );
        if should_record_for_target || should_record_for_unregister_token_ {
            Worklist_Tagged_WeakCell_64_Local::Push(&raw mut (*this).local_weak_cells_list_, weak_cell);
        }
    }

    pub unsafe fn RememberPromotedEphemeron(
        this: *mut Self,
        mut table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        index: i32,
    ) {
        let indices = unordered_map_5a3f::emplace_4364(
            &raw mut (*this).local_ephemeron_remembered_set_,
            &raw mut table,
            &mut rt::scoped(flat_hash_set_i32_Hash_i32_e113::absl_new_5aaa5()).0,
        );
        container_internal_raw_hash_set_60269::<FlatHashSetPolicy<i32>>::insert_i32(
            &raw mut (*indices.first.op_arrow()).second
                as *mut container_internal_raw_hash_set_60269<FlatHashSetPolicy<i32>>,
            index,
        );
    }

    /// Entry point for scavenging an old generation page. For scavenging single
    /// objects see RootScavengingVisitor and ScavengerCopiedObjectVisitor below.
    pub unsafe fn ScavengePage(this: *mut Self, page: *mut MutablePage) {
        let record_old_to_shared_slots = Isolate::has_shared_space(Heap::isolate((*this).heap_));
        let chunk = BasePage::Chunk(page as *mut BasePage);
        if !MutablePage::internal_slot_set_127_3b083::<0>(page).is_null() {
            RememberedSet::<0>::internal_IterateAndTrackEmptyBuckets_Lambda_MutablePage_ptr_Lambda_Local_ptr_208_9a23a(
                page,
                Scavenger_ScavengePage_Lambda_2481 { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks_,
            );
        }
        if BasePage::is_executable(page as *const BasePage) {
            let mut slot_updates = vector_4946::new();
            let _slot_updates = rt::guard(&raw mut slot_updates);
            // The code running write access to executable memory poses CFI attack
            // surface and needs to be kept to a minimum. So we do the iteration in
            // two rounds. First we iterate the slots and scavenge objects and in the
            // second round with write access, we only perform the pointer updates.
            let typed_slot_count = RememberedSet::<0>::internal_IterateTyped_Lambda_MutablePage_ptr_Lambda_274_47fae(
                page,
                Scavenger_ScavengePage_Lambda_2502 {
                    this_: this,
                    chunk,
                    page,
                    record_old_to_shared_slots,
                    slot_updates: &raw mut slot_updates,
                },
            );
            // Typed slots only exist in code objects. Since code is never young, it is
            // safe to release an empty typed slot set as no other scavenge thread will
            // attempt to promote to the page and write to the slot set.
            if typed_slot_count == 0 {
                MutablePage::ReleaseTypedSlotSet(page, OLD_TO_NEW);
            }
            rt::local!(jit_page, WritableJitPage);
            ThreadIsolation::LookupWritableJitPage(
                jit_page,
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage),
            );
            let _jit_page = rt::guard(jit_page);
            for slot_update in
                rt::each(vector_4946::begin(&raw mut slot_updates).__i_, vector_4946::end(&raw mut slot_updates).__i_)
            {
                let new_target = *get_0_17f7(slot_update);
                let slot_type = *get_1_e628(slot_update);
                let slot_address = *get_2_58fe(slot_update);
                let mut jit_allocation = rt::room!(WritableJitAllocation);
                WritableJitPage::LookupAllocationContaining(&raw mut jit_allocation, jit_page, slot_address);
                let _jit_allocation = rt::guard(&raw mut jit_allocation);
                UpdateTypedSlotHelper::internal_UpdateTypedSlot_Lambda_WritableJitAllocation_ref_Heap_ptr_SlotType_usi_3f2ec(&raw mut jit_allocation, (*this).heap_, slot_type, slot_address, Scavenger_ScavengePage_Lambda_2538 { new_target });
            }
        }
        if !MutablePage::internal_slot_set_127_3b083::<1>(page).is_null() {
            RememberedSet::<1>::internal_IterateAndTrackEmptyBuckets_Lambda_MutablePage_ptr_Lambda_Local_ptr_208_0c9b8(
                page,
                Scavenger_ScavengePage_Lambda_2550 { this_: this, chunk, page, record_old_to_shared_slots },
                &raw mut (*this).local_empty_chunks_,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2481 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl Scavenger_ScavengePage_Lambda_2481 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result =
            Scavenger::CheckAndScavengeObject_CompressedMaybeObjectSlot((*this).this_, (*(*this).this_).heap_, slot);
        // A new space string might have been promoted into the shared heap
        // during GC.
        if result == REMOVE_SLOT && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot,
            );
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2502 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
    pub slot_updates: *mut vector_4946,
}

impl Scavenger_ScavengePage_Lambda_2502 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot_type: SlotType, slot_address: usize) -> SlotCallbackResult {
        let old_target = UpdateTypedSlotHelper::GetTargetObject((*(*this).this_).heap_, slot_type, slot_address);
        let mut new_target = old_target;
        let slot = FullMaybeObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut new_target as *mut TaggedImpl<1, usize>);
        let result =
            Scavenger::CheckAndScavengeObject_FullMaybeObjectSlot((*this).this_, Scavenger::heap((*this).this_), slot);
        if result == REMOVE_SLOT && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedTyped(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot_type,
                slot_address,
                slot.op_deref(),
            );
        }
        if new_target.base.op_ne::<1>(old_target.base) {
            vector_4946::emplace_back_83fd((*this).slot_updates, new_target, slot_type, slot_address);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2538 {
    pub new_target: Tagged_HeapObject,
}

impl Scavenger_ScavengePage_Lambda_2538 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: FullMaybeObjectSlot) -> SlotCallbackResult {
        slot.store(Tagged_MaybeObject::new_HeapObject((*this).new_target));
        KEEP_SLOT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scavenger_ScavengePage_Lambda_2550 {
    pub this_: *mut Scavenger,
    pub chunk: *mut MemoryChunk,
    pub page: *mut MutablePage,
    pub record_old_to_shared_slots: bool,
}

impl Scavenger_ScavengePage_Lambda_2550 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: CompressedMaybeObjectSlot) -> SlotCallbackResult {
        let result =
            Scavenger::CheckAndScavengeObject_CompressedMaybeObjectSlot((*this).this_, (*(*this).this_).heap_, slot);
        // A new space string might have been promoted into the shared heap
        // during GC.
        if result == REMOVE_SLOT && (*this).record_old_to_shared_slots {
            Scavenger::CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
                (*this).this_,
                (*this).chunk,
                (*this).page,
                slot,
            );
        }
        result
    }
}

impl Scavenger {
    /// Processes remaining work (=objects) after single objects have been
    /// manually scavenged using ScavengeObject or CheckAndScavengeObject.
    pub unsafe fn Process(this: *mut Self, delegate: *mut JobDelegate) {
        let mut copied_object_visitor = ScavengerCopiedObjectVisitor::new(this);
        let mut promoted_object_visitor = ScavengerPromotedObjectVisitor::new(this);
        let mut done = false;
        let mut objects: usize = 0;
        loop {
            done = true;
            let mut entry = Scavenger_ScavengedObjectListEntry::new();
            while !Self::ShouldEagerlyProcessPromotedList(this)
                && Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Pop_ScavengedObjectListEntry_ptr(
                    &raw mut (*this).local_copied_list_,
                    &raw mut entry,
                )
            {
                HeapVisitor::<ScavengerCopiedObjectVisitor>::internal_Visit_Tagged_Map_Tagged_HeapObject_SafeHeapObjectSize_01860(&raw mut copied_object_visitor.base.base.base.base, entry.map, entry.heap_object, entry.size);
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::kInterruptThreshold as usize
                    == 0
                {
                    if !Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::IsGlobalEmpty(
                        &raw const (*this).local_copied_list_,
                    ) {
                        ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
                    }
                }
            }
            while Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Pop_ScavengedObjectListEntry_ptr(
                &raw mut (*this).local_promoted_list_,
                &raw mut entry,
            ) {
                HeapVisitor::<ScavengerPromotedObjectVisitor>::internal_Visit_Tagged_Map_Tagged_HeapObject_SafeHeapObjectSize_b18a7(&raw mut promoted_object_visitor.base.base.base.base, entry.map, entry.heap_object, entry.size);
                done = false;
                if !delegate.is_null() && {
                    objects = objects.wrapping_add(1);
                    objects
                } % Self::kInterruptThreshold as usize
                    == 0
                {
                    if !Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::IsGlobalEmpty(
                        &raw const (*this).local_promoted_list_,
                    ) {
                        ((**(delegate as *const *const JobDelegate_vtable)).NotifyConcurrencyIncrease)(delegate);
                    }
                }
            }
            if done {
                break;
            }
        }
    }

    /// Finalize the Scavenger. Needs to be called from the main thread.
    pub unsafe fn Finalize(this: *mut Self, surviving_new_large_objects: *mut vector_6a07) {
        let mut begin_1 = unordered_map_5a3f::begin(&raw mut (*this).local_ephemeron_remembered_set_);
        let end_1 = unordered_map_5a3f::end(&raw mut (*this).local_ephemeron_remembered_set_);
        while !__Cr_op_eq_T_T_95895::<
            internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
            flat_hash_set_i32_Hash_i32_e113,
        >(begin_1, end_1)
        {
            let it = begin_1.op_deref() as *const pair_0cf4;
            {
                rt::temp!(t_1, flat_hash_set_i32_Hash_i32_e113);
                EphemeronRememberedSet::RecordEphemeronKeyWrites(
                    Heap::ephemeron_remembered_set(Self::heap(this)),
                    (*it).first,
                    {
                        flat_hash_set_i32_Hash_i32_e113::ctor(t_1.p(), &raw const (*it).second);
                        t_1.live()
                    },
                );
            }
            __hash_map_iterator::<__hash_iterator_7535>::op_inc(&raw mut begin_1);
        }
        Heap::IncrementNewSpaceSurvivingObjectSize(Self::heap(this), (*this).copied_size_);
        Heap::IncrementPromotedObjectsSize(Self::heap(this), (*this).promoted_size_);
        vector_6a07::emplace_back_3c8d(
            surviving_new_large_objects,
            &raw mut (*this).local_surviving_new_large_objects_,
        );
        EvacuationAllocator::Finalize(&raw mut (*this).allocator_);
        Worklist_Local::<*mut MutablePage, 64>::Publish(&raw mut (*this).local_empty_chunks_);
        Worklist_Tagged_EphemeronHashTable_128_Local::Publish(&raw mut (*this).local_ephemeron_table_list_);
        Worklist_Tagged_JSWeakRef_64_Local::Publish(&raw mut (*this).local_js_weak_refs_list_);
        Worklist_Tagged_WeakCell_64_Local::Publish(&raw mut (*this).local_weak_cells_list_);
    }

    pub unsafe fn Publish(this: *mut Self) {
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Publish(&raw mut (*this).local_copied_list_);
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Publish(&raw mut (*this).local_promoted_list_);
    }

    pub unsafe fn AddEphemeronHashTable(
        this: *mut Self,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
    ) {
        Worklist_Tagged_EphemeronHashTable_128_Local::Push(&raw mut (*this).local_ephemeron_table_list_, table);
    }

    #[inline]
    pub unsafe fn CheckOldToNewSlotForSharedUntyped_CompressedMaybeObjectSlot(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot: CompressedMaybeObjectSlot,
    ) {
        let object = slot.op_deref();
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            RememberedSet::<3>::internal_Insert_MutablePage_ptr_usize_95_e484f::<3>(
                page,
                MemoryChunk::Offset(chunk, slot.base.address()),
            );
        }
    }

    #[inline]
    pub unsafe fn CheckOldToNewSlotForSharedTyped(
        this: *mut Self,
        chunk: *mut MemoryChunk,
        page: *mut MutablePage,
        slot_type: SlotType,
        slot_address: usize,
        new_target: Tagged_MaybeObject,
    ) {
        let mut heap_object = Tagged_HeapObject::new();
        if new_target
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
            && HeapLayout::InWritableSharedSpace(heap_object)
        {
            let offset = MemoryChunk::Offset(chunk, slot_address);
            let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(MutablePage::mutex(page)));
            RememberedSet::<3>::InsertTyped::<3>(page, slot_type, offset as u32);
        }
    }

    /// Returns true if the object is a large young object, and false otherwise.
    pub unsafe fn PromoteIfLargeObject(this: *mut Self, object: Tagged_HeapObject) -> bool {
        let map = HeapObject::map(object.op_arrow());
        Self::HandleLargeObject(
            this,
            map,
            object,
            HeapObject::SafeSizeFromMap(object.op_arrow(), map),
            Map::ObjectFieldsFrom(Map::visitor_id(map.op_arrow())),
        )
    }

    pub unsafe fn PinAndPushObject(
        this: *mut Self,
        metadata: *mut MutablePage,
        object: Tagged_HeapObject,
        map_word: MapWord,
    ) {
        let map = map_word.ToMap();
        let object_size = HeapObject::SafeSizeFromMap(object.op_arrow(), map);
        HeapObject::set_map_word_forwarded(object.op_arrow(), object, kRelaxedStore);
        if BasePage::will_be_promoted(metadata as *const BasePage) {
            Self::PushPinnedPromotedObject(this, object, map, object_size);
        } else {
            Self::PushPinnedObject(this, object, map, object_size);
        }
    }

    pub unsafe fn PushPinnedObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
            &raw mut (*this).local_copied_list_,
            Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).copied_size_ = (*this)
            .copied_size_
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as usize);
    }

    pub unsafe fn PushPinnedPromotedObject(
        this: *mut Self,
        object: Tagged_HeapObject,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        mut object_size: StrongAlias<HeapObjectSizeTag, u32>,
    ) {
        Worklist_Local::<Scavenger_ScavengedObjectListEntry, 256>::Push_ScavengedObjectListEntry(
            &raw mut (*this).local_promoted_list_,
            Scavenger_ScavengedObjectListEntry { heap_object: object, map, size: object_size },
        );
        (*this).promoted_size_ = (*this)
            .promoted_size_
            .wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as usize);
    }
}

impl RootScavengeVisitor {
    pub unsafe fn VisitRootPointer(this: *mut Self, root: Root, description: *const i8, p: FullObjectSlot) {
        Self::ScavengePointer(this, p);
    }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Copy all HeapObject pointers in [start, end)
        let mut p = start;
        while p.base.op_lt(end.base) {
            Self::ScavengePointer(this, p);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    pub unsafe fn ScavengePointer(this: *mut Self, p: FullObjectSlot) {
        let object = p.op_deref();
        if HeapLayout::InYoungGeneration(object) {
            Scavenger::ScavengeObject_FullHeapObjectSlot_0(
                (*this).scavenger_,
                FullHeapObjectSlot::new_T::<FullObjectSlot>(p.base),
                Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()),
            );
        }
    }

    pub unsafe fn ctor(this: *mut Self, scavenger: *mut Scavenger) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const RootScavengeVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).scavenger_ = scavenger;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Scavenger::Publish((*this).scavenger_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }
}

/// Remove this crashkey after chromium:1010312 is fixed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedFullHeapCrashKey {
    pub active_: bool,
}

impl rt::Destroy for ScopedFullHeapCrashKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedFullHeapCrashKey) { ScopedFullHeapCrashKey::dtor(this) }
}

/// A semi-space copying garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScavengerCollector {
    pub heap_: *mut Heap,
    pub quarantined_page_sweeper_: unique_ptr_QuarantinedPageSweeper,
}
