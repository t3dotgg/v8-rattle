// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/concurrent-marking.cc, src/heap/concurrent-marking.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{
    JobDelegate, JobDelegate_vtable, JobHandle_vtable, JobTask, Platform, Platform_vtable, TaskPriority, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_bool_0, __atomic_base_usize_0, atomic_i32,
};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__functional::hash::__Cr_hash_1c9ed;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, make_unique_T_712, unique_ptr_JobHandle, unique_ptr_MinorMarkingState,
    unique_ptr_TypedSlots,
};
use crate::lib::__optional::comparison::__Cr_op_eq_T_T_206_3472d;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_598_adfe9, __Cr_get_T_598_ee0ff};
use crate::lib::__vector::vector::{vector_ContextWorklistPair, vector_unique_ptr_TaskState};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_4f109, __Cr_source_location___impl_value_f3392, source_location,
};
use crate::lib::string_view::basic_string_view;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    GarbageCollector, PtrComprCageBase, TrustedPointerMode, garbage_collector, kAcquireLoad, thread_kind,
};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_TaskState_0;
use crate::src::execution::isolate::{Isolate, SetCurrentIsolateScope};
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base::cached_unordered_map::CachedUnorderedMap_MutablePage_ptr_1ffc;
use crate::src::heap::base::worklist::{Worklist, Worklist_Local};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::gc_tracer::{GCTracer, GCTracer_Scope};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_visitor::HeapVisitor;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_visitor::{FullMarkingVisitorBase, MarkingVisitorBase};
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::heap::minor_mark_sweep::{
    MinorMarkSweepCollector, YoungGenerationRememberedSetsMarkingWorklist,
    YoungGenerationRememberedSetsMarkingWorklist_Local,
};
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
use crate::src::heap::pending_allocations::{YoungPendingAllocations, YoungPendingAllocations_Snapshot};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::heap::weak_object_worklists::{Ephemeron, WeakObjects, WeakObjects_Local};
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::init::v8::V8;
use crate::src::objects::casting::SbxCast_MutablePage_BasePage;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::IsFreeSpaceOrFillerMap;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::slots::{ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::utils::utils::TimedScope;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_79a49, raw_hash_set_2e8c_iterator,
};

/// This class caches page live bytes during concurrent marking. This
/// avoids costly CAS operations on MutablePage::live_byte_count_ for
/// each traced object.
///
/// Page live bytes are cached in a fixed-size hash map. In the case of
/// collisions the existing entry is simply written back to
/// MutablePage::live_byte_count_ with a CAS. Afterwards it can be
/// replaced with the new entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLiveBytesMap {
    pub map_: __Cr_array_b7f31<MemoryChunkLiveBytesMap_Entry, 32>,
}

impl MemoryChunkLiveBytesMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).map_ = __Cr_array_b7f31::<MemoryChunkLiveBytesMap_Entry, 32> {
            __elems_: [MemoryChunkLiveBytesMap_Entry { page: std::ptr::null_mut::<MutablePage>(), live_bytes: 0 }; 32],
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLiveBytesMap_Entry {
    pub page: *mut MutablePage,
    pub live_bytes: isize,
}

impl MemoryChunkLiveBytesMap {
    pub const kTableSize: usize = 32;

    #[inline]
    pub unsafe fn lookup_entry(this: *mut Self, page: *mut MutablePage) -> *mut MemoryChunkLiveBytesMap_Entry {
        let hash = __Cr_hash_1c9ed::<*mut MutablePage> { _empty: 0, _of: std::marker::PhantomData }.call(page);
        __Cr_array_b7f31::<MemoryChunkLiveBytesMap_Entry, 32>::op_index(&raw mut (*this).map_, hash % Self::kTableSize)
    }

    pub unsafe fn Increment(this: *mut Self, page: *mut MutablePage, bytes: isize) {
        let entry = Self::lookup_entry(this, page);
        if (*entry).page == page {
            (*entry).live_bytes = (*entry).live_bytes.wrapping_add(bytes);
        } else if (*entry).page.is_null() {
            (*entry).page = page;
            (*entry).live_bytes = bytes;
        } else {
            // Write back the existing entry.
            MutablePage::IncrementLiveBytesAtomically((*entry).page, (*entry).live_bytes);
            // Now just replace it with the new entry.
            (*entry).page = page;
            (*entry).live_bytes = bytes;
        }
    }

    pub unsafe fn Erase(this: *mut Self, page: *mut MutablePage) {
        let entry = Self::lookup_entry(this, page);
        if (*entry).page == page {
            (*entry).page = std::ptr::null_mut::<MutablePage>();
            (*entry).live_bytes = 0;
        }
    }

    pub unsafe fn FlushAndClear(this: *mut Self) {
        for entry in rt::each(
            __Cr_array_b7f31::<MemoryChunkLiveBytesMap_Entry, 32>::begin(&raw mut (*this).map_).__i_,
            __Cr_array_b7f31::<MemoryChunkLiveBytesMap_Entry, 32>::end(&raw mut (*this).map_).__i_,
        ) {
            if !(*entry).page.is_null() {
                MutablePage::IncrementLiveBytesAtomically((*entry).page, (*entry).live_bytes);
                (*entry).page = std::ptr::null_mut::<MutablePage>();
                (*entry).live_bytes = 0;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
    pub memory_chunk_live_bytes_map_: *mut MemoryChunkLiveBytesMap,
    pub memory_chunk_typed_slots_map_: *mut CachedUnorderedMap_MutablePage_ptr_1ffc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ConcurrentMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut ConcurrentMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ConcurrentMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ConcurrentMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ConcurrentMarkingVisitor, usize),
}

pub static ConcurrentMarkingVisitor_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitor_vtable>,)> = rt::Const::new(
    (rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingVisitor_vtable {
            destroy: ConcurrentMarkingVisitor::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_19464(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_df31a(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCustomWeakPointers(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_4a481(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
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
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_4d79a(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_1e1c8(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), p2)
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
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitTrustedPointer(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                    p3,
                )
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_57fc5(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_73e97(p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitTrustedPointerTableEntry(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    p2,
                )
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitJSDispatchTableEntry(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_18680(
                    p0 as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    rt::same_bytes(p1),
                )
            },
        },
    },),
);

impl ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FullMarkingVisitorBase::<Self>::internal_dtor_5e056(this as *mut FullMarkingVisitorBase<Self>);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
        memory_chunk_live_bytes_map: *mut MemoryChunkLiveBytesMap,
        memory_chunk_typed_slots_map: *mut CachedUnorderedMap_MutablePage_ptr_1ffc,
    ) {
        FullMarkingVisitorBase::<Self>::internal_ctor_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_52936(
            this as *mut FullMarkingVisitorBase<Self>,
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) = &raw const ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).memory_chunk_live_bytes_map_ = memory_chunk_live_bytes_map;
        (*this).memory_chunk_typed_slots_map_ = memory_chunk_typed_slots_map;
    }

    /// Implements ephemeron semantics: Marks value if key is already reachable.
    /// Returns true if value was actually marked.
    #[inline]
    pub unsafe fn ProcessEphemeron(this: *mut Self, key: Tagged_HeapObject, value: Tagged_HeapObject) -> bool {
        if (*FullMarkingVisitorBase::<Self>::marking_state(this as *const FullMarkingVisitorBase<Self>))
            .base
            .internal_IsMarked_Tagged_HeapObject_const_70ed4(key)
        {
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).base.base.heap_, value);
            if MarkingVisitorBase::<Self>::MarkObject(
                this as *mut MarkingVisitorBase<Self>,
                key,
                value,
                *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
            ) {
                return true;
            }
        } else if (*FullMarkingVisitorBase::<Self>::marking_state(this as *const FullMarkingVisitorBase<Self>))
            .base
            .internal_IsUnmarked_Tagged_HeapObject_const_18954(value)
        {
            Worklist_Local::<Ephemeron, 64>::Push(
                &raw mut (*(*this).base.base.local_weak_objects_).next_ephemerons_local,
                Ephemeron { key, value },
            );
        }
        false
    }

    #[inline]
    pub unsafe fn RecordSlot_CompressedHeapObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedHeapObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_CompressedObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_CompressedObjectSlot_1(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_CompressedObjectSlot_1_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot_ProtectedMaybeObjectSlot_0(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_ProtectedMaybeObjectSlot_0_Tagged_HeapObject(object, slot, target);
    }

    #[inline]
    pub unsafe fn RecordSlot<T: Copy>(
        this: *mut Self,
        object: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
        target: Tagged_HeapObject,
    ) {
        MarkCompactCollector::RecordSlot_Tagged_HeapObject::<T>(object, slot, target);
    }

    #[inline]
    pub unsafe fn IncrementLiveBytesCached(this: *mut Self, chunk: *mut MutablePage, by: isize) {
        MemoryChunkLiveBytesMap::Increment((*this).memory_chunk_live_bytes_map_, chunk, by);
    }

    #[inline]
    pub unsafe fn RecordRelocSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
        target: Tagged_HeapObject,
    ) {
        if !MarkCompactCollector::ShouldRecordRelocSlot(host, rinfo, target) {
            return;
        }
        let info = MarkCompactCollector::ProcessRelocInfo(host, rinfo, target);
        let typed_slots = CachedUnorderedMap_MutablePage_ptr_1ffc::op_index_MutablePage_ptr_ref(
            (*this).memory_chunk_typed_slots_map_,
            &raw const info.page_metadata,
        );
        if !(*typed_slots).to_bool() {
            unique_ptr_TypedSlots::reset_TypedSlots_ptr(
                typed_slots,
                rt::new_at(rt::operator_new(size_of::<TypedSlots>()) as *mut TypedSlots, TypedSlots::new()),
            );
        }
        TypedSlots::Insert((*typed_slots).op_arrow(), info.slot_type, info.offset);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_TaskState {
    pub marked_bytes: usize,
    pub memory_chunk_live_bytes_map: MemoryChunkLiveBytesMap,
    pub memory_chunk_typed_slots_map: CachedUnorderedMap_MutablePage_ptr_1ffc,
    pub native_context_stats: NativeContextStats,
}

impl ConcurrentMarking_TaskState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).marked_bytes = 0;
        MemoryChunkLiveBytesMap::ctor(&raw mut (*this).memory_chunk_live_bytes_map);
        (*this).memory_chunk_typed_slots_map = CachedUnorderedMap_MutablePage_ptr_1ffc::new();
        (*this).native_context_stats = NativeContextStats::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NativeContextStats::dtor(&raw mut (*this).native_context_stats);
        CachedUnorderedMap_MutablePage_ptr_1ffc::base_dtor_e9ad1(&raw mut (*this).memory_chunk_typed_slots_map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_JobTaskMajor {
    pub base: JobTask,
    pub concurrent_marking_: *mut ConcurrentMarking,
    pub mark_compact_epoch_: u32,
    pub code_flush_mode_: EnumSet<i32, i32>,
    pub should_keep_ages_unchanged_: bool,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_JobTaskMajor_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarking_JobTaskMajor),
    pub delete: unsafe fn(*mut ConcurrentMarking_JobTaskMajor),
    pub Run: unsafe fn(*mut ConcurrentMarking_JobTaskMajor, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ConcurrentMarking_JobTaskMajor, usize) -> usize,
}

pub static ConcurrentMarking_JobTaskMajor_VTABLE: rt::Const<(rt::VTable<ConcurrentMarking_JobTaskMajor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarking_JobTaskMajor_vtable {
            destroy: ConcurrentMarking_JobTaskMajor::dtor,
            delete: |p0| unsafe {
                ConcurrentMarking_JobTaskMajor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentMarking_JobTaskMajor::Run,
            GetMaxConcurrency: ConcurrentMarking_JobTaskMajor::GetMaxConcurrency,
        },
    },));

impl ConcurrentMarking_JobTaskMajor {
    #[inline]
    pub unsafe fn new(
        concurrent_marking: *mut ConcurrentMarking,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
    ) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            concurrent_marking_: concurrent_marking,
            mark_compact_epoch_: mark_compact_epoch,
            code_flush_mode_: code_flush_mode,
            should_keep_ages_unchanged_: should_keep_ages_unchanged,
            trace_id_: concurrent_marking as usize
                ^ GCTracer::CurrentEpoch(Heap::tracer((*concurrent_marking).heap_)) as usize,
        };
        this.base.vptr = &raw const ConcurrentMarking_JobTaskMajor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking_).heap_)));
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::RunMajor(
                (*this).concurrent_marking_,
                delegate,
                (*this).code_flush_mode_,
                (*this).mark_compact_epoch_,
                (*this).should_keep_ages_unchanged_,
            );
        } else {
            let _gc_tracer_scope0 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*(*this).concurrent_marking_).heap_),
                GCTracer_Scope::MC_BACKGROUND_MARKING,
                thread_kind::kBackground,
            ));
            ConcurrentMarking::RunMajor(
                (*this).concurrent_marking_,
                delegate,
                (*this).code_flush_mode_,
                (*this).mark_compact_epoch_,
                (*this).should_keep_ages_unchanged_,
            );
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        ConcurrentMarking::GetMajorMaxConcurrency((*this).concurrent_marking_, worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_JobTaskMinor {
    pub base: JobTask,
    pub concurrent_marking_: *mut ConcurrentMarking,
    pub trace_id_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_JobTaskMinor_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarking_JobTaskMinor),
    pub delete: unsafe fn(*mut ConcurrentMarking_JobTaskMinor),
    pub Run: unsafe fn(*mut ConcurrentMarking_JobTaskMinor, *mut JobDelegate),
    pub GetMaxConcurrency: unsafe fn(*const ConcurrentMarking_JobTaskMinor, usize) -> usize,
}

pub static ConcurrentMarking_JobTaskMinor_VTABLE: rt::Const<(rt::VTable<ConcurrentMarking_JobTaskMinor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarking_JobTaskMinor_vtable {
            destroy: ConcurrentMarking_JobTaskMinor::dtor,
            delete: |p0| unsafe {
                ConcurrentMarking_JobTaskMinor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentMarking_JobTaskMinor::Run,
            GetMaxConcurrency: ConcurrentMarking_JobTaskMinor::GetMaxConcurrency,
        },
    },));

impl ConcurrentMarking_JobTaskMinor {
    #[inline]
    pub unsafe fn new(concurrent_marking: *mut ConcurrentMarking) -> Self {
        let mut this = Self {
            base: JobTask::new(),
            concurrent_marking_: concurrent_marking,
            trace_id_: concurrent_marking as usize
                ^ GCTracer::CurrentEpoch(Heap::tracer((*concurrent_marking).heap_)) as usize,
        };
        this.base.vptr = &raw const ConcurrentMarking_JobTaskMinor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JobTask::dtor(this as *mut JobTask); }

    /// v8::JobTask overrides.
    #[inline]
    pub unsafe fn Run(this: *mut Self, delegate: *mut JobDelegate) {
        // Set the current isolate such that trusted pointer tables etc are
        // available and the cage base is set correctly for multi-cage mode.
        let _isolate_scope =
            rt::scoped(SetCurrentIsolateScope::new(Heap::isolate((*(*this).concurrent_marking_).heap_)));
        if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
            let _gc_tracer_scope1 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*(*this).concurrent_marking_).heap_),
                GCTracer_Scope::MINOR_MS_MARK_PARALLEL,
                thread_kind::kMain,
            ));
            // TRACE_GC is not needed here because the caller opens the right scope.
            ConcurrentMarking::RunMinor((*this).concurrent_marking_, delegate);
        } else {
            let _gc_tracer_scope2 = rt::scoped(GCTracer_Scope::new(
                Heap::tracer((*(*this).concurrent_marking_).heap_),
                GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING,
                thread_kind::kBackground,
            ));
            ConcurrentMarking::RunMinor((*this).concurrent_marking_, delegate);
        }
    }

    #[inline]
    pub unsafe fn GetMaxConcurrency(this: *const Self, worker_count: usize) -> usize {
        ConcurrentMarking::GetMinorMaxConcurrency((*this).concurrent_marking_, worker_count)
    }

    #[inline]
    pub unsafe fn trace_id(this: *const Self) -> usize { (*this).trace_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking_MinorMarkingState {
    pub active_markers_: atomic_i32,
}

impl ConcurrentMarking_MinorMarkingState {
    #[inline]
    pub unsafe fn new() -> Self { Self { active_markers_: atomic_i32::__Cr_new_T_c444d(0) } }

    #[inline(always)]
    pub unsafe fn MarkerStarted(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(&raw mut (*this).active_markers_.base, 1, memory_order_relaxed);
    }

    /// Returns true if all markers are done.
    #[inline(always)]
    pub unsafe fn MarkerDone(this: *mut Self) -> bool {
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(&raw mut (*this).active_markers_.base, 1, memory_order_relaxed) == 1
    }
}

impl ConcurrentMarking {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, weak_objects: *mut WeakObjects) {
        (*this).job_handle_ = unique_ptr_JobHandle::new_157();
        (*this).heap_ = heap;
        (*this).garbage_collector_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        (*this).weak_objects_ = weak_objects;
        (*this).task_state_ = vector_unique_ptr_TaskState::new();
        (*this).total_marked_bytes_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).another_ephemeron_iteration_ = __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false);
        (*this).current_job_trace_id_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        (*this).minor_marking_state_ = unique_ptr_MinorMarkingState::new_157();
        (*this).estimate_concurrency_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        let max_tasks: u32 = if (*v8_flags.p()).concurrent_marking_max_worker_num.to_u32() == 0 {
            let this_1 = V8::GetCurrentPlatform();
            let num_threads: i32 = ((**(this_1 as *const *const Platform_vtable)).NumberOfWorkerThreads)(this_1);
            num_threads as u32
        } else {
            (*v8_flags.p()).concurrent_marking_max_worker_num.to_u32()
        };
        vector_unique_ptr_TaskState::__Cr_reserve_usize_4df19(
            &raw mut (*this).task_state_,
            max_tasks.wrapping_add(1) as usize,
        );
        let mut i: u32 = 0;
        while i <= max_tasks {
            vector_unique_ptr_TaskState::__Cr_emplace_back_T_1091_e9251(
                &raw mut (*this).task_state_,
                &mut rt::scoped(make_unique_TaskState_0()).0,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MinorMarkingState::__Cr_dtor_e449d(&raw mut (*this).minor_marking_state_);
        vector_unique_ptr_TaskState::__Cr_dtor_11022(&raw mut (*this).task_state_);
        unique_ptr_JobHandle::__Cr_dtor_1a1d1(&raw mut (*this).job_handle_);
    }

    pub unsafe fn RunMajor(
        this: *mut Self,
        delegate: *mut JobDelegate,
        code_flush_mode: EnumSet<i32, i32>,
        mark_compact_epoch: u32,
        should_keep_ages_unchanged: bool,
    ) {
        let kBytesUntilInterruptCheck = (64 * KB) as usize;
        let kObjectsUntilInterruptCheck: i32 = 1000;
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            if is_joining_thread {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConcurrentMarkerMajorMainThread".as_ptr(),
                    __size_: 31,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConcurrentMarkerMajorBgThread".as_ptr(),
                    __size_: 29,
                    _of: std::marker::PhantomData,
                }
            },
        );
        let task_id: u8 = ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate).wrapping_add(1);
        let task_state = (*vector_unique_ptr_TaskState::op_index(&raw mut (*this).task_state_, task_id as usize)).get();
        let cpp_heap = CppHeap::From(Heap::cpp_heap((*this).heap_));
        rt::local!(local_marking_worklists, MarkingWorklists_Local);
        MarkingWorklists_Local::ctor(
            local_marking_worklists,
            (*this).marking_worklists_,
            CppHeap::CreateCppMarkingState(cpp_heap),
        );
        let _local_marking_worklists = rt::guard(local_marking_worklists);
        rt::local!(local_weak_objects, WeakObjects_Local);
        WeakObjects_Local::ctor(local_weak_objects, (*this).weak_objects_);
        let _local_weak_objects = rt::guard(local_weak_objects);
        rt::local!(visitor, ConcurrentMarkingVisitor);
        ConcurrentMarkingVisitor::ctor(
            visitor,
            local_marking_worklists,
            local_weak_objects,
            (*this).heap_,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            GCTracer::CodeFlushingIncrease(Heap::tracer((*this).heap_)),
            &raw mut (*task_state).memory_chunk_live_bytes_map,
            &raw mut (*task_state).memory_chunk_typed_slots_map,
        );
        let mut native_context_inferrer = rt::room!(NativeContextInferrer);
        let native_context_stats = &raw mut (*task_state).native_context_stats;
        let mut time_ms = 0.0f64;
        let mut marked_bytes: usize = 0;
        let isolate = Heap::isolate((*this).heap_);
        if (*v8_flags.p()).trace_concurrent_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                isolate,
                c"Starting major concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let mut another_ephemeron_iteration = false;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap_);
        let mut young_pending_snapshot = YoungPendingAllocations_Snapshot::new();
        {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            let mut ephemeron = Ephemeron::new();
            while Worklist_Local::<Ephemeron, 64>::Pop(
                &raw mut (*local_weak_objects).current_ephemerons_local,
                &raw mut ephemeron,
            ) {
                if ConcurrentMarkingVisitor::ProcessEphemeron(visitor, ephemeron.key, ephemeron.value) {
                    another_ephemeron_iteration = true;
                }
            }
            let cage_base = PtrComprCageBase::new_Isolate_ptr(isolate);
            let is_per_context_mode = MarkingWorklists_Local::IsPerContextMode(local_marking_worklists);
            let mut done = false;
            while !done {
                let mut current_marked_bytes: usize = 0;
                let mut objects_processed: i32 = 0;
                while current_marked_bytes < kBytesUntilInterruptCheck
                    && objects_processed < kObjectsUntilInterruptCheck
                {
                    let mut object = Tagged_HeapObject::new();
                    if !MarkingWorklists_Local::Pop(local_marking_worklists, &raw mut object) {
                        done = true;
                        break;
                    }
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        if is_joining_thread {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMajorPerItemMainThread".as_ptr(),
                                __size_: 38,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMajorPerItemBgThread".as_ptr(),
                                __size_: 36,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    objects_processed = objects_processed.wrapping_add(1);
                    YoungPendingAllocations::UpdateSnapshotIfOutdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    let addr = object.address();
                    if YoungPendingAllocations_Snapshot::Contains(&raw const young_pending_snapshot, addr) {
                        MarkingWorklists_Local::PushOnHold(local_marking_worklists, object);
                    } else {
                        let map = HeapObject::map_AcquireLoadTag(object.op_arrow(), kAcquireLoad);
                        // The marking worklist should never contain filler objects.
                        rt::check!(!IsFreeSpaceOrFillerMap(map), V8_Fatal, c"!IsFreeSpaceOrFillerMap(map)");
                        if is_per_context_mode {
                            let mut context: usize = 0;
                            if NativeContextInferrer::Infer(
                                &raw mut native_context_inferrer,
                                cage_base,
                                map,
                                object,
                                &raw mut context,
                            ) {
                                MarkingWorklists_Local::SwitchToContext(local_marking_worklists, context);
                            }
                        }
                        let visited_size =
                            HeapVisitor::<ConcurrentMarkingVisitor>::internal_Visit_Tagged_Map_Tagged_HeapObject_3ee84(
                                visitor as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                                map,
                                object,
                            );
                        ConcurrentMarkingVisitor::IncrementLiveBytesCached(
                            visitor,
                            SbxCast_MutablePage_BasePage(
                                BasePage::FromHeapObject_Isolate_ptr(Heap::isolate((*this).heap_), object),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            visited_size as isize,
                        );
                        if is_per_context_mode {
                            NativeContextStats::IncrementSize(
                                native_context_stats,
                                MarkingWorklists_Local::Context(local_marking_worklists),
                                map,
                                object,
                                visited_size,
                            );
                        }
                        current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                    }
                }
                if objects_processed > 0 {
                    another_ephemeron_iteration = true;
                }
                marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                AsAtomicImpl::<isize>::Relaxed_Store_usize(&raw mut (*task_state).marked_bytes, marked_bytes);
                if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                    break;
                }
            }
            rt::check!(
                Worklist_Local::<Ephemeron, 64>::IsLocalEmpty(
                    &raw const (*local_weak_objects).current_ephemerons_local
                ),
                V8_Fatal,
                c"local_weak_objects.current_ephemerons_local.IsLocalEmpty()"
            );
            MarkingWorklists_Local::Publish(local_marking_worklists);
            WeakObjects_Local::Publish(local_weak_objects);
            AsAtomicImpl::<isize>::Relaxed_Store_usize(&raw mut (*task_state).marked_bytes, 0);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).total_marked_bytes_.base, marked_bytes);
            if another_ephemeron_iteration {
                Self::set_another_ephemeron_iteration(this, true);
            }
        }
        if (*v8_flags.p()).trace_concurrent_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"Major task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn RunMinorImpl_1(this: *mut Self, delegate: *mut JobDelegate) -> usize {
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate);
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap_);
        let mut young_pending_snapshot = YoungPendingAllocations_Snapshot::new();
        rt::local!(visitor, YoungGenerationMarkingVisitor<1>);
        YoungGenerationMarkingVisitor::<1>::internal_ctor_Heap_ptr_13caa(visitor, (*this).heap_);
        let _visitor = rt::guard(visitor);
        let mut remembered_sets = YoungGenerationRememberedSetsMarkingWorklist_Local::new(
            MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector((*this).heap_)),
        );
        let marking_worklists_local = YoungGenerationMarkingVisitor::<1>::marking_worklists_local(visitor);
        let isolate = Heap::isolate((*this).heap_);
        ConcurrentMarking_MinorMarkingState::MarkerStarted((*this).minor_marking_state_.op_arrow());
        loop {
            {
                if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
                    MarkingWorklists_Local::MergeOnHold(marking_worklists_local);
                }
                let mut heap_object = Tagged_HeapObject::new();
                let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    thread_kind::kBackground,
                ));
                while MarkingWorklists_Local::Pop(marking_worklists_local, &raw mut heap_object) {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        if is_joining_thread {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMinorPerItemMainThread".as_ptr(),
                                __size_: 38,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMinorPerItemBgThread".as_ptr(),
                                __size_: 36,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    YoungPendingAllocations::UpdateSnapshotIfOutdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    if YoungPendingAllocations_Snapshot::Contains(
                        &raw const young_pending_snapshot,
                        HeapObject::address(heap_object.op_arrow()),
                    ) {
                        MarkingWorklists_Local::PushOnHold(
                            YoungGenerationMarkingVisitor::<1>::marking_worklists_local(visitor),
                            heap_object,
                        );
                    } else {
                        let map = HeapObject::map(heap_object.op_arrow());
                        let visited_size = HeapVisitor::<YoungGenerationMarkingVisitor<1>>::internal_Visit_Tagged_Map_Tagged_HeapObject_18c9d(visitor as *mut HeapVisitor<YoungGenerationMarkingVisitor<1>>, map, heap_object);
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            YoungGenerationMarkingVisitor::<1>::IncrementLiveBytesCached::<
                                { YoungGenerationMarkingVisitor::<1>::internal_kEntriesMask_98963 },
                            >(
                                visitor, MutablePage::FromHeapObject(isolate, heap_object), visited_size as isize
                            );
                        }
                    }
                    if current_marked_bytes >= ConcurrentMarking_RunMinorImpl_kBytesUntilInterruptCheck || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    }
                        >= ConcurrentMarking_RunMinorImpl_kObjectsUntilInterruptCheck
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                            ConcurrentMarking_MinorMarkingState::MarkerDone((*this).minor_marking_state_.op_arrow());
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !YoungGenerationRememberedSetsMarkingWorklist_Local::ProcessNextItem_YoungGenerationMarkingVisitor_1(
                &raw mut remembered_sets,
                visitor,
            ) {
                break;
            }
        }
        if ConcurrentMarking_MinorMarkingState::MarkerDone((*this).minor_marking_state_.op_arrow()) {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            MinorMarkSweepCollector::RequestGC(Heap::minor_mark_sweep_collector((*this).heap_));
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }

    #[inline(always)]
    pub unsafe fn RunMinorImpl_0(this: *mut Self, delegate: *mut JobDelegate) -> usize {
        let is_joining_thread: bool = ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate);
        let mut marked_bytes: usize = 0;
        let mut current_marked_bytes: usize = 0;
        let mut objects_processed: i32 = 0;
        let young_pending_allocations = Heap::young_pending_allocations((*this).heap_);
        let mut young_pending_snapshot = YoungPendingAllocations_Snapshot::new();
        rt::local!(visitor, YoungGenerationMarkingVisitor<0>);
        YoungGenerationMarkingVisitor::<0>::internal_ctor_Heap_ptr_96bfe(visitor, (*this).heap_);
        let _visitor = rt::guard(visitor);
        let mut remembered_sets = YoungGenerationRememberedSetsMarkingWorklist_Local::new(
            MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector((*this).heap_)),
        );
        let marking_worklists_local = YoungGenerationMarkingVisitor::<0>::marking_worklists_local(visitor);
        let isolate = Heap::isolate((*this).heap_);
        ConcurrentMarking_MinorMarkingState::MarkerStarted((*this).minor_marking_state_.op_arrow());
        loop {
            {
                if ((**(delegate as *const *const JobDelegate_vtable)).IsJoiningThread)(delegate) {
                    MarkingWorklists_Local::MergeOnHold(marking_worklists_local);
                }
                let mut heap_object = Tagged_HeapObject::new();
                let _gc_tracer_scope3 = rt::scoped(GCTracer_Scope::new(
                    Heap::tracer((*this).heap_),
                    GCTracer_Scope::MINOR_MS_BACKGROUND_MARKING_CLOSURE,
                    thread_kind::kBackground,
                ));
                while MarkingWorklists_Local::Pop(marking_worklists_local, &raw mut heap_object) {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        if is_joining_thread {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMinorPerItemMainThread".as_ptr(),
                                __size_: 38,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"ConcurrentMarkerMinorPerItemBgThread".as_ptr(),
                                __size_: 36,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    YoungPendingAllocations::UpdateSnapshotIfOutdated(
                        young_pending_allocations,
                        &raw mut young_pending_snapshot,
                    );
                    if YoungPendingAllocations_Snapshot::Contains(
                        &raw const young_pending_snapshot,
                        HeapObject::address(heap_object.op_arrow()),
                    ) {
                        MarkingWorklists_Local::PushOnHold(
                            YoungGenerationMarkingVisitor::<0>::marking_worklists_local(visitor),
                            heap_object,
                        );
                    } else {
                        let map = HeapObject::map(heap_object.op_arrow());
                        let visited_size = HeapVisitor::<YoungGenerationMarkingVisitor<0>>::internal_Visit_Tagged_Map_Tagged_HeapObject_481ad(visitor as *mut HeapVisitor<YoungGenerationMarkingVisitor<0>>, map, heap_object);
                        if visited_size != 0 {
                            current_marked_bytes = current_marked_bytes.wrapping_add(visited_size);
                            YoungGenerationMarkingVisitor::<0>::IncrementLiveBytesCached::<
                                { YoungGenerationMarkingVisitor::<0>::internal_kEntriesMask_92283 },
                            >(
                                visitor, MutablePage::FromHeapObject(isolate, heap_object), visited_size as isize
                            );
                        }
                    }
                    if current_marked_bytes >= ConcurrentMarking_RunMinorImpl_kBytesUntilInterruptCheck || {
                        objects_processed = objects_processed.wrapping_add(1);
                        objects_processed
                    }
                        >= ConcurrentMarking_RunMinorImpl_kObjectsUntilInterruptCheck
                    {
                        marked_bytes = marked_bytes.wrapping_add(current_marked_bytes);
                        if ((**(delegate as *const *const JobDelegate_vtable)).ShouldYield)(delegate) {
                            ConcurrentMarking_MinorMarkingState::MarkerDone((*this).minor_marking_state_.op_arrow());
                            return marked_bytes;
                        }
                        objects_processed = 0;
                        current_marked_bytes = 0;
                    }
                }
            }
            if !YoungGenerationRememberedSetsMarkingWorklist_Local::ProcessNextItem_YoungGenerationMarkingVisitor_0(
                &raw mut remembered_sets,
                visitor,
            ) {
                break;
            }
        }
        if ConcurrentMarking_MinorMarkingState::MarkerDone((*this).minor_marking_state_.op_arrow()) {
            // This is the last active marker and it ran out of work. Request GC
            // finalization.
            MinorMarkSweepCollector::RequestGC(Heap::minor_mark_sweep_collector((*this).heap_));
        }
        marked_bytes.wrapping_add(current_marked_bytes)
    }
}

pub const ConcurrentMarking_RunMinorImpl_kBytesUntilInterruptCheck: usize = (64 * KB) as usize;

pub const ConcurrentMarking_RunMinorImpl_kObjectsUntilInterruptCheck: i32 = 1000;

impl ConcurrentMarking {
    pub unsafe fn RunMinor(this: *mut Self, delegate: *mut JobDelegate) {
        let task_id: u8 = ((**(delegate as *const *const JobDelegate_vtable)).GetTaskId)(delegate).wrapping_add(1);
        let mut time_ms = 0.0f64;
        let isolate = Heap::isolate((*this).heap_);
        if (*v8_flags.p()).trace_concurrent_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                isolate,
                c"Starting minor concurrent marking task %d\n".as_ptr(),
                rt::va!(task_id as i32),
            );
        }
        let marked_bytes: usize = {
            let _scope = rt::scoped(TimedScope::new(&raw mut time_ms));
            if MinorMarkSweepCollector::is_in_atomic_pause(Heap::minor_mark_sweep_collector((*this).heap_)) {
                // This gets a lower bound for estimated concurrency as we may have marked
                // most of the graph concurrently already and may not be using parallism
                // as much.
                __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                    &raw mut (*this).estimate_concurrency_.base,
                    1,
                    memory_order_relaxed,
                );
                Self::RunMinorImpl_0(this, delegate)
            } else {
                Self::RunMinorImpl_1(this, delegate)
            }
        };
        if (*v8_flags.p()).trace_concurrent_marking.to_bool() {
            Isolate::PrintWithTimestamp(
                Heap::isolate((*this).heap_),
                c"Minor task %d concurrently marked %dKB in %.2fms\n".as_ptr(),
                rt::va!(task_id as i32, (marked_bytes / KB as usize) as i32, time_ms),
            );
        }
    }

    pub unsafe fn GetMajorMaxConcurrency(this: *mut Self, worker_count: usize) -> usize {
        let mut marking_items =
            Worklist::<Tagged_HeapObject, 64>::Size(MarkingWorklists::default_worklist((*this).marking_worklists_));
        let range_1 = MarkingWorklists::context_worklists((*this).marking_worklists_);
        for worklist in rt::each(
            vector_ContextWorklistPair::begin_const(range_1).__i_,
            vector_ContextWorklistPair::end_const(range_1).__i_,
        ) {
            marking_items =
                marking_items.wrapping_add(Worklist::<Tagged_HeapObject, 64>::Size((*worklist).worklist.op_arrow()));
        }
        let work =
            marking_items.max(Worklist::<Ephemeron, 64>::Size(&raw const (*(*this).weak_objects_).current_ephemerons));
        let mut jobs = worker_count.wrapping_add(work);
        jobs = vector_unique_ptr_TaskState::size(&raw const (*this).task_state_).wrapping_sub(1).min(jobs);
        if Heap::ShouldOptimizeForBattery((*this).heap_) {
            return jobs.min(1);
        }
        jobs
    }

    pub unsafe fn GetMinorMaxConcurrency(this: *mut Self, worker_count: usize) -> usize {
        let marking_items =
            Worklist::<Tagged_HeapObject, 64>::Size(MarkingWorklists::default_worklist((*this).marking_worklists_))
                .wrapping_add(YoungGenerationRememberedSetsMarkingWorklist::RemainingRememberedSetsMarkingIteams(
                    MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector(
                        (*this).heap_,
                    )),
                ));
        let mut jobs = worker_count.wrapping_add(marking_items);
        jobs = vector_unique_ptr_TaskState::size(&raw const (*this).task_state_).wrapping_sub(1).min(jobs);
        if Heap::ShouldOptimizeForBattery((*this).heap_) {
            return jobs.min(1);
        }
        jobs
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority|.
    /// Objects in the heap should not be moved while these are active (can be
    /// stopped safely via Stop() or PauseScope).
    pub unsafe fn TryScheduleJob(this: *mut Self, garbage_collector: GarbageCollector, mut priority: TaskPriority) {
        if garbage_collector == garbage_collector::MARK_COMPACTOR
            && !MarkCompactCollector::UseBackgroundThreadsInCycle(Heap::mark_compact_collector((*this).heap_))
        {
            return;
        }
        if garbage_collector == garbage_collector::MINOR_MARK_SWEEPER
            && !MinorMarkSweepCollector::UseBackgroundThreadsInCycle(Heap::minor_mark_sweep_collector((*this).heap_))
        {
            return;
        }
        if (*v8_flags.p()).concurrent_marking_high_priority_threads.to_bool() {
            priority = task_priority::kUserBlocking;
        }
        (*this).garbage_collector_ = __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(garbage_collector);
        if garbage_collector == garbage_collector::MARK_COMPACTOR {
            MarkingWorklists_Local::Publish(MarkCompactCollector::local_marking_worklists(
                Heap::mark_compact_collector((*this).heap_),
            ));
            (*this).marking_worklists_ =
                MarkCompactCollector::marking_worklists(Heap::mark_compact_collector((*this).heap_));
            let mut job = make_unique_T_712::<ConcurrentMarking_JobTaskMajor>(ConcurrentMarking_JobTaskMajor::new(
                this,
                MarkCompactCollector::epoch(Heap::mark_compact_collector((*this).heap_)),
                MarkCompactCollector::code_flush_mode(Heap::mark_compact_collector((*this).heap_)),
                Heap::ShouldCurrentGCKeepAgesUnchanged((*this).heap_),
            ));
            let _job = rt::guard(&raw mut job);
            __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_7cb11(
                &raw mut (*this).current_job_trace_id_,
                &mut ConcurrentMarking_JobTaskMajor::trace_id(job.op_arrow()),
            );
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    priority,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ConcurrentMarking_JobTaskMajor>(&raw mut job),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f109.p() }),
                ))
                .0,
            );
        } else {
            unique_ptr_MinorMarkingState::__Cr_op_assign_T_93b4f(
                &raw mut (*this).minor_marking_state_,
                &mut rt::scoped(make_unique_T_712::<ConcurrentMarking_MinorMarkingState>(
                    ConcurrentMarking_MinorMarkingState::new(),
                ))
                .0,
            );
            MarkingWorklists_Local::Publish(MinorMarkSweepCollector::local_marking_worklists(
                Heap::minor_mark_sweep_collector((*this).heap_),
            ));
            (*this).marking_worklists_ =
                MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector((*this).heap_));
            let mut job =
                make_unique_T_712::<ConcurrentMarking_JobTaskMinor>(ConcurrentMarking_JobTaskMinor::new(this));
            let _job_2 = rt::guard(&raw mut job);
            __Cr_optional_15d95::<usize>::__Cr_emplace_T_467_7cb11(
                &raw mut (*this).current_job_trace_id_,
                &mut ConcurrentMarking_JobTaskMinor::trace_id(job.op_arrow()),
            );
            unique_ptr_JobHandle::op_assign_unique_ptr_JobHandle_ref(
                &raw mut (*this).job_handle_,
                &mut rt::scoped(Platform::PostJob(
                    V8::GetCurrentPlatform(),
                    priority,
                    __Cr_unique_ptr_JobTask_1a2db::__Cr_new_T_192_5224d::<ConcurrentMarking_JobTaskMinor>(&raw mut job),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f3392.p() }),
                ))
                .0,
            );
        }
    }

    pub unsafe fn IsWorkLeft(this: *const Self) -> bool {
        if __Cr_op_eq_T_T_206_3472d(&raw const (*this).garbage_collector_, &garbage_collector::MARK_COMPACTOR) {
            return !MarkingWorklists::IsEmpty((*this).marking_worklists_)
                || !Worklist::<Ephemeron, 64>::IsEmpty(&raw const (*(*this).weak_objects_).current_ephemerons);
        }
        !Worklist::<Tagged_HeapObject, 64>::IsEmpty(MarkingWorklists::default_worklist((*this).marking_worklists_))
            || YoungGenerationRememberedSetsMarkingWorklist::RemainingRememberedSetsMarkingIteams(
                MinorMarkSweepCollector::remembered_sets_marking_handler(Heap::minor_mark_sweep_collector(
                    (*this).heap_,
                )),
            ) > 0
    }

    /// Schedules asynchronous job to perform concurrent marking at |priority| if
    /// not already running, otherwise adjusts the number of workers running job
    /// and the priority if different from the default kUserVisible.
    pub unsafe fn RescheduleJobIfNeeded(this: *mut Self, garbage_collector: GarbageCollector, priority: TaskPriority) {
        if garbage_collector == garbage_collector::MARK_COMPACTOR
            && !MarkCompactCollector::UseBackgroundThreadsInCycle(Heap::mark_compact_collector((*this).heap_))
        {
            return;
        }
        if garbage_collector == garbage_collector::MINOR_MARK_SWEEPER
            && !MinorMarkSweepCollector::UseBackgroundThreadsInCycle(Heap::minor_mark_sweep_collector((*this).heap_))
        {
            return;
        }
        if Heap::IsTearingDown((*this).heap_) {
            return;
        }
        if Self::IsStopped(this) {
            // This DCHECK is for the case that concurrent marking was paused.
            Self::TryScheduleJob(this, garbage_collector, priority);
        } else {
            if garbage_collector == garbage_collector::MARK_COMPACTOR {
                MarkingWorklists_Local::Publish(MarkCompactCollector::local_marking_worklists(
                    Heap::mark_compact_collector((*this).heap_),
                ));
            } else {
                MarkingWorklists_Local::Publish(MinorMarkSweepCollector::local_marking_worklists(
                    Heap::minor_mark_sweep_collector((*this).heap_),
                ));
            }
            if !Self::IsWorkLeft(this) {
                return;
            }
            if priority != task_priority::kUserVisible {
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).UpdatePriority)(this_1, priority);
            }
            let this_2 = (*this).job_handle_.op_arrow();
            ((**(this_2 as *const *const JobHandle_vtable)).NotifyConcurrencyIncrease)(this_2);
        }
    }

    /// Waits for scheduled job to complete.
    pub unsafe fn Join(this: *mut Self) {
        if !(*this).job_handle_.to_bool()
            || !{
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return;
        }
        let this_2 = (*this).job_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
        __Cr___optional_destruct_base_48189::<usize>::reset(
            &raw mut (*this).current_job_trace_id_.base.base.base.base.base.base,
        );
        __Cr___optional_destruct_base_48189::<i32>::reset(
            &raw mut (*this).garbage_collector_.base.base.base.base.base.base,
        );
        unique_ptr_MinorMarkingState::__Cr_reset_T_3fbf5(
            &raw mut (*this).minor_marking_state_,
            std::ptr::null_mut::<ConcurrentMarking_MinorMarkingState>(),
        );
    }

    /// Joins scheduled job for testing.
    pub unsafe fn JoinJobForTesting(this: *mut Self) {
        if !(*this).job_handle_.to_bool()
            || !{
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return;
        }
        let this_2 = (*this).job_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Join)(this_2);
    }

    /// Preempts ongoing job ASAP. Returns true if concurrent marking was in
    /// progress, false otherwise.
    pub unsafe fn Pause(this: *mut Self) -> bool {
        if !(*this).job_handle_.to_bool()
            || !{
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
        {
            return false;
        }
        let this_2 = (*this).job_handle_.op_arrow();
        ((**(this_2 as *const *const JobHandle_vtable)).Cancel)(this_2);
        true
    }

    /// Checks if all threads are stopped.
    pub unsafe fn IsStopped(this: *mut Self) -> bool {
        if !(*v8_flags.p()).concurrent_marking.to_bool() && !(*v8_flags.p()).parallel_marking.to_bool() {
            return true;
        }
        !(*this).job_handle_.to_bool()
            || !{
                let this_1 = (*this).job_handle_.op_arrow();
                ((**(this_1 as *const *const JobHandle_vtable)).IsValid)(this_1)
            }
    }

    pub unsafe fn Resume(this: *mut Self) {
        Self::RescheduleJobIfNeeded(
            this,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut (*this).garbage_collector_),
            task_priority::kUserVisible,
        );
    }

    /// Flushes native context sizes to the given table of the main thread.
    pub unsafe fn FlushNativeContexts(this: *mut Self, main_stats: *mut NativeContextStats) {
        let mut i: usize = 1;
        while i < vector_unique_ptr_TaskState::size(&raw const (*this).task_state_) {
            NativeContextStats::Merge(
                main_stats,
                &raw const (*(*vector_unique_ptr_TaskState::op_index(&raw mut (*this).task_state_, i)).op_arrow())
                    .native_context_stats,
            );
            NativeContextStats::Clear(
                &raw mut (*(*vector_unique_ptr_TaskState::op_index(&raw mut (*this).task_state_, i)).op_arrow())
                    .native_context_stats,
            );
            i = i.wrapping_add(1);
        }
    }

    /// Flushes memory chunk data.
    pub unsafe fn FlushMemoryChunkData(this: *mut Self) {
        for task_state in rt::each(
            vector_unique_ptr_TaskState::begin(&raw mut (*this).task_state_).__i_,
            vector_unique_ptr_TaskState::end(&raw mut (*this).task_state_).__i_,
        ) {
            MemoryChunkLiveBytesMap::FlushAndClear(&raw mut (*(*task_state).op_arrow()).memory_chunk_live_bytes_map);
            let range_2 = &raw mut (*(*task_state).op_arrow()).memory_chunk_typed_slots_map;
            let mut begin_2 = CachedUnorderedMap_MutablePage_ptr_1ffc::begin(range_2);
            let end_2 = CachedUnorderedMap_MutablePage_ptr_1ffc::end(range_2);
            while container_internal_op_ne_iterator_ref_iterator_ref_79a49::<
                FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
                hash_MutablePage_ptr,
                map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
            >(&raw const begin_2, &raw const end_2)
            {
                let parts = raw_hash_set_2e8c_iterator::container_internal_op_deref_const_9abcb(&raw const begin_2);
                let page = __Cr_get_T_598_adfe9::<*mut MutablePage, unique_ptr_TypedSlots>(parts);
                let typed_slots = __Cr_get_T_598_ee0ff::<*mut MutablePage, unique_ptr_TypedSlots>(parts);
                RememberedSet::<2>::MergeTyped(*page, unique_ptr_TypedSlots::new(typed_slots));
                raw_hash_set_2e8c_iterator::op_inc(&raw mut begin_2);
            }
            CachedUnorderedMap_MutablePage_ptr_1ffc::clear(
                &raw mut (*(*task_state).op_arrow()).memory_chunk_typed_slots_map,
            );
            (*(*task_state).op_arrow()).marked_bytes = 0;
        }
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).total_marked_bytes_, 0);
    }

    pub unsafe fn TotalMarkedBytes(this: *mut Self) -> usize {
        let mut result: usize = 0;
        let mut i: usize = 1;
        while i < vector_unique_ptr_TaskState::size(&raw const (*this).task_state_) {
            result = result.wrapping_add(AsAtomicImpl::<isize>::Relaxed_Load_usize(
                &raw mut (*(*vector_unique_ptr_TaskState::op_index(&raw mut (*this).task_state_, i)).op_arrow())
                    .marked_bytes,
            ));
            i = i.wrapping_add(1);
        }
        result = result.wrapping_add(__atomic_base_usize_0::to_usize(&raw const (*this).total_marked_bytes_.base.base));
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarking {
    pub job_handle_: unique_ptr_JobHandle,
    pub heap_: *mut Heap,
    pub garbage_collector_: __Cr_optional_15d95<i32>,
    pub marking_worklists_: *mut MarkingWorklists,
    pub weak_objects_: *mut WeakObjects,
    pub task_state_: vector_unique_ptr_TaskState,
    pub total_marked_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub another_ephemeron_iteration_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
    pub current_job_trace_id_: __Cr_optional_15d95<usize>,
    pub minor_marking_state_: unique_ptr_MinorMarkingState,
    pub estimate_concurrency_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl ConcurrentMarking {
    #[inline]
    pub unsafe fn set_another_ephemeron_iteration(this: *mut Self, another_ephemeron_iteration: bool) {
        __atomic_base_bool_0::store(
            &raw mut (*this).another_ephemeron_iteration_.base,
            another_ephemeron_iteration,
            memory_order_seq_cst,
        );
    }

    #[inline]
    pub unsafe fn another_ephemeron_iteration(this: *mut Self) -> bool {
        __atomic_base_bool_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).another_ephemeron_iteration_.base,
            memory_order_seq_cst,
        )
    }

    #[inline]
    pub unsafe fn FetchAndResetConcurrencyEstimate(this: *mut Self) -> usize {
        let estimate =
            __atomic_base_usize_0::exchange(&raw mut (*this).estimate_concurrency_.base.base, 0, memory_order_relaxed);
        if estimate != 0 { estimate } else { 1 }
    }
}
