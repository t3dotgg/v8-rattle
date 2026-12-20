// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-visitor-inl.h, src/heap/marking-visitor.h

use crate::include::v8_internal::{
    IsSharedExternalPointerType, TagRange, kArrayBufferExtensionTag, kNullExternalPointerHandle,
};
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_3247d};
use crate::src::base::small_vector::SmallVector_Tagged_HeapObject_1;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::globals::{
    IsBaselineCodeFlushingEnabled, IsByteCodeFlushingEnabled, IsFlushingDisabled, IsForceFlushingEnabled,
    TrustedPointerMode, kAcquireLoad, kNullJSDispatchHandle, kRelaxedLoad, trusted_pointer_mode,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_d8b2;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base::worklist::{
    Worklist_HeapObjectAndSlot_64_Local, Worklist_Local, Worklist_Tagged_EphemeronHashTable_64_Local,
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
use crate::src::heap::heap_visitor::{ConcurrentHeapVisitor, HeapVisitor, MaybeObjectSize};
use crate::src::heap::mark_compact::MainMarkingVisitor;
use crate::src::heap::marking::{MarkingHelper, MarkingHelper_WorklistTarget};
use crate::src::heap::marking_progress_tracker::MarkingProgressTracker;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::weak_object_worklists::{
    DispatchHandleAndCode, Ephemeron, HeapObjectAndCode, HeapObjectAndSlotPOD, WeakObjects_Local,
};
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TryCast_SharedFunctionInfo_Object_Tagged, TryCast_Tagged_Code_ptr,
    internal_Cast_T_SourceLocation_520_00f89, internal_Cast_T_SourceLocation_520_97cd9,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Is_T_202_bf60f,
    internal_TrustedCast_T_SourceLocation_390_30c0d, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
    internal_UncheckedCast_T_244_43efd,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot,
    ProtectedMaybeObjectSlot,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::function_kind::IsResumableFunction;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_object::{
    HeapObject, IsBytecodeArray_Tagged_HeapObject, IsCode, IsDescriptorArray_Tagged_HeapObject, IsFreeSpaceOrFiller,
    IsMap_Tagged_HeapObject, IsSharedFunctionInfo, IsTransitionArray,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, array_buffer_extension_age};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::js_weak_refs::{JSWeakRef, WeakCell};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsHeapObject, IsHeapObject_Tagged_HeapObject};
use crate::src::objects::objects_body_descriptors::{
    DescriptorArray_BodyDescriptor, FixedArray_BodyDescriptor, SuffixRangeBodyDescriptor,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_CompressedObjectSlot_u32_4, SlotBase_ProtectedMaybeObjectSlot_u32_4, TrustedPointerSlot,
    internal_kSlotDataSize_4d82c,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedField_Object, TaggedMember_SharedFunctionInfo};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union_BytecodeArray_0e2d, Union_Symbol_JSReceiver_Undefined, internal_Union_e13b5};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTable;
use crate::src::sandbox::external_entity_table::ExternalEntityTable_Space;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_Space};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::trusted_pointer_table::{TrustedPointerTable, TrustedPointerTableEntry};
use crate::src::sandbox::trusted_pointer_tag::IsSharedTrustedPointerType;
use crate::src::utils::utils::SaturateAdd_u16;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_3705;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_3740_iterator;
use rt::offset_of;

impl<ConcreteVisitor: Copy> MarkingVisitorBase<ConcreteVisitor> {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    // ===========================================================================
    // Visiting strong and weak pointers =========================================
    // ===========================================================================

    /// Marks the object  and pushes it on the marking work list. The `host` is
    /// used for the reference summarizer to valide that the heap snapshot is in
    /// sync with the marker.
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
            FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(HeapVisitor::<ConcreteVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcreteVisitor>,
            )
                as *const FullMarkingVisitorBase<ConcreteVisitor>),
            target_worklist,
            object,
        )
    }

    #[inline(always)]
    pub unsafe fn IsTrivialWeakReferenceValue(host: Tagged_HeapObject, heap_object: Tagged_HeapObject) -> bool {
        !IsMap_Tagged_HeapObject(heap_object)
            || !(IsMap_Tagged_HeapObject(host) || IsTransitionArray(host) || IsDescriptorArray_Tagged_HeapObject(host))
    }

    #[inline(always)]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let handle = slot.Relaxed_LoadHandle();
        let table: *mut ExternalPointerTable;
        let space: *mut ExternalPointerTable_Space;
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
        if !slot.tag_range().op_eq(TagRange::new(kArrayBufferExtensionTag)) {
            return;
        }
        let maybe_extension = ExternalPointerTable::Get(table, handle, slot.tag_range());
        if maybe_extension != 0 {
            let extension = maybe_extension as *mut ArrayBufferExtension;
            let _cmp = base_CmpEQImpl_T_T_424_3247d(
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

    #[inline(always)]
    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        // It's crucial to only load the handle here once and avoid a double-fetch to
        // make sure that a handle (slot) has its corresponding object marked as well.
        let handle = slot.Relaxed_LoadHandle();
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
                if !target_worklist.__Cr_to_bool_const_b2e93() {
                    return;
                }
                Self::MarkObject(
                    this,
                    host,
                    obj,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                );
            }
        }
    }

    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        FullMarkingVisitorBase::<ConcreteVisitor>::MarkPointerTableEntry(
            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                as *mut FullMarkingVisitorBase<ConcreteVisitor>,
            host,
            slot,
        );
    }

    pub unsafe fn VisitJSDispatchTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
        // The code objects referenced from a dispatch table entry are treated as weak
        // references for the purpose of bytecode/baseline flushing, so they are not
        // marked here. See also VisitJSFunction below.
    }

    pub unsafe fn VisitJSDispatchTableEntry_Tagged_InstructionStream(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let jdt = Isolate::js_dispatch_table(Heap::isolate((*this).heap_));
        if JSDispatchTable::IsMarked(jdt, handle) {
            return;
        }
        let code = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, Code>, Code>(
            InstructionStream::raw_code(host.op_arrow(), kAcquireLoad),
        );
        if Code::IsWeakObjectInOptimizedCode(code.op_arrow(), handle) {
            Worklist_Local::<DispatchHandleAndCode, 64>::Push(
                &raw mut (*(*this).local_weak_objects_).weak_dispatch_handles_in_code_local,
                DispatchHandleAndCode { dispatch_handle: handle, code },
            );
            return;
        }
        JSDispatchTable::Mark(jdt, handle);
    }

    pub unsafe fn HasBytecodeArrayForFlushing(
        this: *const Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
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
        let mut data = internal_Tagged_351e1::<Union_BytecodeArray_0e2d, Tagged_HeapObject>::internal_new_2bde7();
        if !SharedFunctionInfo::CanDiscardCompiled(sfi.op_arrow(), &raw mut data) {
            return false;
        }
        if internal_Is_T_202_bf60f::<Union_BytecodeArray_0e2d>(data) {
            let baseline_code = internal_TrustedCast_T_SourceLocation_390_30c0d::<Union_BytecodeArray_0e2d, Code>(
                data,
                SourceLocation::CurrentIfDebug(),
            );
            // If baseline code flushing isn't enabled and we have baseline data on SFI
            // we cannot flush baseline / bytecode.
            if !IsBaselineCodeFlushingEnabled((*this).code_flush_mode_) {
                return false;
            }
            internal_Tagged_351e1::<Union_BytecodeArray_0e2d, Tagged_HeapObject>::op_assign_6808(
                &raw mut data,
                Code::bytecode_or_interpreter_data(baseline_code.op_arrow()),
            );
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // If bytecode flushing isn't enabled and there is no baseline code there is
            // nothing to flush.
            return false;
        }
        // TODO(leszeks): Support flushing of InterpreterData.
        IsBytecodeArray_Tagged_HeapObject(data.base)
    }

    /// Methods needed for supporting code flushing.
    pub unsafe fn ShouldFlushCode(
        this: *const Self,
        sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> bool {
        // This method is used both for flushing bytecode and baseline code.
        // During last resort GCs and stress testing we consider all code old.
        Self::IsOld(this, sfi) || IsForceFlushingEnabled((*this).code_flush_mode_)
    }

    pub unsafe fn IsOld(this: *const Self, sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) -> bool {
        SharedFunctionInfo::age(sfi.op_arrow()) as i32 >= (*v8_flags.p()).bytecode_old_time.to_i32()
    }

    pub unsafe fn MakeOlder(this: *const Self, sfi: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>) {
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

    pub unsafe fn ShouldFlushBaselineCode(
        this: *const Self,
        js_function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) -> bool {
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
        let code = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            maybe_code,
            SourceLocation::CurrentIfDebug(),
        );
        if Code::kind(code.op_arrow()) != code_kind::BASELINE {
            return false;
        }
        let shared = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
            maybe_shared,
            SourceLocation::CurrentIfDebug(),
        );
        Self::HasBytecodeArrayForFlushing(this, shared) && Self::ShouldFlushCode(this, shared)
    }

    #[inline]
    pub unsafe fn VisitCustomWeakPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        // Weak list pointers should be ignored during marking. The lists are
        // reconstructed after GC.
    }
}

impl MarkingVisitorBase<ConcurrentMarkingVisitor> {
    pub unsafe fn internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_cc198(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        ConcurrentMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn internal_ProcessStrongHeapObject_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Tagged_H_a8d51(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn internal_ProcessStrongHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_b177d(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        ConcurrentMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            slot,
            heap_object,
        );
    }

    /// method template arguments
    pub unsafe fn internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_93635(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if (*FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            ConcurrentMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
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
                    HeapObjectAndSlotPOD::<CompressedHeapObjectSlot> { heap_object: host, slot },
                );
            } else {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_non_trivial_local,
                    HeapObjectAndSlotPOD::<CompressedHeapObjectSlot> { heap_object: host, slot },
                );
            }
        }
    }

    pub unsafe fn internal_ProcessWeakHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_bd096(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if (*FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            ConcurrentMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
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
                HeapObjectAndSlotPOD::<ProtectedMaybeObjectSlot> { heap_object: host, slot },
            );
        }
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_ae0b1(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_MaybeObject::internal_new_50c0a();
                let optional_object = HeapVisitor::<ConcurrentMarkingVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(this as *const HeapVisitor<ConcurrentMarkingVisitor>, slot);
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                Tagged_MaybeObject::op_assign_Object(
                    &raw mut object,
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
                );
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut heap_object,
                ) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_cc198(this, host, CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                } else if CompressedMaybeObjectSlot::kCanBeWeak
                    && object.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    Self::internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_93635(this, host, CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_1bff4(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor::<ConcurrentMarkingVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        this as *const HeapVisitor<ConcurrentMarkingVisitor>,
                        slot,
                    );
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut heap_object,
                ) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_cc198(this, host, CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base), heap_object);
                } else if CompressedObjectSlot::kCanBeWeak
                    && object.base.GetHeapObjectIfWeak::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                        &raw mut heap_object,
                    )
                {
                    Self::internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_93635(this, host, CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Prot_21b1a(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            // The fast check doesn't support the trusted cage, so skip it.
            let object = slot.base.internal_Relaxed_Load_const_c706d();
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                Self::internal_ProcessStrongHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_b177d(this, host, slot, heap_object);
            } else if ProtectedMaybeObjectSlot::kCanBeWeak
                && object
                    .base
                    .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            {
                Self::internal_ProcessWeakHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_bd096(this, host, slot, heap_object);
            }
            SlotBase_ProtectedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_ProtectedMaybeObjectSlot_u32_4,
            );
        }
    }

    /// method template arguments
    #[inline(always)]
    pub unsafe fn internal_VisitStrongPointerImpl_InstructionStreamSlot_Tagged_HeapObject_InstructionStreamSlot_185_beb13(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        let object = slot.base.internal_Relaxed_Load_const_5318d();
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            Self::internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_0486b::<
                ExternalCodeCompressionScheme,
            >(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitStrongPointerImpl_ProtectedPointerSlot_Tagged_HeapObject_ProtectedPointerSlot_185_29fb2(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        let object = slot.base.internal_Relaxed_Load_const_f2243();
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            Self::internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_0486b::<
                V8HeapCompressionSchemeImpl<TrustedCage>,
            >(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_1e1c8(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let object = RelocInfo::target_object(rinfo);
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if !(*FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(object)
        {
            let code = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, Code>, Code>(
                InstructionStream::raw_code(host.op_arrow(), kAcquireLoad),
            );
            if Code::IsWeakObject(code.op_arrow(), object) {
                Worklist_Local::<HeapObjectAndCode, 64>::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_objects_in_code_local,
                    HeapObjectAndCode { heap_object: object, code },
                );
            } else {
                Self::MarkObject(
                    this,
                    host.base,
                    object,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                );
            }
        }
        ConcurrentMarkingVisitor::RecordRelocSlot(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            rinfo,
            object,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_4d79a(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, target.base);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        Self::MarkObject(
            this,
            host.base,
            target.base,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        ConcurrentMarkingVisitor::RecordRelocSlot(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            rinfo,
            target.base,
        );
    }

    // ===========================================================================
    // Object participating in bytecode flushing =================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_fa8ca(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        js_function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if Self::ShouldFlushBaselineCode(this, js_function) {
            return HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_e9051(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, js_function, maybe_object_size);
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = JSFunction::dispatch_handle(js_function.op_arrow());
        if !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            // See `ProcessStrongHeapObject()` for synchronization details.
            let mut code = JSDispatchTable::GetCode(Isolate::js_dispatch_table(Heap::isolate((*this).heap_)), handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, code.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                Self::MarkObject(
                    this,
                    js_function.base,
                    code.base,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                );
            }
        }
        // TODO(mythria): Consider updating the check for ShouldFlushBaselineCode to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // At this point the JSFunction is fully initialized which is guaranteed by
            // the marking protocol. However, due to deserialization we may observe
            // fields still as `Smi::uninitialized_deserialization_value()` which is not
            // a valid bailout condition for the `TrustedCast()`.

            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(
                TaggedMember_SharedFunctionInfo::internal_Acquire_Load_const_00ee9(
                    &raw const (*js_function.op_arrow()).shared_function_info_,
                )
                .base
                .base,
            );
            let mut sfi = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
            if !TryCast_SharedFunctionInfo_Object_Tagged(maybe_sfi, &raw mut sfi) {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code = JSFunction::raw_code_AcquireLoadTag(
                js_function.op_arrow(),
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
                kAcquireLoad,
            );
            let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
            if !TryCast_Tagged_Code_ptr::<Code>(maybe_code, &raw mut code) {}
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
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_e9051(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, js_function, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSGlobalProxy_Tagged_Map_Tagged_JSGlobalProxy_MaybeObjectSize_ac810(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::IncrementJSGlobalProxyCount(Heap::tracer((*this).heap_));
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitJSGlobalProxy_Tagged_Map_Tagged_JSGlobalProxy_MaybeObjectSize_abad3(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, object, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitSharedFunctionInfo_Tagged_Map_Tagged_SharedFunctionInfo_MaybeObjec_4e902(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let can_flush_bytecode = Self::HasBytecodeArrayForFlushing(this, shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !(*this).should_keep_ages_unchanged_ {
            Self::MakeOlder(this, shared_info);
        }
        if !can_flush_bytecode || !Self::ShouldFlushCode(this, shared_info) {
            // If the SharedFunctionInfo doesn't have old bytecode visit the function
            // data strongly.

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
            Self::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(
                this,
                shared_info.base,
                HeapObject::RawField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
                ),
            );
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // If bytecode flushing is disabled but baseline code flushing is enabled
            // then we have to visit the bytecode but not the baseline code.
            let baseline_code = SharedFunctionInfo::baseline_code(shared_info.op_arrow(), kAcquireLoad);
            // Visit the bytecode hanging off baseline code.
            Self::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_57fc5(
                this,
                internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Code>(
                    baseline_code,
                ),
                TrustedObject::RawProtectedPointerField(
                    baseline_code.op_arrow() as *const TrustedObject,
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
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitSharedFunctionInfo_Tagged_Map_Tagged_SharedFunctionInfo_MaybeObjec_59487(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, shared_info, maybe_object_size)
    }

    // ===========================================================================
    // Fixed arrays that need incremental processing =============================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn internal_VisitFixedArrayWithProgressTracker_Tagged_Map_Tagged_FixedArray_MarkingProgressTra_66d42(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        progress_tracker: *mut MarkingProgressTracker,
    ) -> usize {
        let size = FixedArray_BodyDescriptor::SizeOf(map, object.base) as usize;
        let chunk = MarkingProgressTracker::GetNextChunkToMark(progress_tracker);
        let total_chunks = MarkingProgressTracker::TotalNumberOfChunks(progress_tracker);
        let start: usize;
        let end: usize;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                let scheduled_chunks =
                    total_chunks.min(MarkingVisitorBase_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems);
                for _ in 1..scheduled_chunks {
                    MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
                }
            }
            HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitMapPointerIfNeeded_108_Tagged_HeapObject_221_00292(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                ) as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                object.base,
            );
            start = SuffixRangeBodyDescriptor::<8>::kStartOffset as usize;
            end = size.min(MarkingProgressTracker::kChunkSize);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::kChunkSize);
            end = size.min(start.wrapping_add(MarkingProgressTracker::kChunkSize));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(MarkingVisitorBase_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems)
            < total_chunks
        {
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
            }
        }
        if start < end {
            Self::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(
                this,
                object.base,
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<FixedArray>(object, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    start as i32,
                ),
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<FixedArray>(object, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    end as i32,
                ),
            );
        }
        end.wrapping_sub(start)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitFixedArray_Tagged_Map_Tagged_FixedArray_MaybeObjectSize_f55ba(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker = MutablePage::marking_progress_tracker(MutablePage::FromHeapObject(
            Heap::isolate((*this).heap_),
            object.base,
        ));
        if FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::CanUpdateValuesInHeap(HeapVisitor::<
            ConcurrentMarkingVisitor,
        >::concrete_visitor(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
        )
            as *mut FullMarkingVisitorBase<ConcurrentMarkingVisitor>)
            && MarkingProgressTracker::IsEnabled(progress_tracker)
        {
            Self::internal_VisitFixedArrayWithProgressTracker_Tagged_Map_Tagged_FixedArray_MarkingProgressTra_66d42(
                this,
                map,
                object,
                progress_tracker,
            )
        } else {
            HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitFixedArray_Tagged_Map_Tagged_FixedArray_MaybeObjectSize_45a16(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, object, maybe_object_size)
        }
    }

    // ===========================================================================
    // Weak JavaScript objects ===================================================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn internal_VisitEphemeronHashTable_Tagged_Map_Tagged_EphemeronHashTable_MaybeObjec_7c4e1(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_EphemeronHashTable_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values = !(*this).key_to_values_.is_null();
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(i) as u32,
                );
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::KeyAt_RelaxedLoadTag::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(
                        table.op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, i, kRelaxedLoad
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_1(
                    HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                        this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                    ),
                    table.base,
                    key_slot,
                    key,
                );
                let value_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i) as u32,
                );
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::ProcessEphemeron.
                if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                    (*this).heap_,
                    FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(HeapVisitor::<
                        ConcurrentMarkingVisitor,
                    >::concrete_visitor(
                        this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                    )
                        as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>),
                    key,
                ) {
                    Self::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(
                        this, table.base, value_slot,
                    );
                } else {
                    let value_obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::ValueAt(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                    if IsHeapObject(value_obj) {
                        let value = Cast_HeapObject_Object_Tagged(value_obj, SourceLocation::CurrentIfDebug());
                        ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                            ),
                            table.base,
                            value_slot,
                            value,
                        );
                        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                        if !target_worklist.__Cr_to_bool_const_b2e93() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(HeapVisitor::<
                            ConcurrentMarkingVisitor,
                        >::concrete_visitor(
                            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                        )
                            as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(value)
                        {
                            if !use_key_to_values {
                                Worklist_Local::<Ephemeron, 64>::Push(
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
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSizeFromMap(
            table.op_arrow() as *const HeapObject,
            map,
        )) as usize
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_e2263(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        weak_ref: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if IsHeapObject_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow()).base) {
            let target = internal_Cast_T_SourceLocation_520_97cd9::<Union_Symbol_JSReceiver_Undefined>(
                JSWeakRef::target(weak_ref.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                (*this).heap_,
                FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
                    HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                        this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                    ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
                ),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the VisitJSWeakRef above
                // didn't visit it.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                );
                ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                    HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                        this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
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
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_028cc(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, weak_ref, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_95214(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        weak_cell: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = WeakCell::relaxed_target(weak_cell.op_arrow());
        let unregister_token = WeakCell::relaxed_unregister_token(weak_cell.op_arrow());
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
            ),
            target,
        ) && MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::marking_state(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                ) as *const FullMarkingVisitorBase<ConcurrentMarkingVisitor>,
            ),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            );
            ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
                ),
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
            );
            ConcurrentMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                    this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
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
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_f149f(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            map,
            weak_cell,
            maybe_object_size,
        )
    }

    // ===========================================================================
    // Custom weakness in descriptor arrays and transition arrays ================
    // ===========================================================================

    #[inline(always)]
    pub unsafe fn internal_VisitDescriptorArray_Tagged_Map_Tagged_DescriptorArray_MaybeObjectSi_92033(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        array: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitMapPointerIfNeeded_33_Tagged_HeapObject_221_c961b(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            array.base,
        );
        let size = DescriptorArray_BodyDescriptor::SizeOf(map, array.base);
        Self::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(
            this,
            array.base,
            DescriptorArray::GetFirstPointerSlot(array.op_arrow()),
            DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0),
        );
        Self::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_19464(
            this,
            array.base,
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(
                DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0).base,
            ),
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(
                DescriptorArray::GetDescriptorSlot(
                    array.op_arrow(),
                    DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32,
                )
                .base,
            ),
        );
        size as usize
    }

    #[inline(always)]
    pub unsafe fn internal_VisitMap_Tagged_Map_Tagged_Map_MaybeObjectSize_32926(
        this: *mut Self,
        meta_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitMap_Tagged_Map_Tagged_Map_MaybeObjectSize_23aba(
            this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_VisitTransitionArray_Tagged_Map_Tagged_TransitionArray_MaybeObjectSi_c59e4(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        array: internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).transition_arrays_local,
            array,
        );
        HeapVisitor::<ConcurrentMarkingVisitor>::internal_VisitTransitionArray_Tagged_Map_Tagged_TransitionArray_MaybeObjectSi_404ab(this as *mut HeapVisitor<ConcurrentMarkingVisitor>, map, array, maybe_object_size)
    }

    #[inline]
    pub unsafe fn internal_dtor_ea8eb(this: *mut Self) {
        ConcurrentHeapVisitor::<ConcurrentMarkingVisitor>::internal_dtor_85581(
            this as *mut ConcurrentHeapVisitor<ConcurrentMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_new_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_580ff(
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<ConcurrentMarkingVisitor>::internal_new_Isolate_ptr_4afde(Heap::isolate(
                heap,
            )),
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
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// ObjectVisitor overrides.
    #[inline]
    pub unsafe fn internal_VisitMapPointer_Tagged_HeapObject_18680(this: *mut Self, host: Tagged_HeapObject) {
        let map = HeapObject::map(host.op_arrow());
        Self::internal_ProcessStrongHeapObject_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Tagged_H_a8d51(this, host, HeapObject::map_slot(host.op_arrow()), map.base);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_1bff4(
            this,
            host,
            p,
            p.base.internal_op_add_u32_const_c2153(1),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_4a481(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_ae0b1(this, host, p, p.base.internal_op_add_u32_const_28566(1));
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_1bff4(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_19464(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_ae0b1(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_df31a(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        Self::internal_VisitStrongPointerImpl_InstructionStreamSlot_Tagged_HeapObject_InstructionStreamSlot_185_beb13(
            this, host.base, slot,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_57fc5(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        Self::internal_VisitStrongPointerImpl_ProtectedPointerSlot_Tagged_HeapObject_ProtectedPointerSlot_185_29fb2(
            this, host.base, slot,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_73e97(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Prot_21b1a(
            this,
            host.base,
            slot,
            slot.base.base.internal_op_add_u32_const_25ea4(1),
        );
    }

    pub unsafe fn internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_0486b<T: Copy>(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        ConcurrentMarkingVisitor::RecordSlot::<T>(
            HeapVisitor::<ConcurrentMarkingVisitor>::concrete_visitor(
                this as *mut HeapVisitor<ConcurrentMarkingVisitor>,
            ),
            host,
            slot,
            heap_object,
        );
    }
}

impl MarkingVisitorBase<MainMarkingVisitor> {
    pub unsafe fn internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_ab179(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        MainMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn internal_ProcessStrongHeapObject_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Tagged_H_a2c18(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn internal_ProcessStrongHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_811c8(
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        MainMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            slot,
            heap_object,
        );
    }

    pub unsafe fn internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_3da42(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedHeapObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if (*FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                as *const FullMarkingVisitorBase<MainMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            MainMarkingVisitor::RecordSlot_CompressedHeapObjectSlot_0(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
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
                    HeapObjectAndSlotPOD::<CompressedHeapObjectSlot> { heap_object: host, slot },
                );
            } else {
                Worklist_HeapObjectAndSlot_64_Local::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_references_non_trivial_local,
                    HeapObjectAndSlotPOD::<CompressedHeapObjectSlot> { heap_object: host, slot },
                );
            }
        }
    }

    pub unsafe fn internal_ProcessWeakHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_d646b(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ProtectedMaybeObjectSlot,
        heap_object: Tagged_HeapObject,
    ) {
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if (*FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                as *const FullMarkingVisitorBase<MainMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(heap_object)
        {
            // Weak references with live values are directly processed here to
            // reduce the processing time of weak cells during the main GC
            // pause.
            MainMarkingVisitor::RecordSlot_ProtectedMaybeObjectSlot_0(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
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
                HeapObjectAndSlotPOD::<ProtectedMaybeObjectSlot> { heap_object: host, slot },
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_8e90a(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let mut object = Tagged_MaybeObject::internal_new_50c0a();
                let optional_object =
                    HeapVisitor::<MainMarkingVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedMaybeObjectSlot(
                        this as *const HeapVisitor<MainMarkingVisitor>,
                        slot,
                    );
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                Tagged_MaybeObject::op_assign_Object(
                    &raw mut object,
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object),
                );
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                    &raw mut heap_object,
                ) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_ab179(this, host, CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                } else if CompressedMaybeObjectSlot::kCanBeWeak
                    && object.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    Self::internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_3da42(this, host, CompressedHeapObjectSlot::new_T::<CompressedMaybeObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_3e147(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let optional_object =
                    HeapVisitor::<MainMarkingVisitor>::GetObjectFilterReadOnlyAndSmiFast_CompressedObjectSlot(
                        this as *const HeapVisitor<MainMarkingVisitor>,
                        slot,
                    );
                if !optional_object.__Cr_to_bool_const_b2e93() {
                    break 'next;
                }
                let object =
                    *__Cr_optional_15d95::<Tagged_Object>::__Cr_op_deref_const_d5249(&raw const optional_object);
                let mut heap_object = Tagged_HeapObject::new();
                if object.base.GetHeapObjectIfStrong::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                    &raw mut heap_object,
                ) {
                    // If the reference changes concurrently from strong to weak, the write
                    // barrier will treat the weak reference as strong, so we won't miss the
                    // weak reference.
                    Self::internal_ProcessStrongHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_ab179(this, host, CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base), heap_object);
                } else if CompressedObjectSlot::kCanBeWeak
                    && object.base.GetHeapObjectIfWeak::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                        &raw mut heap_object,
                    )
                {
                    Self::internal_ProcessWeakHeapObject_CompressedHeapObjectSlot_Tagged_HeapObject_CompressedHeapObjectSlot_Tagg_3da42(this, host, CompressedHeapObjectSlot::new_T::<CompressedObjectSlot>(slot.base), heap_object);
                }
            }
            SlotBase_CompressedObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_CompressedObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointersImpl_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Prot_b0aab(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: ProtectedMaybeObjectSlot,
        end: ProtectedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            // The fast check doesn't support the trusted cage, so skip it.
            let object = slot.base.internal_Relaxed_Load_const_c706d();
            let mut heap_object = Tagged_HeapObject::new();
            if object
                .base
                .GetHeapObjectIfStrong::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            {
                // If the reference changes concurrently from strong to weak, the write
                // barrier will treat the weak reference as strong, so we won't miss the
                // weak reference.
                Self::internal_ProcessStrongHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_811c8(this, host, slot, heap_object);
            } else if ProtectedMaybeObjectSlot::kCanBeWeak
                && object
                    .base
                    .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
            {
                Self::internal_ProcessWeakHeapObject_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Tagg_d646b(this, host, slot, heap_object);
            }
            SlotBase_ProtectedMaybeObjectSlot_u32_4::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot as *mut SlotBase_ProtectedMaybeObjectSlot_u32_4,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitStrongPointerImpl_InstructionStreamSlot_Tagged_HeapObject_InstructionStreamSlot_185_69ab0(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        let object = slot.base.internal_Relaxed_Load_const_5318d();
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            Self::internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_c0fe1::<
                ExternalCodeCompressionScheme,
            >(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitStrongPointerImpl_ProtectedPointerSlot_Tagged_HeapObject_ProtectedPointerSlot_185_0000f(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        let object = slot.base.internal_Relaxed_Load_const_f2243();
        let mut heap_object = Tagged_HeapObject::new();
        if object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>(
                &raw mut heap_object,
            )
        {
            Self::internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_c0fe1::<
                V8HeapCompressionSchemeImpl<TrustedCage>,
            >(this, host, slot, heap_object);
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_594a5(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let object = RelocInfo::target_object(rinfo);
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        if !(*FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                as *const FullMarkingVisitorBase<MainMarkingVisitor>,
        ))
        .base
        .internal_IsMarked_Tagged_HeapObject_const_70ed4(object)
        {
            let code = internal_UncheckedCast_T_244_43efd::<internal_Union_e13b5<Smi, Code>, Code>(
                InstructionStream::raw_code(host.op_arrow(), kAcquireLoad),
            );
            if Code::IsWeakObject(code.op_arrow(), object) {
                Worklist_Local::<HeapObjectAndCode, 64>::Push(
                    &raw mut (*(*this).local_weak_objects_).weak_objects_in_code_local,
                    HeapObjectAndCode { heap_object: object, code },
                );
            } else {
                Self::MarkObject(
                    this,
                    host.base,
                    object,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                );
            }
        }
        MainMarkingVisitor::RecordRelocSlot(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            rinfo,
            object,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_2fb80(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        rinfo: *mut RelocInfo,
    ) {
        let target = InstructionStream::FromTargetAddress(RelocInfo::target_address(rinfo));
        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, target.base);
        if !target_worklist.__Cr_to_bool_const_b2e93() {
            return;
        }
        Self::MarkObject(
            this,
            host.base,
            target.base,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        MainMarkingVisitor::RecordRelocSlot(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            rinfo,
            target.base,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_67f66(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        js_function: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if Self::ShouldFlushBaselineCode(this, js_function) {
            return HeapVisitor::<MainMarkingVisitor>::internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_b5484(this as *mut HeapVisitor<MainMarkingVisitor>, map, js_function, maybe_object_size);
        }
        // We're not flushing the Code, so mark it as alive.
        // Here we can see JSFunctions that aren't fully initialized (e.g. during
        // deserialization) so we need to check for the null handle.
        let handle = JSFunction::dispatch_handle(js_function.op_arrow());
        if !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            // See `ProcessStrongHeapObject()` for synchronization details.
            let mut code = JSDispatchTable::GetCode(Isolate::js_dispatch_table(Heap::isolate((*this).heap_)), handle);
            // Dispatch table operations on code are synchronizing, so there's no need
            // to synchronize the page.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, code.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                Self::MarkObject(
                    this,
                    js_function.base,
                    code.base,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                );
            }
        }
        // TODO(mythria): Consider updating the check for ShouldFlushBaselineCode to
        // also include cases where there is old bytecode even when there is no
        // baseline code and remove this check here.
        if IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // At this point the JSFunction is fully initialized which is guaranteed by
            // the marking protocol. However, due to deserialization we may observe
            // fields still as `Smi::uninitialized_deserialization_value()` which is not
            // a valid bailout condition for the `TrustedCast()`.

            // The SFI itself is synchronized via acq/rel pair here.
            let maybe_sfi = Tagged_Object::new_TaggedImpl_1_usize(
                TaggedMember_SharedFunctionInfo::internal_Acquire_Load_const_00ee9(
                    &raw const (*js_function.op_arrow()).shared_function_info_,
                )
                .base
                .base,
            );
            let mut sfi = internal_Tagged_c3d49::<SharedFunctionInfo, Tagged_HeapObject>::new();
            if !TryCast_SharedFunctionInfo_Object_Tagged(maybe_sfi, &raw mut sfi) {}
            // Code is synchronized via acq/release pair here and in the dispatch table
            // if enabled.
            let maybe_code = JSFunction::raw_code_AcquireLoadTag(
                js_function.op_arrow(),
                IsolateForSandbox::new_Isolate(Heap::isolate((*this).heap_)),
                kAcquireLoad,
            );
            let mut code = internal_Tagged_c3d49::<Code, Tagged_HeapObject>::new();
            if !TryCast_Tagged_Code_ptr::<Code>(maybe_code, &raw mut code) {}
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
        HeapVisitor::<MainMarkingVisitor>::internal_VisitJSFunction_Tagged_Map_Tagged_JSFunction_MaybeObjectSize_b5484(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            map,
            js_function,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSGlobalProxy_Tagged_Map_Tagged_JSGlobalProxy_MaybeObjectSize_c6a59(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<JSGlobalProxy, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        GCTracer::IncrementJSGlobalProxyCount(Heap::tracer((*this).heap_));
        HeapVisitor::<MainMarkingVisitor>::internal_VisitJSGlobalProxy_Tagged_Map_Tagged_JSGlobalProxy_MaybeObjectSize_21238(this as *mut HeapVisitor<MainMarkingVisitor>, map, object, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitSharedFunctionInfo_Tagged_Map_Tagged_SharedFunctionInfo_MaybeObjec_fe3fc(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        shared_info: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let can_flush_bytecode = Self::HasBytecodeArrayForFlushing(this, shared_info);
        // We found a BytecodeArray that can be flushed. Increment the age of the SFI.
        if can_flush_bytecode && !(*this).should_keep_ages_unchanged_ {
            Self::MakeOlder(this, shared_info);
        }
        if !can_flush_bytecode || !Self::ShouldFlushCode(this, shared_info) {
            // If the SharedFunctionInfo doesn't have old bytecode visit the function
            // data strongly.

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
            Self::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
                this,
                shared_info.base,
                HeapObject::RawField(
                    shared_info.op_arrow() as *const HeapObject,
                    offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
                ),
            );
        } else if !IsByteCodeFlushingEnabled((*this).code_flush_mode_) {
            // If bytecode flushing is disabled but baseline code flushing is enabled
            // then we have to visit the bytecode but not the baseline code.
            let baseline_code = SharedFunctionInfo::baseline_code(shared_info.op_arrow(), kAcquireLoad);
            // Visit the bytecode hanging off baseline code.
            Self::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(
                this,
                internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<Code>(
                    baseline_code,
                ),
                TrustedObject::RawProtectedPointerField(
                    baseline_code.op_arrow() as *const TrustedObject,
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
        HeapVisitor::<MainMarkingVisitor>::internal_VisitSharedFunctionInfo_Tagged_Map_Tagged_SharedFunctionInfo_MaybeObjec_72d00(this as *mut HeapVisitor<MainMarkingVisitor>, map, shared_info, maybe_object_size)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitFixedArrayWithProgressTracker_Tagged_Map_Tagged_FixedArray_MarkingProgressTra_8695f(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        progress_tracker: *mut MarkingProgressTracker,
    ) -> usize {
        let size = FixedArray_BodyDescriptor::SizeOf(map, object.base) as usize;
        let chunk = MarkingProgressTracker::GetNextChunkToMark(progress_tracker);
        let total_chunks = MarkingProgressTracker::TotalNumberOfChunks(progress_tracker);
        let start: usize;
        let end: usize;
        if chunk == 0 {
            // We just started marking the fixed array. Push the total number of chunks
            // to the marking worklist and publish it so that other markers can
            // participate.
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                let scheduled_chunks =
                    total_chunks.min(MarkingVisitorBase_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems);
                for _ in 1..scheduled_chunks {
                    MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                    // Publish each chunk into a new segment so that other markers would be
                    // able to steal work. This is probabilistic (a single marker can be
                    // fast and steal multiple segments), but it works well in practice.
                    MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
                }
            }
            HeapVisitor::<MainMarkingVisitor>::internal_VisitMapPointerIfNeeded_108_Tagged_HeapObject_221_0bf77(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                    as *mut HeapVisitor<MainMarkingVisitor>,
                object.base,
            );
            start = SuffixRangeBodyDescriptor::<8>::kStartOffset as usize;
            end = size.min(MarkingProgressTracker::kChunkSize);
        } else {
            start = chunk.wrapping_mul(MarkingProgressTracker::kChunkSize);
            end = size.min(start.wrapping_add(MarkingProgressTracker::kChunkSize));
        }
        // Repost the task if needed.
        if chunk.wrapping_add(MarkingVisitorBase_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems)
            < total_chunks
        {
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, object.base);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                MarkingWorklists_Local::Push((*this).local_marking_worklists_, object.base);
                MarkingWorklists_Local::ShareWork((*this).local_marking_worklists_);
            }
        }
        if start < end {
            Self::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(
                this,
                object.base,
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<FixedArray>(object, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    start as i32,
                ),
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<FixedArray>(object, SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    end as i32,
                ),
            );
        }
        end.wrapping_sub(start)
    }

    #[inline(always)]
    pub unsafe fn internal_VisitFixedArray_Tagged_Map_Tagged_FixedArray_MaybeObjectSize_87ccf(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let progress_tracker = MutablePage::marking_progress_tracker(MutablePage::FromHeapObject(
            Heap::isolate((*this).heap_),
            object.base,
        ));
        if FullMarkingVisitorBase::<MainMarkingVisitor>::CanUpdateValuesInHeap(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                as *mut FullMarkingVisitorBase<MainMarkingVisitor>,
        ) && MarkingProgressTracker::IsEnabled(progress_tracker)
        {
            Self::internal_VisitFixedArrayWithProgressTracker_Tagged_Map_Tagged_FixedArray_MarkingProgressTra_8695f(
                this,
                map,
                object,
                progress_tracker,
            )
        } else {
            HeapVisitor::<MainMarkingVisitor>::internal_VisitFixedArray_Tagged_Map_Tagged_FixedArray_MaybeObjectSize_22d02(this as *mut HeapVisitor<MainMarkingVisitor>, map, object, maybe_object_size)
        }
    }

    #[inline(always)]
    pub unsafe fn internal_VisitEphemeronHashTable_Tagged_Map_Tagged_EphemeronHashTable_MaybeObjec_3d55b(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        table: internal_Tagged_c3d49<EphemeronHashTable, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_EphemeronHashTable_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values = !(*this).key_to_values_.is_null();
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(i) as u32,
                );
                let key = Cast_HeapObject_Object_Tagged(
                    HashTable::<EphemeronHashTable, EphemeronHashTableShape>::KeyAt_RelaxedLoadTag::<
                        { kEntrySize },
                        { kElementsStartIndex },
                    >(
                        table.op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, i, kRelaxedLoad
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                MainMarkingVisitor::RecordSlot_CompressedObjectSlot_1(
                    HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
                    table.base,
                    key_slot,
                    key,
                );
                let value_slot = TaggedArrayBase_FixedArray_Object::internal_RawFieldOfElementAt_u32_const_0861e(
                    table.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i) as u32,
                );
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::ProcessEphemeron.
                if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                    (*this).heap_,
                    FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
                        HeapVisitor::<MainMarkingVisitor>::concrete_visitor(
                            this as *mut HeapVisitor<MainMarkingVisitor>,
                        ) as *const FullMarkingVisitorBase<MainMarkingVisitor>,
                    ),
                    key,
                ) {
                    Self::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
                        this, table.base, value_slot,
                    );
                } else {
                    let value_obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::ValueAt(
                        table.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                    if IsHeapObject(value_obj) {
                        let value = Cast_HeapObject_Object_Tagged(value_obj, SourceLocation::CurrentIfDebug());
                        MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(
                                this as *mut HeapVisitor<MainMarkingVisitor>,
                            ),
                            table.base,
                            value_slot,
                            value,
                        );
                        let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, value);
                        if !target_worklist.__Cr_to_bool_const_b2e93() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
                            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(
                                this as *mut HeapVisitor<MainMarkingVisitor>,
                            ) as *const FullMarkingVisitorBase<MainMarkingVisitor>,
                        ))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(value)
                        {
                            if !use_key_to_values {
                                Worklist_Local::<Ephemeron, 64>::Push(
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
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSizeFromMap(
            table.op_arrow() as *const HeapObject,
            map,
        )) as usize
    }

    #[inline(always)]
    pub unsafe fn internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_b3741(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        weak_ref: internal_Tagged_c3d49<JSWeakRef, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        if IsHeapObject_Tagged_HeapObject(JSWeakRef::target(weak_ref.op_arrow()).base) {
            let target = internal_Cast_T_SourceLocation_520_97cd9::<Union_Symbol_JSReceiver_Undefined>(
                JSWeakRef::target(weak_ref.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
                (*this).heap_,
                FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
                    HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                        as *const FullMarkingVisitorBase<MainMarkingVisitor>,
                ),
                target,
            ) {
                // Record the slot inside the JSWeakRef, since the VisitJSWeakRef above
                // didn't visit it.
                let slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*weak_ref.op_arrow()).target_ as *const TaggedImpl<0, u32>,
                );
                MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                    HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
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
        HeapVisitor::<MainMarkingVisitor>::internal_VisitJSWeakRef_Tagged_Map_Tagged_JSWeakRef_MaybeObjectSize_8c675(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            map,
            weak_ref,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_c2468(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        weak_cell: internal_Tagged_c3d49<WeakCell, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        let target = WeakCell::relaxed_target(weak_cell.op_arrow());
        let unregister_token = WeakCell::relaxed_unregister_token(weak_cell.op_arrow());
        if MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                    as *const FullMarkingVisitorBase<MainMarkingVisitor>,
            ),
            target,
        ) && MarkingHelper::IsMarkedOrAlwaysLive_MarkingState(
            (*this).heap_,
            FullMarkingVisitorBase::<MainMarkingVisitor>::marking_state(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>)
                    as *const FullMarkingVisitorBase<MainMarkingVisitor>,
            ),
            unregister_token,
        ) {
            // Record the slots inside the WeakCell, since its IterateBody doesn't visit
            // it.
            let mut slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).target_ as *const TaggedImpl<0, u32>,
            );
            MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
                weak_cell.base,
                slot,
                target,
            );
            slot = CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                &raw mut (*weak_cell.op_arrow()).unregister_token_ as *const TaggedImpl<0, u32>,
            );
            MainMarkingVisitor::RecordSlot_CompressedObjectSlot_0(
                HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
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
        HeapVisitor::<MainMarkingVisitor>::internal_VisitWeakCell_Tagged_Map_Tagged_WeakCell_MaybeObjectSize_164be(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            map,
            weak_cell,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_VisitDescriptorArray_Tagged_Map_Tagged_DescriptorArray_MaybeObjectSi_6504d(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        array: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        p3: MaybeObjectSize,
    ) -> usize {
        HeapVisitor::<MainMarkingVisitor>::internal_VisitMapPointerIfNeeded_33_Tagged_HeapObject_221_0307a(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            array.base,
        );
        let size = DescriptorArray_BodyDescriptor::SizeOf(map, array.base);
        Self::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(
            this,
            array.base,
            DescriptorArray::GetFirstPointerSlot(array.op_arrow()),
            DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0),
        );
        Self::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(
            this,
            array.base,
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(
                DescriptorArray::GetDescriptorSlot(array.op_arrow(), 0).base,
            ),
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(
                DescriptorArray::GetDescriptorSlot(
                    array.op_arrow(),
                    DescriptorArray::number_of_all_descriptors(array.op_arrow()) as i32,
                )
                .base,
            ),
        );
        size as usize
    }

    #[inline(always)]
    pub unsafe fn internal_VisitMap_Tagged_Map_Tagged_Map_MaybeObjectSize_23156(
        this: *mut Self,
        meta_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        // Mark the pointer fields of the Map. If there is a transitions array, it has
        // been marked already, so it is fine that one of these fields contains a
        // pointer to it.
        HeapVisitor::<MainMarkingVisitor>::internal_VisitMap_Tagged_Map_Tagged_Map_MaybeObjectSize_853dc(
            this as *mut HeapVisitor<MainMarkingVisitor>,
            meta_map,
            map,
            maybe_object_size,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_VisitTransitionArray_Tagged_Map_Tagged_TransitionArray_MaybeObjectSi_4c5f0(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        array: internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject>,
        maybe_object_size: MaybeObjectSize,
    ) -> usize {
        Worklist_Tagged_TransitionArray_64_Local::Push(
            &raw mut (*(*this).local_weak_objects_).transition_arrays_local,
            array,
        );
        HeapVisitor::<MainMarkingVisitor>::internal_VisitTransitionArray_Tagged_Map_Tagged_TransitionArray_MaybeObjectSi_564f7(this as *mut HeapVisitor<MainMarkingVisitor>, map, array, maybe_object_size)
    }

    #[inline]
    pub unsafe fn internal_dtor_9fccc(this: *mut Self) {
        ConcurrentHeapVisitor::<MainMarkingVisitor>::internal_dtor_6675e(
            this as *mut ConcurrentHeapVisitor<MainMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_new_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_40869(
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) -> Self {
        let mut this = Self {
            base: ConcurrentHeapVisitor::<MainMarkingVisitor>::internal_new_Isolate_ptr_2f1da(Heap::isolate(heap)),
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
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const MarkingVisitorBase_MainMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_VisitMapPointer_Tagged_HeapObject_9cb1f(this: *mut Self, host: Tagged_HeapObject) {
        let map = HeapObject::map(host.op_arrow());
        Self::internal_ProcessStrongHeapObject_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Tagged_H_a2c18(this, host, HeapObject::map_slot(host.op_arrow()), map.base);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_3e147(
            this,
            host,
            p,
            p.base.internal_op_add_u32_const_c2153(1),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_e919d(
        this: *mut Self,
        host: Tagged_HeapObject,
        p: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_8e90a(this, host, p, p.base.internal_op_add_u32_const_28566(1));
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedObjectSlot_Tagged_HeapObject_CompressedObjectSlot_Compress_3e147(
            this, host, start, end,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_CompressedMaybeObjectSlot_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_8e90a(this, host, start, end);
    }

    #[inline(always)]
    pub unsafe fn internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_d47ab(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        Self::internal_VisitStrongPointerImpl_InstructionStreamSlot_Tagged_HeapObject_InstructionStreamSlot_185_69ab0(
            this, host.base, slot,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        Self::internal_VisitStrongPointerImpl_ProtectedPointerSlot_Tagged_HeapObject_ProtectedPointerSlot_185_0000f(
            this, host.base, slot,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_9ad4e(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        Self::internal_VisitPointersImpl_ProtectedMaybeObjectSlot_Tagged_HeapObject_ProtectedMaybeObjectSlot_Prot_b0aab(
            this,
            host.base,
            slot,
            slot.base.base.internal_op_add_u32_const_25ea4(1),
        );
    }

    #[inline]
    pub unsafe fn SetKeyToValues(this: *mut Self, key_to_values: *mut flat_hash_map_3705) {
        (*this).key_to_values_ = key_to_values;
    }

    pub unsafe fn internal_ProcessStrongHeapObject_Tagged_HeapObject_T_Tagged_HeapObject_62_c0fe1<T: Copy>(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: OffHeapCompressedObjectSlot<T>,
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
        if !target_worklist.__Cr_to_bool_const_b2e93() {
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
        Self::MarkObject(
            this,
            host,
            heap_object,
            *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
        );
        MainMarkingVisitor::RecordSlot::<T>(
            HeapVisitor::<MainMarkingVisitor>::concrete_visitor(this as *mut HeapVisitor<MainMarkingVisitor>),
            host,
            slot,
            heap_object,
        );
    }
}

pub const MarkingVisitorBase_VisitFixedArrayWithProgressTracker_kMaxQueuedWorklistItems: usize = 8;

impl<ConcreteVisitor: Copy> FullMarkingVisitorBase<ConcreteVisitor> {
    pub unsafe fn MarkPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let tag_range = slot.tag_range();
        let handle = slot.Relaxed_LoadHandle();
        // We must not see an uninitialized 'self' indirect pointer as we might
        // otherwise fail to mark the table entry as alive.
        let use_shared_table = IsSharedTrustedPointerType(tag_range);
        let table: *mut TrustedPointerTable = if use_shared_table {
            (*this).base.shared_trusted_pointer_table_
        } else {
            (*this).base.trusted_pointer_table_
        };
        let space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864> = if use_shared_table {
            Isolate::shared_trusted_pointer_space(Heap::isolate((*this).base.heap_))
        } else {
            Heap::trusted_pointer_space((*this).base.heap_)
        };
        TrustedPointerTable::Mark(table, space, handle);
    }

    #[inline]
    pub unsafe fn CanUpdateValuesInHeap(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn marking_state(this: *const Self) -> *mut MarkingState { (*this).marking_state_ }
}

/// The base class for all marking visitors (main and concurrent marking) but
/// also for e.g. the reference summarizer. It implements marking logic with
/// support for bytecode flushing, embedder tracing and weak references.
///
/// Derived classes are expected to provide the following methods:
/// - CanUpdateValuesInHeap
/// - AddStrongReferenceForReferenceSummarizer
/// - AddWeakReferenceForReferenceSummarizer
/// - marking_state
/// - MarkPointerTableEntry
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
    pub local_marking_worklists_: *mut MarkingWorklists_Local,
    pub local_weak_objects_: *mut WeakObjects_Local,
    pub key_to_values_: *mut flat_hash_map_3705,
    pub heap_: *mut Heap,
    pub mark_compact_epoch_: u32,
    pub code_flush_mode_: EnumSet<i32, i32>,
    pub should_keep_ages_unchanged_: bool,
    pub code_flushing_increase_: u16,
    pub external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_table_: *mut ExternalPointerTable,
    pub shared_external_pointer_space_: *mut ExternalPointerTable_Space,
    pub cpp_heap_pointer_table_: *mut CppHeapPointerTable,
    pub trusted_pointer_table_: *mut TrustedPointerTable,
    pub shared_trusted_pointer_table_: *mut TrustedPointerTable,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_vtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>),
    pub VisitPointers: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut MarkingVisitorBase<ConcreteVisitor>, usize),
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static MarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBase_vtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBase_vtable::<ConcurrentMarkingVisitor> {
        destroy: MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_dtor_ea8eb,
        delete: |p0| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_dtor_ea8eb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_19464(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_df31a(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCustomWeakPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_4a481(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_4d79a(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_1e1c8(p0, rt::same_bytes(p1), p2)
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
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_57fc5(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_73e97(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitJSDispatchTableEntry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_18680(
                p0,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MarkingVisitorBase_MainMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<MarkingVisitorBase_vtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVisitorBase_vtable::<MainMarkingVisitor> {
        destroy: MarkingVisitorBase::<MainMarkingVisitor>::internal_dtor_9fccc,
        delete: |p0| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_dtor_9fccc(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_d47ab(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitCustomWeakPointers(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_e919d(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_2fb80(p0, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_594a5(p0, rt::same_bytes(p1), p2)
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
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_9ad4e(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_9cb1f(
                p0,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

/// This is the common base class for main and concurrent full marking visitors.
/// Derived class are expected to provide the same methods as for
/// MarkingVisitorBase except for those defined in this class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase<ConcreteVisitor> {
    pub base: MarkingVisitorBase<ConcreteVisitor>,
    pub marking_state_: *mut MarkingState,
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullMarkingVisitorBase_vtable<ConcreteVisitor> {
    pub destroy: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>),
    pub delete: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>),
    pub VisitPointers: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut FullMarkingVisitorBase<ConcreteVisitor>, usize),
    pub _of: std::marker::PhantomData<ConcreteVisitor>,
}

pub static FullMarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBase_vtable<ConcurrentMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBase_vtable::<ConcurrentMarkingVisitor> {
        destroy: FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_dtor_5e056,
        delete: |p0| unsafe {
            FullMarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_dtor_5e056(p0);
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
        _of: std::marker::PhantomData,
    },
},));

impl FullMarkingVisitorBase<ConcurrentMarkingVisitor> {
    #[inline]
    pub unsafe fn internal_dtor_5e056(this: *mut Self) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_dtor_ea8eb(
            this as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_52936(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>) = MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_new_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_580ff(local_marking_worklists, local_weak_objects, heap, mark_compact_epoch, code_flush_mode, should_keep_ages_unchanged, code_flushing_increase);
        *(this as *mut *const rt::Table) =
            &raw const FullMarkingVisitorBase_ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = Heap::marking_state(heap);
    }
}

pub static FullMarkingVisitorBase_MainMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<FullMarkingVisitorBase_vtable<MainMarkingVisitor>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FullMarkingVisitorBase_vtable::<MainMarkingVisitor> {
        destroy: FullMarkingVisitorBase::<MainMarkingVisitor>::internal_dtor_9dc8e,
        delete: |p0| unsafe {
            FullMarkingVisitorBase::<MainMarkingVisitor>::internal_dtor_9dc8e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitPointers_2: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_d47ab(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitCustomWeakPointers(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        VisitPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_e919d(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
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
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitCodeTarget_Tagged_InstructionStream_RelocInfo_ptr_2fb80(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), p2)
        },
        VisitEmbeddedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitEmbeddedPointer_Tagged_InstructionStream_RelocInfo_ptr_594a5(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), p2)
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
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitCppHeapPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointer(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
                p3,
            )
        },
        VisitProtectedPointer: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitProtectedPointer_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_9ad4e(p0 as *mut MarkingVisitorBase<MainMarkingVisitor>, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitTrustedPointerTableEntry(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                p2,
            )
        },
        VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        VisitMapPointer: |p0, p1| unsafe {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_9cb1f(
                p0 as *mut MarkingVisitorBase<MainMarkingVisitor>,
                rt::same_bytes(p1),
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl FullMarkingVisitorBase<MainMarkingVisitor> {
    #[inline]
    pub unsafe fn internal_dtor_9dc8e(this: *mut Self) {
        MarkingVisitorBase::<MainMarkingVisitor>::internal_dtor_9fccc(
            this as *mut MarkingVisitorBase<MainMarkingVisitor>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_c5da1(
        this: *mut Self,
        local_marking_worklists: *mut MarkingWorklists_Local,
        local_weak_objects: *mut WeakObjects_Local,
        heap: *mut Heap,
        mark_compact_epoch: u32,
        code_flush_mode: EnumSet<i32, i32>,
        should_keep_ages_unchanged: bool,
        code_flushing_increase: u16,
    ) {
        *(this as *mut MarkingVisitorBase<MainMarkingVisitor>) = MarkingVisitorBase::<MainMarkingVisitor>::internal_new_Local_ptr_Local_ptr_Heap_ptr_u32_EnumSet_CodeFl_40869(local_marking_worklists, local_weak_objects, heap, mark_compact_epoch, code_flush_mode, should_keep_ages_unchanged, code_flushing_increase);
        *(this as *mut *const rt::Table) =
            &raw const FullMarkingVisitorBase_MainMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = Heap::marking_state(heap);
    }
}
