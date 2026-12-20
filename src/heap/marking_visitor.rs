// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-visitor-inl.h, src/heap/marking-visitor.h

use crate::include::v8_internal::{IsSharedExternalPointerType, kArrayBufferExtensionTag, kNullExternalPointerHandle};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::enum_set::EnumSet_CodeFlushMode;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Tagged_HeapObject_1;
use crate::src::base::strong_alias::{JSDispatchHandle, SafeHeapObjectSize, op_eq_JSDispatchHandle_ref};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    IsBaselineCodeFlushingEnabled, IsByteCodeFlushingEnabled, IsFlushingDisabled, IsForceFlushingEnabled,
    TrustedPointerMode, kAcquireLoad, kNullJSDispatchHandle, kRelaxedLoad, trusted_pointer_mode,
};
use crate::src::copies::base::logging::CmpEQImpl_Age_Age;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_Tagged_Object, optional_WorklistTarget,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_d8b2;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_3740_iterator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base::worklist::{
    Worklist_DispatchHandleAndCode_64_Local, Worklist_Ephemeron_64_Local, Worklist_HeapObjectAndCode_64_Local,
    Worklist_HeapObjectAndSlot_64_Local, Worklist_Tagged_EphemeronHashTable_64_Local,
    Worklist_Tagged_JSFunction_64_Local, Worklist_Tagged_JSWeakRef_64_Local,
    Worklist_Tagged_SharedFunctionInfo_64_Local, Worklist_Tagged_TransitionArray_64_Local,
    Worklist_Tagged_WeakCell_64_Local, Worklist_TrustedObjectAndSlot_64_Local,
};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::cppgc_js::cpp_marking_state::CppMarkingState;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    ConcurrentHeapVisitor_ConcurrentMarkingVisitor, ConcurrentHeapVisitor_MainMarkingVisitor,
    HeapVisitor_ConcurrentMarkingVisitor, HeapVisitor_MainMarkingVisitor, MaybeObjectSize,
};
use crate::src::heap::mark_compact::MainMarkingVisitor;
use crate::src::heap::marking::{MarkingHelper, MarkingHelper_WorklistTarget};
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlot, TrustedObjectAndSlot, WeakObjects_Local,
};
use crate::src::objects::casting::{
    Cast_HeapObject_218a, Cast_HeapObject_FixedArray_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_SharedFunctionInfo_Object_Tagged, Is_Code_01f5, TrustedCast_Code_Object_Tagged, TrustedCast_Code_b054,
    TryCast_Code_Union_Smi_Code_Tagged, TryCast_SharedFunctionInfo_Object_Tagged, UncheckedCast_Code_Union_Smi_Code,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::function_kind::IsResumableFunction;
use crate::src::objects::hash_table::{HashTableBase, HashTable_0777, ObjectHashTableBase_9f5f};
use crate::src::objects::heap_object::{
    HeapObject, IsBytecodeArray_Tagged_HeapObject, IsCode, IsDescriptorArray_Tagged_HeapObject, IsFreeSpaceOrFiller,
    IsMap_Tagged_HeapObject, IsSharedFunctionInfo, IsTransitionArray,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, array_buffer_extension_age};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::object_predicates::{IsHeapObject, IsHeapObject_Tagged_HeapObject};
use crate::src::objects::objects_body_descriptors::{
    DescriptorArray_BodyDescriptor, FixedArray_BodyDescriptor, SuffixRangeBodyDescriptor_8,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, SlotBase_ProtectedMaybeObjectSlot_u32_4, TrustedPointerSlot,
};
use crate::src::objects::tagged::{
    Tagged_Code, Tagged_DescriptorArray, Tagged_EphemeronHashTable, Tagged_FixedArray, Tagged_HeapObject,
    Tagged_InstructionStream, Tagged_JSFunction, Tagged_JSGlobalProxy, Tagged_JSWeakRef, Tagged_Map,
    Tagged_MaybeObject, Tagged_Object, Tagged_SharedFunctionInfo, Tagged_TransitionArray, Tagged_TrustedObject,
    Tagged_WeakCell, Tagged_a326,
};
use crate::src::objects::tagged_field::{TaggedField_Object, TaggedMember_SharedFunctionInfo};
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTable_cae5_Space;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_Space};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::IsSharedTrustedPointerType;
use crate::src::utils::utils::SaturateAdd_u16;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_3705;
use std::mem::offset_of;

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn MarkObject(
        this: *mut Self,
        retainer: Tagged_HeapObject,
        object: Tagged_HeapObject,
        target_worklist: MarkingHelper_WorklistTarget,
    ) -> bool {
        MarkingHelper::TryMarkAndPush_MarkingState(
            (*this).heap_,
            (*this).local_marking_worklists_,
            FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
            ),
            target_worklist,
            object,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn MarkObject(
        this: *mut Self,
        retainer: Tagged_HeapObject,
        object: Tagged_HeapObject,
        target_worklist: MarkingHelper_WorklistTarget,
    ) -> bool {
        MarkingHelper::TryMarkAndPush_MarkingState(
            (*this).heap_,
            (*this).local_marking_worklists_,
            FullMarkingVisitorBase_MainMarkingVisitor::marking_state(HeapVisitor_MainMarkingVisitor::concrete_visitor(
                this as *mut HeapVisitor_MainMarkingVisitor,
            )
                as *const FullMarkingVisitorBase_MainMarkingVisitor),
            target_worklist,
            object,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn ProcessStrongHeapObject_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_InstructionStreamSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: InstructionStreamSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordSlot_InstructionStreamSlot_0(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_ProtectedPointerSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordSlot_ProtectedPointerSlot_0(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn ProcessStrongHeapObject_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_InstructionStreamSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: InstructionStreamSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordSlot_InstructionStreamSlot_0(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn ProcessStrongHeapObject_ProtectedPointerSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
        heap_object: Tagged_HeapObject,
    ) {
        // The general sequence for making sure that only published objects are
        // accessed for marking is as follows:
        // 0. Smi check and HeapObject cast (done by the caller of this method)
        // 1. Synchronizing page access for TSAN builds. Regular builds use a full
        //    fence which is unknown to TSAN though. See
        //    `MemoryChunk::InitializationMemoryFence()`.
        // 2. At this point page flags are consistent and can be checked.
        //    `MarkingHelper::ShouldMarkObject()` bails out for objects in RO space or
        //    on black-allocated pages. This is important as objects on
        //    black-allocated pages may show up in the marker without being properly
        //    published by just using non-publishing setters and write barriers.
        // 3. At this point the object may be looked at for processing or e.g. casts
        //    that actually check instance types.
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        // TODO(chromium:1495151): Remove after diagnosing.
        if !MemoryChunk::IsMarking(MemoryChunk::FromHeapObject_HeapObject(heap_object))
            && IsFreeSpaceOrFiller(heap_object)
        {
            Isolate::PushParamsAndDie(
                Heap::isolate((*this).heap_),
                c"marking non-marking free space or filler".as_ptr(),
                HeapObject::map(host.op_arrow()).base.base.ptr() as *mut rt::c_void,
                HeapObject::address(host.op_arrow()) as *mut rt::c_void,
                slot.base.base.address() as *mut rt::c_void,
                BaseSpace::identity(BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
                    Heap::isolate((*this).heap_),
                    heap_object,
                ))) as usize as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        Self::MarkObject(this, host, heap_object, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordSlot_ProtectedPointerSlot_0(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            slot,
            heap_object,
        );
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    // static
    #[inline(always)]
    pub unsafe fn IsTrivialWeakReferenceValue(host: Tagged_HeapObject, heap_object: Tagged_HeapObject) -> bool {
        !IsMap_Tagged_HeapObject(heap_object)
            || !(IsMap_Tagged_HeapObject(host) || IsTransitionArray(host) || IsDescriptorArray_Tagged_HeapObject(host))
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn IsTrivialWeakReferenceValue(host: Tagged_HeapObject, heap_object: Tagged_HeapObject) -> bool {
        !IsMap_Tagged_HeapObject(heap_object)
            || !(IsMap_Tagged_HeapObject(host) || IsTransitionArray(host) || IsDescriptorArray_Tagged_HeapObject(host))
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    // method template arguments
    pub unsafe fn ProcessWeakHeapObject_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor)
                as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
        ))
        .base
        .IsMarked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            ConcurrentMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ),
                host,
                slot,
                heap_object,
            );
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            if Self::IsTrivialWeakReferenceValue(host, heap_object) {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            } else {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_non_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            }
        }
    }

    pub unsafe fn ProcessWeakHeapObject_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor)
                as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
        ))
        .base
        .IsMarked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            ConcurrentMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ),
                host,
                slot,
                heap_object,
            );
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            Worklist_TrustedObjectAndSlot_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_references_trusted_local,
                TrustedObjectAndSlot { heap_object: host, slot },
            );
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn ProcessWeakHeapObject_CompressedHeapObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                as *const FullMarkingVisitorBase_MainMarkingVisitor,
        ))
        .base
        .IsMarked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            MainMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
                HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                host,
                slot,
                heap_object,
            );
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            if Self::IsTrivialWeakReferenceValue(host, heap_object) {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            } else {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_non_trivial_local,
                    HeapObjectAndSlot { heap_object: host, slot },
                );
            }
        }
    }

    pub unsafe fn ProcessWeakHeapObject_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.to_bool() {
            return;
        }
        if (*FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                as *const FullMarkingVisitorBase_MainMarkingVisitor,
        ))
        .base
        .IsMarked(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            MainMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
                HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                host,
                slot,
                heap_object,
            );
        } else {
            // If we do not know about liveness of the value, we have to process
            // the reference when we know the liveness of the whole transitive
            // closure.
            // Distinguish trivial cases (non involving custom weakness) from
            // non-trivial ones. The latter are maps in host objects of type Map,
            // TransitionArray and DescriptorArray.
            Worklist_TrustedObjectAndSlot_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_references_trusted_local,
                TrustedObjectAndSlot { heap_object: host, slot },
            );
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    // method template arguments
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_MaybeObject::new();
                let optional_object =
                    HeapVisitor_ConcurrentMarkingVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                        this as *const HeapVisitor_ConcurrentMarkingVisitor,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                Tagged_MaybeObject::op_assign_Object(
                    &raw mut object,
                    *optional_Tagged_Object::op_deref_const(&raw const optional_object),
                );
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::ProcessStrongHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                } else if CompressedMaybeObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object)
                {
                    Self::ProcessWeakHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_Object::new();
                let optional_object =
                    HeapVisitor_ConcurrentMarkingVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        this as *const HeapVisitor_ConcurrentMarkingVisitor,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                object = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::ProcessStrongHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                } else if CompressedObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                    Self::ProcessWeakHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            let mut object = Tagged_MaybeObject::new();
            // The fast check doesn't support the trusted cage, so skip it.
            object = slot.base.Relaxed_Load();
            let mut heap_object = Tagged_HeapObject::new();
            if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                Self::ProcessStrongHeapObject_ProtectedMaybeObjectSlot(this, host, slot, heap_object);
            } else if ProtectedMaybeObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                Self::ProcessWeakHeapObject_ProtectedMaybeObjectSlot(this, host, slot, heap_object);
            }
            SlotBase_ProtectedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base.base);
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_MaybeObject::new();
                let optional_object =
                    HeapVisitor_MainMarkingVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                        this as *const HeapVisitor_MainMarkingVisitor,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                Tagged_MaybeObject::op_assign_Object(
                    &raw mut object,
                    *optional_Tagged_Object::op_deref_const(&raw const optional_object),
                );
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::ProcessStrongHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                } else if CompressedMaybeObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object)
                {
                    Self::ProcessWeakHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_CompressedObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_Object::new();
                let optional_object =
                    HeapVisitor_MainMarkingVisitor::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        this as *const HeapVisitor_MainMarkingVisitor,
                        slot,
                    );
                if !optional_object.to_bool() {
                    break 'next;
                }
                object = *optional_Tagged_Object::op_deref_const(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::ProcessStrongHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                } else if CompressedObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                    Self::ProcessWeakHeapObject_CompressedHeapObjectSlot(
                        this,
                        host,
                        CompressedHeapObjectSlot::new_CompressedObjectSlot(slot.base),
                        heap_object,
                    );
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc(&raw mut slot.base);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitPointersImpl_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            let mut object = Tagged_MaybeObject::new();
            // The fast check doesn't support the trusted cage, so skip it.
            object = slot.base.Relaxed_Load();
            let mut heap_object = Tagged_HeapObject::new();
            if object.base.GetHeapObjectIfStrong(&raw mut heap_object) {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                Self::ProcessStrongHeapObject_ProtectedMaybeObjectSlot(this, host, slot, heap_object);
            } else if ProtectedMaybeObjectSlot::kCanBeWeak && object.base.GetHeapObjectIfWeak(&raw mut heap_object) {
                Self::ProcessWeakHeapObject_ProtectedMaybeObjectSlot(this, host, slot, heap_object);
            }
            SlotBase_ProtectedMaybeObjectSlot_u32_4::op_inc(&raw mut slot.base.base);
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    // method template arguments
    #[inline(always)]
    pub unsafe fn VisitStrongPointerImpl_InstructionStreamSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: InstructionStreamSlot,
    ) {
        let object: Tagged_Object = slot.base.Relaxed_Load();
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
            Self::ProcessStrongHeapObject_InstructionStreamSlot(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitStrongPointerImpl_ProtectedPointerSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
    ) {
        let object: Tagged_Object = slot.base.Relaxed_Load();
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
            Self::ProcessStrongHeapObject_ProtectedPointerSlot(this, host, slot, heap_object);
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitStrongPointerImpl_InstructionStreamSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: InstructionStreamSlot,
    ) {
        let object: Tagged_Object = slot.base.Relaxed_Load();
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
            Self::ProcessStrongHeapObject_InstructionStreamSlot(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn VisitStrongPointerImpl_ProtectedPointerSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedPointerSlot,
    ) {
        let object: Tagged_Object = slot.base.Relaxed_Load();
        let mut heap_object = Tagged_HeapObject::new();
        if object.base.GetHeapObject_Tagged_HeapObject_ptr(&raw mut heap_object) {
            Self::ProcessStrongHeapObject_ProtectedPointerSlot(this, host, slot, heap_object);
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let object = RelocInfo::target_object(rinfo);
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object);
        if !target_worklist.to_bool() {
            return;
        }
        if !(*FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor)
                as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
        ))
        .base
        .IsMarked(object)
        {
            let code = UncheckedCast_Code_Union_Smi_Code(InstructionStream::raw_code(host.op_arrow(), kAcquireLoad));
            if Code::IsWeakObject(code.op_arrow(), object) {
                Worklist_HeapObjectAndCode_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_objects_in_code_local,
                    HeapObjectAndCode { heap_object: object, code },
                );
            } else {
                Self::MarkObject(this, host.base, object, *optional_WorklistTarget::value(&raw const target_worklist));
            }
        }
        ConcurrentMarkingVisitor::RecordRelocSlot(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            rinfo,
            object,
        );
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitEmbeddedPointer(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let object = RelocInfo::target_object(rinfo);
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object);
        if !target_worklist.to_bool() {
            return;
        }
        if !(*FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                as *const FullMarkingVisitorBase_MainMarkingVisitor,
        ))
        .base
        .IsMarked(object)
        {
            let code = UncheckedCast_Code_Union_Smi_Code(InstructionStream::raw_code(host.op_arrow(), kAcquireLoad));
            if Code::IsWeakObject(code.op_arrow(), object) {
                Worklist_HeapObjectAndCode_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_objects_in_code_local,
                    HeapObjectAndCode { heap_object: object, code },
                );
            } else {
                Self::MarkObject(this, host.base, object, *optional_WorklistTarget::value(&raw const target_worklist));
            }
        }
        MainMarkingVisitor::RecordRelocSlot(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            rinfo,
            object,
        );
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, target.base);
        if !target_worklist.to_bool() {
            return;
        }
        Self::MarkObject(this, host.base, target.base, *optional_WorklistTarget::value(&raw const target_worklist));
        ConcurrentMarkingVisitor::RecordRelocSlot(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor),
            host,
            rinfo,
            target.base,
        );
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitCodeTarget(this: *mut Self, host: Tagged_InstructionStream, rinfo: *mut RelocInfo) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, target.base);
        if !target_worklist.to_bool() {
            return;
        }
        Self::MarkObject(this, host.base, target.base, *optional_WorklistTarget::value(&raw const target_worklist));
        MainMarkingVisitor::RecordRelocSlot(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
            host,
            rinfo,
            target.base,
        );
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let handle: u32 = slot.Relaxed_LoadHandle();
        let mut table = std::ptr::null_mut::<ExternalPointerTable>();
        let mut space = std::ptr::null_mut::<ExternalPointerTable_Space>();
        if IsSharedExternalPointerType(slot.tag_range()) {
            table = (*this).shared_external_pointer_table_;
            space = (*this).shared_external_pointer_space_;
        } else {
            table = (*this).external_pointer_table_;
            space = if HeapLayout::InYoungGeneration_Tagged_HeapObject(host) {
                Heap::young_external_pointer_space((*this).heap_)
            } else {
                Heap::old_external_pointer_space((*this).heap_)
            };
        }
        ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
        if !slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
            return;
        }
        let maybe_extension = ExternalPointerTable::Get(table, handle, slot.tag_range());
        if maybe_extension != 0 {
            let extension = maybe_extension as *mut ArrayBufferExtension;
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_Age_Age(
                if space == Heap::young_external_pointer_space((*this).heap_) {
                    array_buffer_extension_age::kYoung
                } else {
                    array_buffer_extension_age::kOld
                },
                ArrayBufferExtension::age(extension),
            );
            rt::check!(_cmp, V8_Fatal, c"space == heap_->young_external_pointer_space() ? ArrayBufferExtension::Age::kYoung : ArrayBufferExtension::Age::kOld == extension->age()");
            ArrayBufferExtension::Mark(extension);
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let handle: u32 = slot.Relaxed_LoadHandle();
        let mut table = std::ptr::null_mut::<ExternalPointerTable>();
        let mut space = std::ptr::null_mut::<ExternalPointerTable_Space>();
        if IsSharedExternalPointerType(slot.tag_range()) {
            table = (*this).shared_external_pointer_table_;
            space = (*this).shared_external_pointer_space_;
        } else {
            table = (*this).external_pointer_table_;
            space = if HeapLayout::InYoungGeneration_Tagged_HeapObject(host) {
                Heap::young_external_pointer_space((*this).heap_)
            } else {
                Heap::old_external_pointer_space((*this).heap_)
            };
        }
        ExternalPointerTable::Mark(table, space, handle, slot.base.address(), slot.tag_range());
        if !slot.tag_range().op_eq(ExternalPointerTagRange::new(kArrayBufferExtensionTag)) {
            return;
        }
        let maybe_extension = ExternalPointerTable::Get(table, handle, slot.tag_range());
        if maybe_extension != 0 {
            let extension = maybe_extension as *mut ArrayBufferExtension;
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_Age_Age(
                if space == Heap::young_external_pointer_space((*this).heap_) {
                    array_buffer_extension_age::kYoung
                } else {
                    array_buffer_extension_age::kOld
                },
                ArrayBufferExtension::age(extension),
            );
            rt::check!(_cmp, V8_Fatal, c"space == heap_->young_external_pointer_space() ? ArrayBufferExtension::Age::kYoung : ArrayBufferExtension::Age::kOld == extension->age()");
            ArrayBufferExtension::Mark(extension);
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        // It's crucial to only load the handle here once and avoid a double-fetch to
        // make sure that a handle (slot) has its corresponding object marked as well.
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle == kNullExternalPointerHandle {
            return;
        }
        let table = (*this).cpp_heap_pointer_table_;
        let space = Heap::cpp_heap_pointer_space((*this).heap_);
        CppHeapPointerTable::Mark(table, space, handle, slot.base.address());
        let cpp_heap_pointer = CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer);
        if cpp_heap_pointer != 0 {
            CppMarkingState::MarkAndPush(
                MarkingWorklists_Local::cpp_marking_state((*this).local_marking_worklists_),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        // It's crucial to only load the handle here once and avoid a double-fetch to
        // make sure that a handle (slot) has its corresponding object marked as well.
        let handle: u32 = slot.Relaxed_LoadHandle();
        if handle == kNullExternalPointerHandle {
            return;
        }
        let table = (*this).cpp_heap_pointer_table_;
        let space = Heap::cpp_heap_pointer_space((*this).heap_);
        CppHeapPointerTable::Mark(table, space, handle, slot.base.address());
        let cpp_heap_pointer = CppHeapPointerTable::Get(table, handle, kAnyCppHeapPointer);
        if cpp_heap_pointer != 0 {
            CppMarkingState::MarkAndPush(
                MarkingWorklists_Local::cpp_marking_state((*this).local_marking_worklists_),
                cpp_heap_pointer as *mut rt::c_void,
            );
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if mode == trusted_pointer_mode::kStrong {
            // Load the referenced object (if the slot is initialized) and mark it as
            // alive if necessary. Indirect pointers never have to be added to a
            // remembered set because the referenced object will update the pointer
            // table entry when it is relocated.
            // The marker might visit objects whose trusted pointers to each other
            // are not yet or no longer accessible, so we must handle those here.
            let value = TrustedPointerSlot::Relaxed_Load_AllowUnpublished(
                &raw const slot,
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            );
            if IsHeapObject(value) {
                let obj = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
                let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, obj);
                if !target_worklist.to_bool() {
                    return;
                }
                Self::MarkObject(this, host, obj, *optional_WorklistTarget::value(&raw const target_worklist));
            }
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if mode == trusted_pointer_mode::kStrong {
            // Load the referenced object (if the slot is initialized) and mark it as
            // alive if necessary. Indirect pointers never have to be added to a
            // remembered set because the referenced object will update the pointer
            // table entry when it is relocated.
            // The marker might visit objects whose trusted pointers to each other
            // are not yet or no longer accessible, so we must handle those here.
            let value = TrustedPointerSlot::Relaxed_Load_AllowUnpublished(
                &raw const slot,
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            );
            if IsHeapObject(value) {
                let obj = Cast_HeapObject_Object_Tagged(value, SourceLocation::CurrentIfDebug());
                let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, obj);
                if !target_worklist.to_bool() {
                    return;
                }
                Self::MarkObject(this, host, obj, *optional_WorklistTarget::value(&raw const target_worklist));
            }
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        FullMarkingVisitorBase_ConcurrentMarkingVisitor::MarkPointerTableEntry(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor)
                as *mut FullMarkingVisitorBase_ConcurrentMarkingVisitor,
            host,
            slot,
        );
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        FullMarkingVisitorBase_MainMarkingVisitor::MarkPointerTableEntry(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                as *mut FullMarkingVisitorBase_MainMarkingVisitor,
            host,
            slot,
        );
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn VisitJSDispatchTableEntry(this: *mut Self, host: Tagged_HeapObject, handle: JSDispatchHandle) {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn VisitJSDispatchTableEntry(this: *mut Self, host: Tagged_HeapObject, handle: JSDispatchHandle) {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn VisitJSDispatchTableEntry_Tagged_InstructionStream(
        this: *mut Self,
        host: Tagged_InstructionStream,
        handle: JSDispatchHandle,
    ) {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        let code = UncheckedCast_Code_Union_Smi_Code(InstructionStream::raw_code(host.op_arrow(), kAcquireLoad));
        if Code::IsWeakObjectInOptimizedCode(code.op_arrow(), handle) {
            Worklist_DispatchHandleAndCode_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_dispatch_handles_in_code_local,
                DispatchHandleAndCode { dispatch_handle: handle, code },
            );
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn VisitJSDispatchTableEntry_Tagged_InstructionStream(
        this: *mut Self,
        host: Tagged_InstructionStream,
        handle: JSDispatchHandle,
    ) {
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        let code = UncheckedCast_Code_Union_Smi_Code(InstructionStream::raw_code(host.op_arrow(), kAcquireLoad));
        if Code::IsWeakObjectInOptimizedCode(code.op_arrow(), handle) {
            Worklist_DispatchHandleAndCode_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_dispatch_handles_in_code_local,
                DispatchHandleAndCode { dispatch_handle: handle, code },
            );
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSFunction(
        this: *mut Self,
        map: Tagged_Map,
        js_function: Tagged_JSFunction,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if Self::ShouldFlushBaselineCode(this, js_function) {
            return HeapVisitor_ConcurrentMarkingVisitor::VisitJSFunction(
                this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                map,
                js_function,
                maybe_object_size,
            );
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = JSFunction::dispatch_handle(js_function.op_arrow());
        if !op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            // See `ProcessStrongHeapObject()` for synchronization details.
            let mut code = JSDispatchTable::GetCode(Isolate::js_dispatch_table(Heap::isolate((*this).heap_)), handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, code.base);
            if target_worklist.to_bool() {
                Self::MarkObject(
                    this,
                    js_function.base,
                    code.base,
                    *optional_WorklistTarget::value(&raw const target_worklist),
                );
            }
        }
        // TODO(mythria): Consider updating the check for ShouldFlushBaselineCode to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(
                TaggedMember_SharedFunctionInfo::Acquire_Load(
                    &raw const (*js_function.op_arrow()).shared_function_info_,
                )
                .base
                .base,
            );
            let mut sfi = Tagged_SharedFunctionInfo::new();
            if !TryCast_SharedFunctionInfo_Object_Tagged(maybe_sfi, &raw mut sfi) {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code = JSFunction::raw_code_AcquireLoadTag(
                js_function.op_arrow(),
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
                kAcquireLoad,
            );
            let mut code = Tagged_Code::new();
            if !TryCast_Code_Union_Smi_Code_Tagged(maybe_code, &raw mut code) {}
            if !sfi.base.is_null()
                && !code.base.is_null()
                && JSFunction::NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(
                    js_function.op_arrow(),
                    Heap::isolate((*this).heap_),
                    sfi,
                    code,
                )
            {
                Worklist_Tagged_JSFunction_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).flushed_js_functions_local,
                    js_function,
                );
            }
        }
        HeapVisitor_ConcurrentMarkingVisitor::VisitJSFunction(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            js_function,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSFunction(
        this: *mut Self,
        map: Tagged_Map,
        js_function: Tagged_JSFunction,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if Self::ShouldFlushBaselineCode(this, js_function) {
            return HeapVisitor_MainMarkingVisitor::VisitJSFunction(
                this as *mut HeapVisitor_MainMarkingVisitor,
                map,
                js_function,
                maybe_object_size,
            );
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = JSFunction::dispatch_handle(js_function.op_arrow());
        if !op_eq_JSDispatchHandle_ref(handle, kNullJSDispatchHandle) {
            // See `ProcessStrongHeapObject()` for synchronization details.
            let mut code = JSDispatchTable::GetCode(Isolate::js_dispatch_table(Heap::isolate((*this).heap_)), handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, code.base);
            if target_worklist.to_bool() {
                Self::MarkObject(
                    this,
                    js_function.base,
                    code.base,
                    *optional_WorklistTarget::value(&raw const target_worklist),
                );
            }
        }
        // TODO(mythria): Consider updating the check for ShouldFlushBaselineCode to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(
                TaggedMember_SharedFunctionInfo::Acquire_Load(
                    &raw const (*js_function.op_arrow()).shared_function_info_,
                )
                .base
                .base,
            );
            let mut sfi = Tagged_SharedFunctionInfo::new();
            if !TryCast_SharedFunctionInfo_Object_Tagged(maybe_sfi, &raw mut sfi) {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code = JSFunction::raw_code_AcquireLoadTag(
                js_function.op_arrow(),
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
                kAcquireLoad,
            );
            let mut code = Tagged_Code::new();
            if !TryCast_Code_Union_Smi_Code_Tagged(maybe_code, &raw mut code) {}
            if !sfi.base.is_null()
                && !code.base.is_null()
                && JSFunction::NeedsResetDueToFlushedBytecode_Tagged_SharedFunctionInfo(
                    js_function.op_arrow(),
                    Heap::isolate((*this).heap_),
                    sfi,
                    code,
                )
            {
                Worklist_Tagged_JSFunction_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).flushed_js_functions_local,
                    js_function,
                );
            }
        }
        HeapVisitor_MainMarkingVisitor::VisitJSFunction(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            js_function,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSGlobalProxy(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_JSGlobalProxy,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::IncrementJSGlobalProxyCount(Heap::tracer((*this).heap_));
        HeapVisitor_ConcurrentMarkingVisitor::VisitJSGlobalProxy(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            object,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSGlobalProxy(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_JSGlobalProxy,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::IncrementJSGlobalProxyCount(Heap::tracer((*this).heap_));
        HeapVisitor_MainMarkingVisitor::VisitJSGlobalProxy(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            object,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitSharedFunctionInfo(
        this: *mut Self,
        map: Tagged_Map,
        shared_info: Tagged_SharedFunctionInfo,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let can_flush_bytecode = Self::HasBytecodeArrayForFlushing(this, shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !(*this).should_keep_ages_unchanged_ {
            Self::MakeOlder(this, shared_info);
        }
        if !can_flush_bytecode || !Self::ShouldFlushCode(this, shared_info) {
            Self::VisitTrustedPointer(
                this,
                shared_info.base,
                HeapObject::RawTrustedPointerField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
                    SharedFunctionInfo::kTrustedDataTrustedPointerRange,
                ),
                trusted_pointer_mode::kStrong,
            );
            Self::VisitPointer(
                this,
                shared_info.base,
                HeapObject::RawField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
                ),
            );
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            let baseline_code = SharedFunctionInfo::baseline_code(shared_info.op_arrow(), kAcquireLoad);
            // Visit the bytecode hanging off baseline code.
            Self::VisitProtectedPointer(
                this,
                Tagged_TrustedObject::new_Code(baseline_code),
                TrustedObject::RawProtectedPointerField(
                    &raw const (*baseline_code.op_arrow()).base.base,
                    Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
                ),
            );
            Worklist_Tagged_SharedFunctionInfo_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).code_flushing_candidates_local,
                shared_info,
            );
        } else {
            // In other cases, record as a flushing candidate since we have old
            // bytecode.
            Worklist_Tagged_SharedFunctionInfo_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).code_flushing_candidates_local,
                shared_info,
            );
        }
        HeapVisitor_ConcurrentMarkingVisitor::VisitSharedFunctionInfo(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            shared_info,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitSharedFunctionInfo(
        this: *mut Self,
        map: Tagged_Map,
        shared_info: Tagged_SharedFunctionInfo,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let can_flush_bytecode = Self::HasBytecodeArrayForFlushing(this, shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !(*this).should_keep_ages_unchanged_ {
            Self::MakeOlder(this, shared_info);
        }
        if !can_flush_bytecode || !Self::ShouldFlushCode(this, shared_info) {
            Self::VisitTrustedPointer(
                this,
                shared_info.base,
                HeapObject::RawTrustedPointerField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
                    SharedFunctionInfo::kTrustedDataTrustedPointerRange,
                ),
                trusted_pointer_mode::kStrong,
            );
            Self::VisitPointer(
                this,
                shared_info.base,
                HeapObject::RawField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
                ),
            );
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            let baseline_code = SharedFunctionInfo::baseline_code(shared_info.op_arrow(), kAcquireLoad);
            // Visit the bytecode hanging off baseline code.
            Self::VisitProtectedPointer(
                this,
                Tagged_TrustedObject::new_Code(baseline_code),
                TrustedObject::RawProtectedPointerField(
                    &raw const (*baseline_code.op_arrow()).base.base,
                    Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
                ),
            );
            Worklist_Tagged_SharedFunctionInfo_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).code_flushing_candidates_local,
                shared_info,
            );
        } else {
            // In other cases, record as a flushing candidate since we have old
            // bytecode.
            Worklist_Tagged_SharedFunctionInfo_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).code_flushing_candidates_local,
                shared_info,
            );
        }
        HeapVisitor_MainMarkingVisitor::VisitSharedFunctionInfo(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            shared_info,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn HasBytecodeArrayForFlushing(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        if HeapLayout::InReadOnlySpace(sfi.base) {
            return false;
        }
        if IsFlushingDisabled((*this).code_flush_mode_) {
            return false;
        }
        // TODO(rmcilroy): Enable bytecode flushing for resumable functions.
        if IsResumableFunction(SharedFunctionInfo::kind(sfi.op_arrow()))
            || !SharedFunctionInfo::allows_lazy_compilation(sfi.op_arrow())
        {
            return false;
        }
        // Get a snapshot of the function data field if it is discardable. Note, this
        // is done this way since this function can be called by the concurrent
        // marker.
        let mut data = Tagged_a326::new();
        if !SharedFunctionInfo::CanDiscardCompiled(sfi.op_arrow(), &raw mut data) {
            return false;
        }
        if Is_Code_01f5(data) {
            let baseline_code = TrustedCast_Code_b054(data, SourceLocation::CurrentIfDebug());
            // If baseline code flushing isn't enabled and we have baseline data on SFI
            // we cannot flush baseline / bytecode.
            if !IsBaselineCodeFlushingEnabled((*this).code_flush_mode_) {
                return false;
            }
            Tagged_a326::op_assign_6808(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.op_arrow()));
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // If bytecode flushing isn't enabled and there is no baseline code there is
            // nothing to flush.
            return false;
        }
        // TODO(leszeks): Support flushing of InterpreterData.
        IsBytecodeArray_Tagged_HeapObject(data.base)
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn HasBytecodeArrayForFlushing(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        if HeapLayout::InReadOnlySpace(sfi.base) {
            return false;
        }
        if IsFlushingDisabled((*this).code_flush_mode_) {
            return false;
        }
        // TODO(rmcilroy): Enable bytecode flushing for resumable functions.
        if IsResumableFunction(SharedFunctionInfo::kind(sfi.op_arrow()))
            || !SharedFunctionInfo::allows_lazy_compilation(sfi.op_arrow())
        {
            return false;
        }
        // Get a snapshot of the function data field if it is discardable. Note, this
        // is done this way since this function can be called by the concurrent
        // marker.
        let mut data = Tagged_a326::new();
        if !SharedFunctionInfo::CanDiscardCompiled(sfi.op_arrow(), &raw mut data) {
            return false;
        }
        if Is_Code_01f5(data) {
            let baseline_code = TrustedCast_Code_b054(data, SourceLocation::CurrentIfDebug());
            // If baseline code flushing isn't enabled and we have baseline data on SFI
            // we cannot flush baseline / bytecode.
            if !IsBaselineCodeFlushingEnabled((*this).code_flush_mode_) {
                return false;
            }
            Tagged_a326::op_assign_6808(&raw mut data, Code::bytecode_or_interpreter_data(baseline_code.op_arrow()));
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // If bytecode flushing isn't enabled and there is no baseline code there is
            // nothing to flush.
            return false;
        }
        // TODO(leszeks): Support flushing of InterpreterData.
        IsBytecodeArray_Tagged_HeapObject(data.base)
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn ShouldFlushCode(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        // This method is used both for flushing bytecode and baseline code.
        // During last resort GCs and stress testing we consider all code old.
        Self::IsOld(this, sfi) || IsForceFlushingEnabled((*this).code_flush_mode_)
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn ShouldFlushCode(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        // This method is used both for flushing bytecode and baseline code.
        // During last resort GCs and stress testing we consider all code old.
        Self::IsOld(this, sfi) || IsForceFlushingEnabled((*this).code_flush_mode_)
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn IsOld(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        SharedFunctionInfo::age(sfi.op_arrow()) as i32 >= (*v8_flags.p()).bytecode_old_time.to_i32()
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn IsOld(this: *const Self, sfi: Tagged_SharedFunctionInfo) -> bool {
        SharedFunctionInfo::age(sfi.op_arrow()) as i32 >= (*v8_flags.p()).bytecode_old_time.to_i32()
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn MakeOlder(this: *const Self, sfi: Tagged_SharedFunctionInfo) {
        if (*this).code_flushing_increase_ == 0 {
            return;
        }
        let mut current_age: u16 = 0;
        let mut updated_age: u16 = 0;
        loop {
            current_age = SharedFunctionInfo::age(sfi.op_arrow());
            // When the age is 0, it was reset by the function prologue in
            // Ignition/Sparkplug. But that might have been some time after the last
            // full GC. So in this case we don't increment the value like we normally
            // would but just set the age to 1. All non-0 values can be incremented as
            // expected (we add the number of seconds since the last GC) as they were
            // definitely last executed before the last full GC.
            updated_age = if current_age == 0 {
                1i32
            } else {
                SaturateAdd_u16(current_age, (*this).code_flushing_increase_) as i32
            } as u16;
            if SharedFunctionInfo::CompareExchangeAge(sfi.op_arrow(), current_age, updated_age) == current_age {
                break;
            }
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn MakeOlder(this: *const Self, sfi: Tagged_SharedFunctionInfo) {
        if (*this).code_flushing_increase_ == 0 {
            return;
        }
        let mut current_age: u16 = 0;
        let mut updated_age: u16 = 0;
        loop {
            current_age = SharedFunctionInfo::age(sfi.op_arrow());
            // When the age is 0, it was reset by the function prologue in
            // Ignition/Sparkplug. But that might have been some time after the last
            // full GC. So in this case we don't increment the value like we normally
            // would but just set the age to 1. All non-0 values can be incremented as
            // expected (we add the number of seconds since the last GC) as they were
            // definitely last executed before the last full GC.
            updated_age = if current_age == 0 {
                1i32
            } else {
                SaturateAdd_u16(current_age, (*this).code_flushing_increase_) as i32
            } as u16;
            if SharedFunctionInfo::CompareExchangeAge(sfi.op_arrow(), current_age, updated_age) == current_age {
                break;
            }
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn ShouldFlushBaselineCode(this: *const Self, js_function: Tagged_JSFunction) -> bool {
        if !IsBaselineCodeFlushingEnabled((*this).code_flush_mode_) {
            return false;
        }
        // Do a raw read for shared and code fields here since this function may be
        // called on a concurrent thread. JSFunction itself should be fully
        // initialized here but the SharedFunctionInfo, InstructionStream objects may
        // not be initialized. We read using acquire loads to defend against that.
        let maybe_shared =
            TaggedField_Object::Acquire_Load(js_function.base, offset_of!(JSFunction, shared_function_info_) as i32);
        if !IsSharedFunctionInfo(maybe_shared) {
            return false;
        }
        // See crbug.com/v8/11972 for more details on acquire / release semantics for
        // code field. We don't use release stores when copying code pointers from
        // SFI / FV to JSFunction but it is safe in practice.
        let maybe_code = JSFunction::raw_code_AcquireLoadTag(
            js_function.op_arrow(),
            IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            kAcquireLoad,
        )
        .base;
        if !IsCode(maybe_code) {
            return false;
        }
        let code = TrustedCast_Code_Object_Tagged(maybe_code, SourceLocation::CurrentIfDebug());
        if Code::kind(code.op_arrow()) != code_kind::BASELINE {
            return false;
        }
        let shared = Cast_SharedFunctionInfo_Object_Tagged(maybe_shared, SourceLocation::CurrentIfDebug());
        Self::HasBytecodeArrayForFlushing(this, shared) && Self::ShouldFlushCode(this, shared)
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn ShouldFlushBaselineCode(this: *const Self, js_function: Tagged_JSFunction) -> bool {
        if !IsBaselineCodeFlushingEnabled((*this).code_flush_mode_) {
            return false;
        }
        // Do a raw read for shared and code fields here since this function may be
        // called on a concurrent thread. JSFunction itself should be fully
        // initialized here but the SharedFunctionInfo, InstructionStream objects may
        // not be initialized. We read using acquire loads to defend against that.
        let maybe_shared =
            TaggedField_Object::Acquire_Load(js_function.base, offset_of!(JSFunction, shared_function_info_) as i32);
        if !IsSharedFunctionInfo(maybe_shared) {
            return false;
        }
        // See crbug.com/v8/11972 for more details on acquire / release semantics for
        // code field. We don't use release stores when copying code pointers from
        // SFI / FV to JSFunction but it is safe in practice.
        let maybe_code = JSFunction::raw_code_AcquireLoadTag(
            js_function.op_arrow(),
            IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
            kAcquireLoad,
        )
        .base;
        if !IsCode(maybe_code) {
            return false;
        }
        let code = TrustedCast_Code_Object_Tagged(maybe_code, SourceLocation::CurrentIfDebug());
        if Code::kind(code.op_arrow()) != code_kind::BASELINE {
            return false;
        }
        let shared = Cast_SharedFunctionInfo_Object_Tagged(maybe_shared, SourceLocation::CurrentIfDebug());
        Self::HasBytecodeArrayForFlushing(this, shared) && Self::ShouldFlushCode(this, shared)
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitFixedArrayWithProgressTracker(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_FixedArray,
        progress_tracker: *mut MarkingProgressTracker,
    ) -> usize {
        let size = FixedArray_BodyDescriptor::SizeOf(map, object.base) as usize;
        let chunk = MarkingProgressTracker::GetNextChunkToMark(progress_tracker);
        let total_chunks = MarkingProgressTracker::TotalNumberOfChunks(progress_tracker);
        let mut start: usize = 0;
        let mut end: usize = 0;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.to_bool() {
                let scheduled_chunks: usize = total_chunks.min(MarkingVisitorBase_ConcurrentMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems);
                for _ in 1..scheduled_chunks {
                    MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
                }
            }
            HeapVisitor_ConcurrentMarkingVisitor::VisitMapPointerIfNeeded_108(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ) as *mut HeapVisitor_ConcurrentMarkingVisitor,
                object.base,
            );
            start = SuffixRangeBodyDescriptor_8::kStartOffset as usize;
            end = size.min(MarkingProgressTracker::kChunkSize);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::kChunkSize);
            end = size.min(start.wrapping_add(MarkingProgressTracker::kChunkSize));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(
            MarkingVisitorBase_ConcurrentMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems,
        ) < total_chunks
        {
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.to_bool() {
                MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
            }
        }
        if start < end {
            Self::VisitPointers(
                this,
                object.base,
                HeapObject::RawField(
                    Cast_HeapObject_FixedArray_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                    start as i32,
                ),
                HeapObject::RawField(
                    Cast_HeapObject_FixedArray_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                    end as i32,
                ),
            );
        }
        end.wrapping_sub(start)
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitFixedArrayWithProgressTracker(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_FixedArray,
        progress_tracker: *mut MarkingProgressTracker,
    ) -> usize {
        let size = FixedArray_BodyDescriptor::SizeOf(map, object.base) as usize;
        let chunk = MarkingProgressTracker::GetNextChunkToMark(progress_tracker);
        let total_chunks = MarkingProgressTracker::TotalNumberOfChunks(progress_tracker);
        let mut start: usize = 0;
        let mut end: usize = 0;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.to_bool() {
                let scheduled_chunks: usize = total_chunks.min(
                    MarkingVisitorBase_MainMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems,
                );
                for _ in 1..scheduled_chunks {
                    MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
                }
            }
            HeapVisitor_MainMarkingVisitor::VisitMapPointerIfNeeded_108(
                HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                    as *mut HeapVisitor_MainMarkingVisitor,
                object.base,
            );
            start = SuffixRangeBodyDescriptor_8::kStartOffset as usize;
            end = size.min(MarkingProgressTracker::kChunkSize);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::kChunkSize);
            end = size.min(start.wrapping_add(MarkingProgressTracker::kChunkSize));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(
            MarkingVisitorBase_MainMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems,
        ) < total_chunks
        {
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.to_bool() {
                MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
            }
        }
        if start < end {
            Self::VisitPointers(
                this,
                object.base,
                HeapObject::RawField(
                    Cast_HeapObject_FixedArray_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                    start as i32,
                ),
                HeapObject::RawField(
                    Cast_HeapObject_FixedArray_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
                    end as i32,
                ),
            );
        }
        end.wrapping_sub(start)
    }
}

pub const MarkingVisitorBase_MainMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems: usize = 8;

pub const MarkingVisitorBase_ConcurrentMarkingVisitor_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems:
    usize = 8;

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitFixedArray(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_FixedArray,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker: *mut MarkingProgressTracker = MutablePage::marking_progress_tracker(
            MutablePage::FromHeapObject(Heap::isolate((*this).heap_), object.base),
        );
        if FullMarkingVisitorBase_ConcurrentMarkingVisitor::CanUpdateValuesInHeap(
            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_ConcurrentMarkingVisitor)
                as *mut FullMarkingVisitorBase_ConcurrentMarkingVisitor,
        ) && MarkingProgressTracker::IsEnabled(progress_tracker)
        {
            Self::VisitFixedArrayWithProgressTracker(this, map, object, progress_tracker)
        } else {
            HeapVisitor_ConcurrentMarkingVisitor::VisitFixedArray(
                this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                map,
                object,
                maybe_object_size,
            )
        }
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitFixedArray(
        this: *mut Self,
        map: Tagged_Map,
        object: Tagged_FixedArray,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker: *mut MarkingProgressTracker = MutablePage::marking_progress_tracker(
            MutablePage::FromHeapObject(Heap::isolate((*this).heap_), object.base),
        );
        if FullMarkingVisitorBase_MainMarkingVisitor::CanUpdateValuesInHeap(
            HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                as *mut FullMarkingVisitorBase_MainMarkingVisitor,
        ) && MarkingProgressTracker::IsEnabled(progress_tracker)
        {
            Self::VisitFixedArrayWithProgressTracker(this, map, object, progress_tracker)
        } else {
            HeapVisitor_MainMarkingVisitor::VisitFixedArray(
                this as *mut HeapVisitor_MainMarkingVisitor,
                map,
                object,
                maybe_object_size,
            )
        }
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: Tagged_Map,
        table: Tagged_EphemeronHashTable,
        p3: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_EphemeronHashTable_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values: bool = !(*this).key_to_values_.is_null();
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    &raw const (*table.op_arrow()).base.base.base.base.base,
                    HashTable_0777::EntryToIndex(i) as u32,
                );
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable_0777::KeyAt_RelaxedLoadTag(&raw mut (*table.op_arrow()).base.base, i, kRelaxedLoad),
                    SourceLocation::CurrentIfDebug(),
                );
                ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_1(
                    HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                        this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                    ),
                    table.base,
                    key_slot,
                    key,
                );
                let value_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    &raw const (*table.op_arrow()).base.base.base.base.base,
                    ObjectHashTableBase_9f5f::EntryToValueIndex(i) as u32,
                );
                if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                    (*this).heap_,
                    FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                        HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                        ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
                    ),
                    key,
                ) {
                    Self::VisitPointer(this, table.base, value_slot);
                } else {
                    let value_obj =
                        ObjectHashTableBase_9f5f::ValueAt(table.op_arrow() as *mut ObjectHashTableBase_9f5f, i);
                    if IsHeapObject(value_obj) {
                        let value = Cast_HeapObject_Object_Tagged(value_obj, SourceLocation::CurrentIfDebug());
                        ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                                this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                            ),
                            table.base,
                            value_slot,
                            value,
                        );
                        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                            HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                                this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                            ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
                        ))
                        .base
                        .IsUnmarked(value)
                        {
                            if !use_key_to_values {
                                Worklist_Ephemeron_64_Local::Push(
                                    &raw mut (*(*this).local_weak_objects_).next_ephemerons_local,
                                    Ephemeron { key, value },
                                );
                            } else {
                                let it = raw_hash_map_d8b2::try_emplace_Tagged_HeapObject_0_0(
                                    (*this).key_to_values_ as *mut raw_hash_map_d8b2,
                                    &raw const key,
                                )
                                .first;
                                SmallVector_Tagged_HeapObject_1::push_back(
                                    &raw mut (*raw_hash_set_3740_iterator::op_arrow(&raw const it)).second,
                                    value,
                                );
                            }
                        }
                    }
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        *SafeHeapObjectSize::base_value_a903e(&mut HeapObject::SafeSizeFromMap(
            &raw const (*table.op_arrow()).base.base.base.base.base.base.base,
            map,
        )) as usize
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitEphemeronHashTable(
        this: *mut Self,
        map: Tagged_Map,
        table: Tagged_EphemeronHashTable,
        p3: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_EphemeronHashTable_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values: bool = !(*this).key_to_values_.is_null();
        let mut range_1 = HashTableBase::IterateEntries(&raw const (*table.op_arrow()).base.base.base);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    &raw const (*table.op_arrow()).base.base.base.base.base,
                    HashTable_0777::EntryToIndex(i) as u32,
                );
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable_0777::KeyAt_RelaxedLoadTag(&raw mut (*table.op_arrow()).base.base, i, kRelaxedLoad),
                    SourceLocation::CurrentIfDebug(),
                );
                MainMarkingVisitor::RecordSlot_CompressedObjectSlot_1(
                    HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                    table.base,
                    key_slot,
                    key,
                );
                let value_slot = TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                    &raw const (*table.op_arrow()).base.base.base.base.base,
                    ObjectHashTableBase_9f5f::EntryToValueIndex(i) as u32,
                );
                if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                    (*this).heap_,
                    FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
                        HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                            as *const FullMarkingVisitorBase_MainMarkingVisitor,
                    ),
                    key,
                ) {
                    Self::VisitPointer(this, table.base, value_slot);
                } else {
                    let value_obj =
                        ObjectHashTableBase_9f5f::ValueAt(table.op_arrow() as *mut ObjectHashTableBase_9f5f, i);
                    if IsHeapObject(value_obj) {
                        let value = Cast_HeapObject_Object_Tagged(value_obj, SourceLocation::CurrentIfDebug());
                        MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                            HeapVisitor_MainMarkingVisitor::concrete_visitor(
                                this as *mut HeapVisitor_MainMarkingVisitor,
                            ),
                            table.base,
                            value_slot,
                            value,
                        );
                        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
                            HeapVisitor_MainMarkingVisitor::concrete_visitor(
                                this as *mut HeapVisitor_MainMarkingVisitor,
                            ) as *const FullMarkingVisitorBase_MainMarkingVisitor,
                        ))
                        .base
                        .IsUnmarked(value)
                        {
                            if !use_key_to_values {
                                Worklist_Ephemeron_64_Local::Push(
                                    &raw mut (*(*this).local_weak_objects_).next_ephemerons_local,
                                    Ephemeron { key, value },
                                );
                            } else {
                                let it = raw_hash_map_d8b2::try_emplace_Tagged_HeapObject_0_0(
                                    (*this).key_to_values_ as *mut raw_hash_map_d8b2,
                                    &raw const key,
                                )
                                .first;
                                SmallVector_Tagged_HeapObject_1::push_back(
                                    &raw mut (*raw_hash_set_3740_iterator::op_arrow(&raw const it)).second,
                                    value,
                                );
                            }
                        }
                    }
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        *SafeHeapObjectSize::base_value_a903e(&mut HeapObject::SafeSizeFromMap(
            &raw const (*table.op_arrow()).base.base.base.base.base.base.base,
            map,
        )) as usize
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSWeakRef(
        this: *mut Self,
        map: Tagged_Map,
        weak_ref: Tagged_JSWeakRef,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if IsHeapObject_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow()).base) {
            let target = Cast_HeapObject_218a(JSWeakRef::target(weak_ref.op_arrow()), SourceLocation::CurrentIfDebug());
            if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                (*this).heap_,
                FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                    HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                        this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                    ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
                ),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the VisitJSWeakRef above
                // didn't visit it.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
                );
                ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                    HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                        this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                    ),
                    weak_ref.base,
                    slot,
                    target,
                );
            } else {
                // JSWeakRef points to a potentially dead object. We have to process them
                // when we know the liveness of the whole transitive closure.
                Worklist_Tagged_JSWeakRef_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).js_weak_refs_local,
                    weak_ref,
                );
            }
        }
        HeapVisitor_ConcurrentMarkingVisitor::VisitJSWeakRef(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            weak_ref,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitJSWeakRef(
        this: *mut Self,
        map: Tagged_Map,
        weak_ref: Tagged_JSWeakRef,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if IsHeapObject_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow()).base) {
            let target = Cast_HeapObject_218a(JSWeakRef::target(weak_ref.op_arrow()), SourceLocation::CurrentIfDebug());
            if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                (*this).heap_,
                FullMarkingVisitorBase_MainMarkingVisitor::marking_state(
                    HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor)
                        as *const FullMarkingVisitorBase_MainMarkingVisitor,
                ),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the VisitJSWeakRef above
                // didn't visit it.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl_0_u32,
                );
                MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                    HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                    weak_ref.base,
                    slot,
                    target,
                );
            } else {
                // JSWeakRef points to a potentially dead object. We have to process them
                // when we know the liveness of the whole transitive closure.
                Worklist_Tagged_JSWeakRef_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).js_weak_refs_local,
                    weak_ref,
                );
            }
        }
        HeapVisitor_MainMarkingVisitor::VisitJSWeakRef(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            weak_ref,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitWeakCell(
        this: *mut Self,
        map: Tagged_Map,
        weak_cell: Tagged_WeakCell,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = WeakCell::relaxed_target(weak_cell.op_arrow());
        let unregister_token = WeakCell::relaxed_unregister_token(weak_cell.op_arrow());
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
            ),
            target,
        ) && MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase_ConcurrentMarkingVisitor::marking_state(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ) as *const FullMarkingVisitorBase_ConcurrentMarkingVisitor,
            ),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
            );
            ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ),
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
            );
            ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor_ConcurrentMarkingVisitor::concrete_visitor(
                    this as *mut HeapVisitor_ConcurrentMarkingVisitor,
                ),
                weak_cell.base,
                slot,
                unregister_token,
            );
        } else {
            // WeakCell points to a potentially dead object or a dead unregister
            // token. We have to process them when we know the liveness of the whole
            // transitive closure.
            Worklist_Tagged_WeakCell_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_cells_local,
                weak_cell,
            );
        }
        HeapVisitor_ConcurrentMarkingVisitor::VisitWeakCell(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            weak_cell,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitWeakCell(
        this: *mut Self,
        map: Tagged_Map,
        weak_cell: Tagged_WeakCell,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = WeakCell::relaxed_target(weak_cell.op_arrow());
        let unregister_token = WeakCell::relaxed_unregister_token(weak_cell.op_arrow());
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase_MainMarkingVisitor::marking_state(HeapVisitor_MainMarkingVisitor::concrete_visitor(
                this as *mut HeapVisitor_MainMarkingVisitor,
            )
                as *const FullMarkingVisitorBase_MainMarkingVisitor),
            target,
        ) && MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase_MainMarkingVisitor::marking_state(HeapVisitor_MainMarkingVisitor::concrete_visitor(
                this as *mut HeapVisitor_MainMarkingVisitor,
            )
                as *const FullMarkingVisitorBase_MainMarkingVisitor),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl_0_u32,
            );
            MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl_0_u32,
            );
            MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor_MainMarkingVisitor::concrete_visitor(this as *mut HeapVisitor_MainMarkingVisitor),
                weak_cell.base,
                slot,
                unregister_token,
            );
        } else {
            // WeakCell points to a potentially dead object or a dead unregister
            // token. We have to process them when we know the liveness of the whole
            // transitive closure.
            Worklist_Tagged_WeakCell_64_Local::Push(
                &raw mut (*(*this).local_weak_objects_).weak_cells_local,
                weak_cell,
            );
        }
        HeapVisitor_MainMarkingVisitor::VisitWeakCell(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            weak_cell,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitDescriptorArray(
        this: *mut Self,
        map: Tagged_Map,
        array: Tagged_DescriptorArray,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor_ConcurrentMarkingVisitor::VisitMapPointerIfNeeded_33(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            array.base,
        );
        let size = DescriptorArray_BodyDescriptor::SizeOf(map, array.base);
        Self::VisitPointers(
            this,
            array.base,
            DescriptorArray::GetFirstPointerSlot(array.op_arrow()),
            DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0),
        );
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            array.base,
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(
                DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0).base,
            ),
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(
                DescriptorArray::GetDescriptorSlot(
                    array.op_arrow(),
                    DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32,
                )
                .base,
            ),
        );
        size as usize
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitDescriptorArray(
        this: *mut Self,
        map: Tagged_Map,
        array: Tagged_DescriptorArray,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor_MainMarkingVisitor::VisitMapPointerIfNeeded_33(
            this as *mut HeapVisitor_MainMarkingVisitor,
            array.base,
        );
        let size = DescriptorArray_BodyDescriptor::SizeOf(map, array.base);
        Self::VisitPointers(
            this,
            array.base,
            DescriptorArray::GetFirstPointerSlot(array.op_arrow()),
            DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0),
        );
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            array.base,
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(
                DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0).base,
            ),
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(
                DescriptorArray::GetDescriptorSlot(
                    array.op_arrow(),
                    DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32,
                )
                .base,
            ),
        );
        size as usize
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitMap(
        this: *mut Self,
        meta_map: Tagged_Map,
        map: Tagged_Map,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor_ConcurrentMarkingVisitor::VisitMap(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            meta_map,
            map,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitMap(
        this: *mut Self,
        meta_map: Tagged_Map,
        map: Tagged_Map,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor_MainMarkingVisitor::VisitMap(
            this as *mut HeapVisitor_MainMarkingVisitor,
            meta_map,
            map,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitTransitionArray(
        this: *mut Self,
        map: Tagged_Map,
        array: Tagged_TransitionArray,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).transition_arrays_local,
            array,
        );
        HeapVisitor_ConcurrentMarkingVisitor::VisitTransitionArray(
            this as *mut HeapVisitor_ConcurrentMarkingVisitor,
            map,
            array,
            maybe_object_size,
        )
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitTransitionArray(
        this: *mut Self,
        map: Tagged_Map,
        array: Tagged_TransitionArray,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).transition_arrays_local,
            array,
        );
        HeapVisitor_MainMarkingVisitor::VisitTransitionArray(
            this as *mut HeapVisitor_MainMarkingVisitor,
            map,
            array,
            maybe_object_size,
        )
    }
}

impl FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    pub unsafe fn MarkPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let tag_range: TrustedPointerTagRange = slot.tag_range();
        let handle: u32 = slot.Relaxed_LoadHandle();
        let use_shared_table = IsSharedTrustedPointerType(tag_range);
        let table: *mut TrustedPointerTable = if use_shared_table {
            (*this).base.shared_trusted_pointer_table_
        } else {
            (*this).base.trusted_pointer_table_
        };
        let space: *mut ExternalEntityTable_cae5_Space = if use_shared_table {
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).base.heap_))
        } else {
            Heap::trusted_pointer_space((*this).base.heap_)
        };
        TrustedPointerTable::Mark(table, space, handle);
    }
}

impl FullMarkingVisitorBase_MainMarkingVisitor {
    pub unsafe fn MarkPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let tag_range: TrustedPointerTagRange = slot.tag_range();
        let handle: u32 = slot.Relaxed_LoadHandle();
        let use_shared_table = IsSharedTrustedPointerType(tag_range);
        let table: *mut TrustedPointerTable = if use_shared_table {
            (*this).base.shared_trusted_pointer_table_
        } else {
            (*this).base.trusted_pointer_table_
        };
        let space: *mut ExternalEntityTable_cae5_Space = if use_shared_table {
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).base.heap_))
        } else {
            Heap::trusted_pointer_space((*this).base.heap_)
        };
        TrustedPointerTable::Mark(table, space, handle);
    }
}

// The base class for all marking visitors (main and concurrent marking) but
// also for e.g. the reference summarizer. It implements marking logic with
// support for bytecode flushing, embedder tracing and weak references.
//
// Derived classes are expected to provide the following methods:
// - CanUpdateValuesInHeap
// - AddStrongReferenceForReferenceSummarizer
// - AddWeakReferenceForReferenceSummarizer
// - marking_state
// - MarkPointerTableEntry
// - RecordSlot
// - RecordRelocSlot
//
// These methods capture the difference between the different visitor
// implementations. For example, the concurrent visitor has to use the locking
// for string types that can be transitioned to other types on the main thread
// concurrently. On the other hand, the reference summarizer is not supposed to
// write into heap objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_ConcurrentMarkingVisitor {
    pub base: ConcurrentHeapVisitor_ConcurrentMarkingVisitor,
    pub local_marking_worklists_: *mut MarkingWorklists_Local,
    pub local_weak_objects_: *mut WeakObjects_Local,
    pub key_to_values_: *mut flat_hash_map_3705,
    pub heap_: *mut Heap,
    pub mark_compact_epoch_: u32,
    pub code_flush_mode_: EnumSet_CodeFlushMode,
    pub should_keep_ages_unchanged_: bool,
    pub code_flushing_increase_: u16,
    pub external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_space_: *mut ExternalPointerTable_Space,
    pub cpp_heap_pointer_table_: *mut CppHeapPointerTable,
    pub trusted_pointer_table_: *mut TrustedPointerTable,
    pub shared_trusted_pointer_table_: *mut TrustedPointerTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_ConcurrentMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MarkingVisitorBase_ConcurrentMarkingVisitor, usize),
}

pub static MarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBase_ConcurrentMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBase_ConcurrentMarkingVisitor_vtable {
        destroy: MarkingVisitorBase_ConcurrentMarkingVisitor::dtor,
        delete: |p0| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitInstructionStreamPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCustomWeakPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0,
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
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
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
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitProtectedPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitJSDispatchTableEntry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
        },
    },
},));

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentHeapVisitor_ConcurrentMarkingVisitor::dtor(
            this as *mut ConcurrentHeapVisitor_ConcurrentMarkingVisitor,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_MainMarkingVisitor {
    pub base: ConcurrentHeapVisitor_MainMarkingVisitor,
    pub local_marking_worklists_: *mut MarkingWorklists_Local,
    pub local_weak_objects_: *mut WeakObjects_Local,
    pub key_to_values_: *mut flat_hash_map_3705,
    pub heap_: *mut Heap,
    pub mark_compact_epoch_: u32,
    pub code_flush_mode_: EnumSet_CodeFlushMode,
    pub should_keep_ages_unchanged_: bool,
    pub code_flushing_increase_: u16,
    pub external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_space_: *mut ExternalPointerTable_Space,
    pub cpp_heap_pointer_table_: *mut CppHeapPointerTable,
    pub trusted_pointer_table_: *mut TrustedPointerTable,
    pub shared_trusted_pointer_table_: *mut TrustedPointerTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_MainMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor),
    pub delete: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MarkingVisitorBase_MainMarkingVisitor, usize),
}

pub static MarkingVisitorBase_MainMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBase_MainMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBase_MainMarkingVisitor_vtable {
        destroy: MarkingVisitorBase_MainMarkingVisitor::dtor,
        delete: |p0| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitInstructionStreamPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitCustomWeakPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0,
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
            MarkingVisitorBase_MainMarkingVisitor::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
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
            MarkingVisitorBase_MainMarkingVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
        },
    },
},));

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConcurrentHeapVisitor_MainMarkingVisitor::dtor(this as *mut ConcurrentHeapVisitor_MainMarkingVisitor);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn new(
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet_CodeFlushMode,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor_ConcurrentMarkingVisitor::new(Heap::isolate(heap)),
            local_marking_worklists_: local_marking_worklists,
            local_weak_objects_: local_weak_objects,
            key_to_values_: std::ptr::null_mut::<flat_hash_map_3705>(),
            heap_: heap,
            mark_compact_epoch_: mark_compact_epoch,
            code_flush_mode_: code_flush_mode,
            should_keep_ages_unchanged_: should_keep_ages_unchanged,
            code_flushing_increase_: code_flushing_increase,
            external_pointer_table_: Isolate::external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_table_: Isolate::shared_external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_space_: Isolate::shared_external_pointer_space(Heap::isolate(heap)),
            cpp_heap_pointer_table_: Isolate::cpp_heap_pointer_table(Heap::isolate(heap)),
            trusted_pointer_table_: Isolate::trusted_pointer_table(Heap::isolate(heap)),
            shared_trusted_pointer_table_: Isolate::shared_trusted_pointer_table(Heap::isolate(heap)),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn new(
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet_CodeFlushMode,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor_MainMarkingVisitor::new(Heap::isolate(heap)),
            local_marking_worklists_: local_marking_worklists,
            local_weak_objects_: local_weak_objects,
            key_to_values_: std::ptr::null_mut::<flat_hash_map_3705>(),
            heap_: heap,
            mark_compact_epoch_: mark_compact_epoch,
            code_flush_mode_: code_flush_mode,
            should_keep_ages_unchanged_: should_keep_ages_unchanged,
            code_flushing_increase_: code_flushing_increase,
            external_pointer_table_: Isolate::external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_table_: Isolate::shared_external_pointer_table(Heap::isolate(heap)),
            shared_external_pointer_space_: Isolate::shared_external_pointer_space(Heap::isolate(heap)),
            cpp_heap_pointer_table_: Isolate::cpp_heap_pointer_table(Heap::isolate(heap)),
            trusted_pointer_table_: Isolate::trusted_pointer_table(Heap::isolate(heap)),
            shared_trusted_pointer_table_: Isolate::shared_trusted_pointer_table(Heap::isolate(heap)),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MarkingVisitorBase_MainMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    // ObjectVisitor overrides.
    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        let map = HeapObject::map(host.op_arrow());
        Self::ProcessStrongHeapObject_CompressedObjectSlot(this, host, HeapObject::map_slot(host.op_arrow()), map.base);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        let map = HeapObject::map(host.op_arrow());
        Self::ProcessStrongHeapObject_CompressedObjectSlot(this, host, HeapObject::map_slot(host.op_arrow()), map.base);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointer(this: *mut Self, host: Tagged_HeapObject, p: CompressedObjectSlot) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointer_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, p, p.base.op_add(1));
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedObjectSlot(this, host, start, end);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_CompressedMaybeObjectSlot(this, host, start, end);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        Self::VisitStrongPointerImpl_InstructionStreamSlot(this, host.base, slot);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {
        Self::VisitStrongPointerImpl_InstructionStreamSlot(this, host.base, slot);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitProtectedPointer(this: *mut Self, host: Tagged_TrustedObject, slot: ProtectedPointerSlot) {
        Self::VisitStrongPointerImpl_ProtectedPointerSlot(this, host.base, slot);
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitProtectedPointer(this: *mut Self, host: Tagged_TrustedObject, slot: ProtectedPointerSlot) {
        Self::VisitStrongPointerImpl_ProtectedPointerSlot(this, host.base, slot);
    }
}

impl MarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_TrustedObject,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_ProtectedMaybeObjectSlot(this, host.base, slot, slot.base.base.op_add(1));
    }
}

impl MarkingVisitorBase_MainMarkingVisitor {
    #[inline(always)]
    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_TrustedObject,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::VisitPointersImpl_ProtectedMaybeObjectSlot(this, host.base, slot, slot.base.base.op_add(1));
    }

    #[inline]
    pub unsafe fn SetKeyToValues(this: *mut Self, key_to_values: *mut flat_hash_map_3705) {
        (*this).key_to_values_ = key_to_values;
    }
}

// This is the common base class for main and concurrent full marking visitors.
// Derived class are expected to provide the same methods as for
// MarkingVisitorBase except for those defined in this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    pub base: MarkingVisitorBase_ConcurrentMarkingVisitor,
    pub marking_state_: *mut MarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase_ConcurrentMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer:
        unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut FullMarkingVisitorBase_ConcurrentMarkingVisitor, usize),
}

pub static FullMarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBase_ConcurrentMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBase_ConcurrentMarkingVisitor_vtable {
        destroy: FullMarkingVisitorBase_ConcurrentMarkingVisitor::dtor,
        delete: |p0| unsafe {
            FullMarkingVisitorBase_ConcurrentMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointers(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitInstructionStreamPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCustomWeakPointers(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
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
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCodeTarget(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitEmbeddedPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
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
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitExternalPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitCppHeapPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitTrustedPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                p2,
                p3,
            )
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitProtectedPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitTrustedPointerTableEntry(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitJSDispatchTableEntry(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase_ConcurrentMarkingVisitor::VisitMapPointer(
                p0 as *mut MarkingVisitorBase_ConcurrentMarkingVisitor,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MarkingVisitorBase_ConcurrentMarkingVisitor::dtor(this as *mut MarkingVisitorBase_ConcurrentMarkingVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase_MainMarkingVisitor {
    pub base: MarkingVisitorBase_MainMarkingVisitor,
    pub marking_state_: *mut MarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase_MainMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor),
    pub delete: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor),
    pub VisitPointers: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut FullMarkingVisitorBase_MainMarkingVisitor, usize),
}

pub static FullMarkingVisitorBase_MainMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBase_MainMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBase_MainMarkingVisitor_vtable {
        destroy: FullMarkingVisitorBase_MainMarkingVisitor::dtor,
        delete: |p0| unsafe {
            FullMarkingVisitorBase_MainMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointers(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointers_CompressedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitInstructionStreamPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitCustomWeakPointers(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitPointer_CompressedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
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
            MarkingVisitorBase_MainMarkingVisitor::VisitCodeTarget(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitEmbeddedPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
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
            MarkingVisitorBase_MainMarkingVisitor::VisitExternalPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitCppHeapPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                p2,
                p3,
            )
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitTrustedPointerTableEntry(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase_MainMarkingVisitor::VisitMapPointer(
                p0 as *mut MarkingVisitorBase_MainMarkingVisitor,
                rt::same_bytes(p1),
            )
        },
    },
},));

impl FullMarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MarkingVisitorBase_MainMarkingVisitor::dtor(this as *mut MarkingVisitorBase_MainMarkingVisitor);
    }
}

impl FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet_CodeFlushMode,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase_ConcurrentMarkingVisitor) = MarkingVisitorBase_ConcurrentMarkingVisitor::new(
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) =
            &raw const FullMarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = Heap::marking_state(heap);
    }
}

impl FullMarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet_CodeFlushMode,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase_MainMarkingVisitor) = MarkingVisitorBase_MainMarkingVisitor::new(
            local_marking_worklists,
            local_weak_objects,
            heap,
            mark_compact_epoch,
            code_flush_mode,
            should_keep_ages_unchanged,
            code_flushing_increase,
        );
        *(this as *mut *const rt::Table) =
            &raw const FullMarkingVisitorBase_MainMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = Heap::marking_state(heap);
    }
}

impl FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn CanUpdateValuesInHeap(this: *mut Self) -> bool { true }
}

impl FullMarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn CanUpdateValuesInHeap(this: *mut Self) -> bool { true }
}

impl FullMarkingVisitorBase_ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn marking_state(this: *const Self) -> *mut MarkingState { (*this).marking_state_ }
}

impl FullMarkingVisitorBase_MainMarkingVisitor {
    #[inline]
    pub unsafe fn marking_state(this: *const Self) -> *mut MarkingState { (*this).marking_state_ }
}
