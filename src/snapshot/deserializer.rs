// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ExternalPointerTag, IsManagedExternalPointerType, kExternalPointerNullTag, kNullAddress, kNullExternalPointerHandle,
};
use crate::include::v8_primitive::String__ExternalStringResourceBase;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::{
    HasGuardRegions, InSharedSpace, InitializedFlag, JSDispatchHandle, ResizableFlag, SharedFlag,
    op_eq_JSDispatchHandle_ref,
};
use crate::src::base::vector::{
    Vector_0add, Vector_3445, Vector_4064, Vector_91c8, Vector_const_DirectHandle_AccessorInfo,
    Vector_const_DirectHandle_Map, Vector_const_DirectHandle_Script, Vector_const_u8,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, GarbageCollector, HeapObjectReferenceType,
    IsSharedAllocationType, allocation_type, heap_object_reference_type, kCppHeapPointerSlotSize, kDontThrow,
    kExternalPointerSlotSize, kNullJSDispatchHandle, kNullJSDispatchHandle_, kObjectAlignmentBits, kSystemPointerSize,
    kTaggedAligned, kTaggedSize, script_event_type,
};
use crate::src::copies::base::logging::{
    CmpEQImpl_5604, CmpEQImpl_u32_u32, CmpEQImpl_u8_u8, CmpLTImpl_u32_i32, CmpLTImpl_u32_u32, CmpLTImpl_u32_usize,
};
use crate::src::copies::include::v8_internal::{
    ExternalPointerTagRange, TrustedPointerTagRange, WrappedIterator_8a29, WrappedIterator_c5c2,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_9327, __wrap_iter_c710, op_eq___wrap_iter_9327_ref, op_eq___wrap_iter_c710_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_BackingStore_43bf7, op_eq_BackingStore_07b1};
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::copies::lib::__utility::exchange::exchange_6b8a;
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_a0f38,
    __Cr_get_0_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_d82fd,
    __Cr_get_1_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_5daa0,
    __Cr_get_1_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_f5a06,
    __Cr_pair_u32_UnresolvedForwardRef_55b09, __Cr_pair_u32_UnresolvedForwardRef_a616e,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_UnresolvedForwardRef_42873, __Cr_vector_UnresolvedForwardRef_b43bc,
    __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5, __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a,
    __Cr_vector_shared_ptr_BackingStore_ac584, vector_1b58, vector_Handle_HeapObject, vector_JSDispatchHandle,
    vector_ReadOnlyPage_ptr, vector_Tagged_Object,
};
use crate::src::copies::lib::span::span_887b;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandleVector_AccessorInfo, DirectHandleVector_ExposedTrustedObject, DirectHandleVector_FunctionTemplateInfo,
    DirectHandleVector_HeapObject, DirectHandleVector_InstructionStream, DirectHandleVector_InterceptorInfo,
    DirectHandleVector_Map, DirectHandleVector_Script, DirectHandle_AccessorInfo, DirectHandle_ExposedTrustedObject,
    DirectHandle_FunctionTemplateInfo, DirectHandle_HeapObject, DirectHandle_InstructionStream,
    DirectHandle_InterceptorInfo, DirectHandle_InternalizedString, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_Script, Handle_HeapObject, direct_handle_Code, direct_handle_Code_LocalIsolate_ptr,
    direct_handle_HeapObject, direct_handle_HeapObject_LocalIsolate_ptr, handle_HeapObject,
    handle_HeapObject_LocalIsolate_ptr, indirect_handle_BytecodeArray, indirect_handle_BytecodeArray_LocalIsolate_ptr,
};
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags_gc_stats;
use crate::src::objects::backing_store::{BackingStore, wasm_memory_flag};
use crate::src::objects::casting::{
    Cast_1c5c, Cast_288c, Cast_5df1, Cast_605f, Cast_AccessorInfo_HeapObject_Handle,
    Cast_ExternalString_HeapObject_Tagged, Cast_HeapObject_0e77, Cast_HeapObject_Object_Handle,
    Cast_HeapObject_Object_Tagged, Cast_InterceptorInfo_74f1, Cast_JSArrayBuffer_6400,
    Cast_JSArrayBuffer_JSReceiver_Tagged, Cast_JSDate_JSReceiver_Tagged, Cast_JSReceiver_HeapObject_Handle,
    Cast_JSTypedArray_JSReceiver_Tagged, Cast_Map_HeapObject_DirectHandle, Cast_Map_HeapObject_Handle,
    Cast_NativeContext_HeapObject_Tagged, Cast_Script_HeapObject_Handle, Cast_Script_HeapObject_Tagged,
    Cast_String__HeapObject_Tagged, Cast_d483, Is_BytecodeArray_6959, TrustedCast_83af, TrustedCast_BytecodeArray_223b,
    TrustedCast_Code_HeapObject_DirectHandle, TrustedCast_Code_HeapObject_Tagged,
    TrustedCast_TrustedObject_HeapObject_Tagged, TrustedCast_cd9e, TrustedCast_dda6,
    UncheckedCast_Map_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::hash_table::HashTable_0777_kElementsStartOffset_;
use crate::src::objects::heap_object::{HeapObject, IsEphemeronHashTable, IsSharedFunctionInfo_Tagged_HeapObject};
use crate::src::objects::instance_type::{
    InstanceType, IsAccessorInfo_InstanceType, IsCode_InstanceType, IsExternalString_InstanceType,
    IsFunctionTemplateInfo_InstanceType, IsInstructionStream_InstanceType, IsInterceptorInfo_InstanceType,
    IsInternalizedString_InstanceType, IsJSArrayBuffer_InstanceType, IsJSDataView_InstanceType, IsJSDate_InstanceType,
    IsJSRabGsabDataView_InstanceType, IsJSReceiver_InstanceType, IsJSTypedArray_InstanceType, IsMap_InstanceType,
    IsNativeContext_InstanceType, IsScript_InstanceType, IsSharedFunctionInfo_InstanceType, IsString_InstanceType,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::map::{ExtendedMap, ExtendedMap_BitsEx, Map};
use crate::src::objects::maybe_object::ClearedValue;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    FastInReadOnlySpaceOrSmallSmi_Tagged_MaybeObject, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    kVariableSizeSentinel,
};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, MemsetTagged_CompressedObjectSlot,
    SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_FullMaybeObjectSlot_usize_8,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, ExternalStringResourceWrapper, SharedStringAccessGuardIfNeeded, String_};
use crate::src::objects::string_table::{StringTable, StringTableKey};
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_ExternalString, Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_InternalizedString,
    Tagged_Map, Tagged_MaybeObject, Tagged_Object, Tagged_Script, Tagged_String_, Tagged_TrustedObject,
};
use crate::src::objects::tagged_impl::ShortPrint_1_usize__IO_FILE_ptr;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::bytecode_verifier::BytecodeVerifier;
use crate::src::sandbox::cppheap_pointer_tag::kExternalStringResourceTag;
use crate::src::sandbox::external_pointer_table::{ExternalPointerTable, ExternalPointerTable_ManagedResource};
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTagFromInstanceType;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::snapshot::references::{SnapshotSpace, snapshot_space};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace,
    SerializerDeserializer_BytecodeValueEncoder_128_0_127, SerializerDeserializer_BytecodeValueEncoder_48_2_17,
    SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex, SerializerDeserializer_BytecodeValueEncoder_96_1_32,
    SerializerDeserializer_EncodedCppHeapPointer, SerializerDeserializer_EncodedExternalPointer,
    SerializerDeserializer_EncodedJSDispatchEntry, SerializerDeserializer_VariableRepeatRootCount,
    serializer_deserializer_external_reference_kind,
};
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;

// A SlotAccessor for a slot in a HeapObject, which abstracts the slot
// operations done by the deserializer in a way which is GC-safe. In particular,
// rather than an absolute slot address, this accessor holds a Handle to the
// HeapObject, which is updated if the HeapObject moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHeapObject {
    pub object_: Handle_HeapObject,
    pub offset_: i32,
}

impl SlotAccessorForHeapObject {
    #[inline]
    pub unsafe fn ForSlotIndex(object: Handle_HeapObject, index: i32) -> Self {
        Self::new(object, index.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn ForSlotOffset(object: Handle_HeapObject, offset: i32) -> Self { Self::new(object, offset) }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot {
        HeapObject::RawMaybeWeakField(self.object_.op_arrow().op_arrow(), self.offset_)
    }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        HeapObject::RawExternalPointerField(
            self.object_.op_arrow().op_arrow(),
            self.offset_,
            ExternalPointerTagRange::new(tag),
        )
    }

    #[inline]
    pub unsafe fn object(self) -> Handle_HeapObject { self.object_ }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset_ }

    // Writes the given value to this slot, with an offset (e.g. for repeat
    // writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn Write(
        this: *mut Self,
        value: Tagged_MaybeObject,
        slot_offset: i32,
        mut mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot: CompressedMaybeObjectSlot = (*this).slot().base.op_add(slot_offset as u32);
        current_slot.Relaxed_Store(value);
        if mode as i32 != SKIP_WRITE_BARRIER as i32 && FastInReadOnlySpaceOrSmallSmi_Tagged_MaybeObject(value) {
            // TODO(jgruber): Remove this once WriteBarrier::ForValue() contains the
            // same check.
            mode = SKIP_WRITE_BARRIER;
        }
        WriteBarrier::ForValue_MaybeObject_Tagged_HeapObject((*this).object_.op_deref(), current_slot, value, mode);
        1
    }

    #[inline]
    pub unsafe fn Write_Tagged_HeapObject(
        this: *mut Self,
        value: Tagged_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write(
            this,
            Tagged_MaybeObject::new_HeapObjectReference(Tagged_HeapObjectReference::new_HeapObject(value, ref_type)),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write_Tagged_HeapObject(this, value.op_deref(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        let object = TrustedCast_cd9e(value, SourceLocation::CurrentIfDebug());
        let instance_type = Map::instance_type(HeapObject::map(value.op_arrow()).op_arrow());
        let shared = SharedFlag::base_new_bool_ref_758fd(HeapLayout::InAnySharedSpace(value));
        let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
        let dest = HeapObject::RawTrustedPointerField(
            (*this).object_.op_arrow().op_arrow(),
            (*this).offset_,
            TrustedPointerTagRange::new(tag),
        );
        dest.store(object);
        WriteBarrier::ForTrustedPointer((*this).object_.op_deref(), dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerTo(this: *mut Self, value: Tagged_TrustedObject, mode: WriteBarrierMode) -> i32 {
        let host =
            TrustedCast_TrustedObject_HeapObject_Tagged((*this).object_.op_deref(), SourceLocation::CurrentIfDebug());
        let dest = TrustedObject::RawProtectedPointerField(host.op_arrow(), (*this).offset_);
        dest.base.store(Tagged_Object::new_TaggedImpl_1_usize(value.base.base));
        WriteBarrier::ForProtectedPointer(host, dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn new(object: Handle_HeapObject, offset: i32) -> Self { Self { object_: object, offset_: offset } }
}

// A SlotAccessor for absolute full slot addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForRootSlots {
    pub slot_: FullMaybeObjectSlot,
}

impl SlotAccessorForRootSlots {
    #[inline]
    pub unsafe fn new(slot: FullMaybeObjectSlot) -> Self { Self { slot_: slot } }

    #[inline]
    pub unsafe fn slot(self) -> FullMaybeObjectSlot { self.slot_ }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn object(self) -> Handle_HeapObject { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn offset(self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }

    // Writes the given value to this slot, with an offset (e.g. for repeat
    // writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn Write(this: *mut Self, value: Tagged_MaybeObject, slot_offset: i32, mode: WriteBarrierMode) -> i32 {
        let current_slot: FullMaybeObjectSlot = (*this).slot().base.op_add(slot_offset as u32);
        current_slot.Relaxed_Store(value);
        1
    }

    #[inline]
    pub unsafe fn Write_Tagged_HeapObject(
        this: *mut Self,
        value: Tagged_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write(
            this,
            Tagged_MaybeObject::new_HeapObjectReference(Tagged_HeapObjectReference::new_HeapObject(value, ref_type)),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write_Tagged_HeapObject(this, value.op_deref(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerTo(this: *mut Self, value: Tagged_TrustedObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

// A SlotAccessor for creating a Handle, which saves a Handle allocation when
// a Handle already exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHandle_Isolate {
    pub handle_: *mut DirectHandle_HeapObject,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHandle_LocalIsolate {
    pub handle_: *mut DirectHandle_HeapObject,
    pub isolate_: *mut LocalIsolate,
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn new(handle: *mut DirectHandle_HeapObject, isolate: *mut Isolate) -> Self {
        Self { handle_: handle, isolate_: isolate }
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn new(handle: *mut DirectHandle_HeapObject, isolate: *mut LocalIsolate) -> Self {
        Self { handle_: handle, isolate_: isolate }
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn object(self) -> Handle_HeapObject { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn object(self) -> Handle_HeapObject { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn offset(self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn offset(self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn Write(this: *mut Self, value: Tagged_MaybeObject, slot_offset: i32, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn Write(this: *mut Self, value: Tagged_MaybeObject, slot_offset: i32, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn Write_Tagged_HeapObject(
        this: *mut Self,
        value: Tagged_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle_ = direct_handle_HeapObject(value, (*this).isolate_);
        1
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn Write_Tagged_HeapObject(
        this: *mut Self,
        value: Tagged_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle_ = direct_handle_HeapObject_LocalIsolate_ptr(value, (*this).isolate_);
        1
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle_ = value;
        1
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle_HeapObject,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle_ = value;
        1
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_Isolate {
    #[inline]
    pub unsafe fn WriteProtectedPointerTo(this: *mut Self, value: Tagged_TrustedObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle_LocalIsolate {
    #[inline]
    pub unsafe fn WriteProtectedPointerTo(this: *mut Self, value: Tagged_TrustedObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Deserializer_Isolate {
    pub unsafe fn WriteHeapPointer_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle_Isolate::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHandle_Isolate::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHeapObject::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHeapObject::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForRootSlots::Write_Tagged_HeapObject(&raw mut slot_accessor, heap_object, descr.type_, 0, mode)
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn WriteHeapPointer_2473(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle_LocalIsolate::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHandle_LocalIsolate::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHeapObject::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHeapObject::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForRootSlots::Write_Tagged_HeapObject(&raw mut slot_accessor, heap_object, descr.type_, 0, mode)
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle_Isolate::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object.op_deref(), mode)
        } else if descr.is_protected_pointer {
            SlotAccessorForHandle_Isolate::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForHandle_Isolate::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHeapObject::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object.op_deref(), mode)
        } else if descr.is_protected_pointer {
            SlotAccessorForHeapObject::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForHeapObject::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_Isolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object.op_deref(), mode)
        } else if descr.is_protected_pointer {
            SlotAccessorForRootSlots::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForRootSlots::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn WriteHeapPointer_e5dd(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle_LocalIsolate::WriteTrustedPointerTo(
                &raw mut slot_accessor,
                heap_object.op_deref(),
                mode,
            )
        } else if descr.is_protected_pointer {
            SlotAccessorForHandle_LocalIsolate::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForHandle_LocalIsolate::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHeapObject::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object.op_deref(), mode)
        } else if descr.is_protected_pointer {
            SlotAccessorForHeapObject::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForHeapObject::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: DirectHandle_HeapObject,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object.op_deref(), mode)
        } else if descr.is_protected_pointer {
            SlotAccessorForRootSlots::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_TrustedObject_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug()),
                mode,
            )
        } else {
            SlotAccessorForRootSlots::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn WriteExternalPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32 {
        let mut managed_resource: *mut ExternalPointerTable_ManagedResource =
            std::ptr::null_mut::<ExternalPointerTable_ManagedResource>();
        let mut owning_table: *mut ExternalPointerTable = std::ptr::null_mut::<ExternalPointerTable>();
        let mut original_handle: u32 = kNullExternalPointerHandle;
        if IsManagedExternalPointerType(ExternalPointerTagRange::new(tag)) {
            managed_resource = value as *mut ExternalPointerTable_ManagedResource;
            owning_table = (*managed_resource).owning_table_;
            original_handle = (*managed_resource).ept_entry_;
            (*managed_resource).owning_table_ = std::ptr::null_mut::<ExternalPointerTable>();
            (*managed_resource).ept_entry_ = kNullExternalPointerHandle;
        }
        if tag == kExternalPointerNullTag && value == kNullAddress {
            ExternalPointerSlot::init_lazily_initialized(&raw mut dest);
        } else {
            ExternalPointerSlot::init(
                &raw mut dest,
                IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                host,
                value,
                tag,
            );
        }
        if !managed_resource.is_null() {
            (*managed_resource).owning_table_ = owning_table;
            (*managed_resource).ept_entry_ = original_handle;
        }
        // ExternalPointers can only be written into HeapObject fields, therefore they
        // cover (kExternalPointerSlotSize / kTaggedSize) slots.
        kExternalPointerSlotSize / kTaggedSize
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn WriteExternalPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32 {
        let mut managed_resource: *mut ExternalPointerTable_ManagedResource =
            std::ptr::null_mut::<ExternalPointerTable_ManagedResource>();
        let mut owning_table: *mut ExternalPointerTable = std::ptr::null_mut::<ExternalPointerTable>();
        let mut original_handle: u32 = kNullExternalPointerHandle;
        if IsManagedExternalPointerType(ExternalPointerTagRange::new(tag)) {
            managed_resource = value as *mut ExternalPointerTable_ManagedResource;
            owning_table = (*managed_resource).owning_table_;
            original_handle = (*managed_resource).ept_entry_;
            (*managed_resource).owning_table_ = std::ptr::null_mut::<ExternalPointerTable>();
            (*managed_resource).ept_entry_ = kNullExternalPointerHandle;
        }
        if tag == kExternalPointerNullTag && value == kNullAddress {
            ExternalPointerSlot::init_lazily_initialized(&raw mut dest);
        } else {
            ExternalPointerSlot::init(
                &raw mut dest,
                IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                host,
                value,
                tag,
            );
        }
        if !managed_resource.is_null() {
            (*managed_resource).owning_table_ = owning_table;
            (*managed_resource).ept_entry_ = original_handle;
        }
        // ExternalPointers can only be written into HeapObject fields, therefore they
        // cover (kExternalPointerSlotSize / kTaggedSize) slots.
        kExternalPointerSlotSize / kTaggedSize
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        untrusted_payload: Vector_const_u8,
        trusted_payload: Vector_const_u8,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: Deserializer_Isolate_SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = &raw const Deserializer_Isolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).attached_objects_ = DirectHandleVector_HeapObject::new_Isolate(isolate);
        (*this).source_ = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number_ = magic_number;
        (*this).new_maps_ = DirectHandleVector_Map::new_Isolate(isolate);
        (*this).new_instruction_stream_objects_ = DirectHandleVector_InstructionStream::new_Isolate(isolate);
        (*this).accessor_infos_ = DirectHandleVector_AccessorInfo::new_Isolate(isolate);
        (*this).interceptor_infos_ = DirectHandleVector_InterceptorInfo::new_Isolate(isolate);
        (*this).function_template_infos_ = DirectHandleVector_FunctionTemplateInfo::new_Isolate(isolate);
        (*this).new_scripts_ = DirectHandleVector_Script::new_Isolate(isolate);
        (*this).new_exposed_trusted_objects_ = DirectHandleVector_ExposedTrustedObject::new_Isolate(isolate);
        (*this).backing_stores_ = __Cr_vector_shared_ptr_BackingStore_ac584::new();
        (*this).back_refs_ = vector_Handle_HeapObject::new();
        (*this).num_fixed_back_refs_ = 0;
        (*this).js_dispatch_entries_ = vector_JSDispatchHandle::new();
        (*this).unresolved_forward_refs_ = __Cr_vector_UnresolvedForwardRef_42873::new();
        (*this).num_unresolved_forward_refs_ = 0;
        (*this).trusted_payload_ = trusted_payload;
        (*this).external_references_ = vector_1b58::new();
        (*this).trusted_dispatch_handles_ = vector_JSDispatchHandle::new();
        (*this).untrusted_back_refs_ = vector_Handle_HeapObject::new();
        (*this).trusted_export_refs_ = __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::new();
        (*this).section_ = if Self::HasUntrustedSection(trust_level) {
            deserializer_isolate_section::kUntrusted
        } else {
            deserializer_isolate_section::kCombined
        };
        (*this).deserializing_user_code_ = deserializing_user_code;
        (*this).next_reference_is_weak_ = false;
        (*this).next_reference_is_trusted_pointer_ = false;
        (*this).next_reference_is_protected_pointer = false;
        (*this).should_rehash_ = ((*v8_flags.p()).rehash_snapshot.to_bool() && can_rehash) || deserializing_user_code;
        (*this).to_rehash_ = DirectHandleVector_HeapObject::new_Isolate(isolate);
        (*this).no_gc_stats_ = Deserializer_Isolate_DisableGCStats::new();
        (*this).depth_ = 0;
        Isolate::RegisterDeserializerStarted(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // kEmptyBackingStoreRefSentinel) in a deserialized object requiring fix-up.
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new()).0,
        );
        vector_Handle_HeapObject::reserve(&raw mut (*this).back_refs_, 2048);
        vector_JSDispatchHandle::reserve(&raw mut (*this).js_dispatch_entries_, 512);
        let _cmp = CmpEQImpl_u32_u32((*this).magic_number_, SerializedData::kMagicNumber);
        rt::check!(_cmp, V8_Fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        untrusted_payload: Vector_const_u8,
        trusted_payload: Vector_const_u8,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: Deserializer_LocalIsolate_SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = &raw const Deserializer_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).attached_objects_ = DirectHandleVector_HeapObject::new_LocalIsolate(isolate);
        (*this).source_ = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number_ = magic_number;
        (*this).new_maps_ = DirectHandleVector_Map::new_LocalIsolate(isolate);
        (*this).new_instruction_stream_objects_ = DirectHandleVector_InstructionStream::new_LocalIsolate(isolate);
        (*this).accessor_infos_ = DirectHandleVector_AccessorInfo::new_LocalIsolate(isolate);
        (*this).interceptor_infos_ = DirectHandleVector_InterceptorInfo::new_LocalIsolate(isolate);
        (*this).function_template_infos_ = DirectHandleVector_FunctionTemplateInfo::new_LocalIsolate(isolate);
        (*this).new_scripts_ = DirectHandleVector_Script::new_LocalIsolate(isolate);
        (*this).new_exposed_trusted_objects_ = DirectHandleVector_ExposedTrustedObject::new_LocalIsolate(isolate);
        (*this).backing_stores_ = __Cr_vector_shared_ptr_BackingStore_ac584::new();
        (*this).back_refs_ = vector_Handle_HeapObject::new();
        (*this).num_fixed_back_refs_ = 0;
        (*this).js_dispatch_entries_ = vector_JSDispatchHandle::new();
        (*this).unresolved_forward_refs_ = __Cr_vector_UnresolvedForwardRef_b43bc::new();
        (*this).num_unresolved_forward_refs_ = 0;
        (*this).trusted_payload_ = trusted_payload;
        (*this).external_references_ = vector_1b58::new();
        (*this).trusted_dispatch_handles_ = vector_JSDispatchHandle::new();
        (*this).untrusted_back_refs_ = vector_Handle_HeapObject::new();
        (*this).trusted_export_refs_ = __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::new();
        (*this).section_ = if Self::HasUntrustedSection(trust_level) {
            deserializer_local_isolate_section::kUntrusted
        } else {
            deserializer_local_isolate_section::kCombined
        };
        (*this).deserializing_user_code_ = deserializing_user_code;
        (*this).next_reference_is_weak_ = false;
        (*this).next_reference_is_trusted_pointer_ = false;
        (*this).next_reference_is_protected_pointer = false;
        (*this).should_rehash_ = ((*v8_flags.p()).rehash_snapshot.to_bool() && can_rehash) || deserializing_user_code;
        (*this).to_rehash_ = DirectHandleVector_HeapObject::new_LocalIsolate(isolate);
        (*this).no_gc_stats_ = Deserializer_LocalIsolate_DisableGCStats::new();
        (*this).depth_ = 0;
        LocalIsolate::RegisterDeserializerStarted(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // kEmptyBackingStoreRefSentinel) in a deserialized object requiring fix-up.
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new()).0,
        );
        vector_Handle_HeapObject::reserve(&raw mut (*this).back_refs_, 2048);
        vector_JSDispatchHandle::reserve(&raw mut (*this).js_dispatch_entries_, 512);
        let _cmp = CmpEQImpl_u32_u32((*this).magic_number_, SerializedData::kMagicNumber);
        rt::check!(_cmp, V8_Fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }
}

impl Deserializer_Isolate {
    pub unsafe fn Rehash(this: *mut Self) {
        let mut begin_1 = DirectHandleVector_HeapObject::begin(&raw mut (*this).to_rehash_);
        let end_1 = DirectHandleVector_HeapObject::end(&raw mut (*this).to_rehash_);
        while !WrappedIterator_8a29::op_eq_7c24(&raw const begin_1, &raw const end_1) {
            let item = *begin_1.op_deref();
            HeapObject::RehashBasedOnMap_Isolate(item.op_arrow().op_arrow().op_arrow(), Self::isolate(this));
            WrappedIterator_8a29::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn Rehash(this: *mut Self) {
        let mut begin_1 = DirectHandleVector_HeapObject::begin(&raw mut (*this).to_rehash_);
        let end_1 = DirectHandleVector_HeapObject::end(&raw mut (*this).to_rehash_);
        while !WrappedIterator_8a29::op_eq_7c24(&raw const begin_1, &raw const end_1) {
            let item = *begin_1.op_deref();
            HeapObject::RehashBasedOnMap_LocalIsolate(item.op_arrow().op_arrow().op_arrow(), Self::isolate(this));
            WrappedIterator_8a29::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Deserializer_Isolate_VTABLE.0.0.slots as *const rt::Table;
        Isolate::RegisterDeserializerFinished((*this).isolate_);
        Deserializer_Isolate_DisableGCStats::dtor(&raw mut (*this).no_gc_stats_);
        DirectHandleVector_HeapObject::dtor(&raw mut (*this).to_rehash_);
        __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::dtor(&raw mut (*this).trusted_export_refs_);
        vector_Handle_HeapObject::dtor(&raw mut (*this).untrusted_back_refs_);
        vector_JSDispatchHandle::dtor(&raw mut (*this).trusted_dispatch_handles_);
        vector_1b58::dtor(&raw mut (*this).external_references_);
        __Cr_vector_UnresolvedForwardRef_42873::dtor(&raw mut (*this).unresolved_forward_refs_);
        vector_JSDispatchHandle::dtor(&raw mut (*this).js_dispatch_entries_);
        vector_Handle_HeapObject::dtor(&raw mut (*this).back_refs_);
        __Cr_vector_shared_ptr_BackingStore_ac584::dtor(&raw mut (*this).backing_stores_);
        DirectHandleVector_ExposedTrustedObject::dtor(&raw mut (*this).new_exposed_trusted_objects_);
        DirectHandleVector_Script::dtor(&raw mut (*this).new_scripts_);
        DirectHandleVector_FunctionTemplateInfo::dtor(&raw mut (*this).function_template_infos_);
        DirectHandleVector_InterceptorInfo::dtor(&raw mut (*this).interceptor_infos_);
        DirectHandleVector_AccessorInfo::dtor(&raw mut (*this).accessor_infos_);
        DirectHandleVector_InstructionStream::dtor(&raw mut (*this).new_instruction_stream_objects_);
        DirectHandleVector_Map::dtor(&raw mut (*this).new_maps_);
        DirectHandleVector_HeapObject::dtor(&raw mut (*this).attached_objects_);
        SerializerDeserializer::dtor(this as *mut SerializerDeserializer);
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Deserializer_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        LocalIsolate::RegisterDeserializerFinished((*this).isolate_);
        Deserializer_LocalIsolate_DisableGCStats::dtor(&raw mut (*this).no_gc_stats_);
        DirectHandleVector_HeapObject::dtor(&raw mut (*this).to_rehash_);
        __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::dtor(&raw mut (*this).trusted_export_refs_);
        vector_Handle_HeapObject::dtor(&raw mut (*this).untrusted_back_refs_);
        vector_JSDispatchHandle::dtor(&raw mut (*this).trusted_dispatch_handles_);
        vector_1b58::dtor(&raw mut (*this).external_references_);
        __Cr_vector_UnresolvedForwardRef_b43bc::dtor(&raw mut (*this).unresolved_forward_refs_);
        vector_JSDispatchHandle::dtor(&raw mut (*this).js_dispatch_entries_);
        vector_Handle_HeapObject::dtor(&raw mut (*this).back_refs_);
        __Cr_vector_shared_ptr_BackingStore_ac584::dtor(&raw mut (*this).backing_stores_);
        DirectHandleVector_ExposedTrustedObject::dtor(&raw mut (*this).new_exposed_trusted_objects_);
        DirectHandleVector_Script::dtor(&raw mut (*this).new_scripts_);
        DirectHandleVector_FunctionTemplateInfo::dtor(&raw mut (*this).function_template_infos_);
        DirectHandleVector_InterceptorInfo::dtor(&raw mut (*this).interceptor_infos_);
        DirectHandleVector_AccessorInfo::dtor(&raw mut (*this).accessor_infos_);
        DirectHandleVector_InstructionStream::dtor(&raw mut (*this).new_instruction_stream_objects_);
        DirectHandleVector_Map::dtor(&raw mut (*this).new_maps_);
        DirectHandleVector_HeapObject::dtor(&raw mut (*this).attached_objects_);
        SerializerDeserializer::dtor(this as *mut SerializerDeserializer);
    }
}

impl Deserializer_Isolate {
    // This is called on the roots.  It is the driver of the deserialization
    // process.  It is also called on the body of each function.
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::ReadData(
            this,
            FullMaybeObjectSlot::new_FullObjectSlot(start.base),
            FullMaybeObjectSlot::new_FullObjectSlot(end.base),
        );
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::ReadData(
            this,
            FullMaybeObjectSlot::new_FullObjectSlot(start.base),
            FullMaybeObjectSlot::new_FullObjectSlot(end.base),
        );
    }
}

impl Deserializer_Isolate {
    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        let _cmp = CmpEQImpl_u8_u8(
            Deserializer_Isolate_Synchronize_expected,
            SnapshotByteSource::Get(&raw mut (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == source_.Get()");
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            let mut name = std::ptr::null::<i8>();
            match tag {
                VisitorSynchronization::kBootstrapper => {
                    name = c"(Bootstrapper)".as_ptr();
                }
                VisitorSynchronization::kBuiltins => {
                    name = c"(Builtins)".as_ptr();
                }
                VisitorSynchronization::kClientHeap => {
                    name = c"(Client heap)".as_ptr();
                }
                VisitorSynchronization::kCodeFlusher => {
                    name = c"(Code flusher)".as_ptr();
                }
                VisitorSynchronization::kCompilationCache => {
                    name = c"(Compilation cache)".as_ptr();
                }
                VisitorSynchronization::kDebug => {
                    name = c"(Debugger)".as_ptr();
                }
                VisitorSynchronization::kExtensions => {
                    name = c"(Extensions)".as_ptr();
                }
                VisitorSynchronization::kEternalHandles => {
                    name = c"(Eternal handles)".as_ptr();
                }
                VisitorSynchronization::kExternalStringsTable => {
                    name = c"(External strings)".as_ptr();
                }
                VisitorSynchronization::kGlobalHandles => {
                    name = c"(Global handles)".as_ptr();
                }
                VisitorSynchronization::kHandleScope => {
                    name = c"(Handle scope)".as_ptr();
                }
                VisitorSynchronization::kIdentityMap => {
                    name = c"(Identity map)".as_ptr();
                }
                VisitorSynchronization::kMicroTasks => {
                    name = c"(Micro tasks)".as_ptr();
                }
                VisitorSynchronization::kReadOnlyRootList => {
                    name = c"(Read-only roots)".as_ptr();
                }
                VisitorSynchronization::kRelocatable => {
                    name = c"(Relocatable)".as_ptr();
                }
                VisitorSynchronization::kRetainMaps => {
                    name = c"(Retain maps)".as_ptr();
                }
                VisitorSynchronization::kSharedHeapObjectCache => {
                    name = c"(Shareable object cache)".as_ptr();
                }
                VisitorSynchronization::kSmiRootList => {
                    name = c"(Smi roots)".as_ptr();
                }
                VisitorSynchronization::kStackRoots => {
                    name = c"(Stack roots)".as_ptr();
                }
                VisitorSynchronization::kStartupObjectCache => {
                    name = c"(Startup object cache)".as_ptr();
                }
                VisitorSynchronization::kStringTable => {
                    name = c"(Internalized strings)".as_ptr();
                }
                VisitorSynchronization::kStrongRootList => {
                    name = c"(Strong root list)".as_ptr();
                }
                VisitorSynchronization::kStrongRoots => {
                    name = c"(Strong roots)".as_ptr();
                }
                VisitorSynchronization::kThreadManager => {
                    name = c"(Thread manager)".as_ptr();
                }
                VisitorSynchronization::kTracedHandles => {
                    name = c"(Traced handles)".as_ptr();
                }
                VisitorSynchronization::kWeakRoots => {
                    name = c"(Weak roots)".as_ptr();
                }
                VisitorSynchronization::kWriteBarrier => {
                    name = c"(Write barrier)".as_ptr();
                }
                _ => {
                    name = c"(!unknown!)".as_ptr();
                }
            }
            PrintF(c"Synchronize %d %s\n".as_ptr(), rt::va!(tag as i32, name));
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn Synchronize(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        let _cmp = CmpEQImpl_u8_u8(
            Deserializer_LocalIsolate_Synchronize_expected,
            SnapshotByteSource::Get(&raw mut (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == source_.Get()");
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            let mut name = std::ptr::null::<i8>();
            match tag {
                VisitorSynchronization::kBootstrapper => {
                    name = c"(Bootstrapper)".as_ptr();
                }
                VisitorSynchronization::kBuiltins => {
                    name = c"(Builtins)".as_ptr();
                }
                VisitorSynchronization::kClientHeap => {
                    name = c"(Client heap)".as_ptr();
                }
                VisitorSynchronization::kCodeFlusher => {
                    name = c"(Code flusher)".as_ptr();
                }
                VisitorSynchronization::kCompilationCache => {
                    name = c"(Compilation cache)".as_ptr();
                }
                VisitorSynchronization::kDebug => {
                    name = c"(Debugger)".as_ptr();
                }
                VisitorSynchronization::kExtensions => {
                    name = c"(Extensions)".as_ptr();
                }
                VisitorSynchronization::kEternalHandles => {
                    name = c"(Eternal handles)".as_ptr();
                }
                VisitorSynchronization::kExternalStringsTable => {
                    name = c"(External strings)".as_ptr();
                }
                VisitorSynchronization::kGlobalHandles => {
                    name = c"(Global handles)".as_ptr();
                }
                VisitorSynchronization::kHandleScope => {
                    name = c"(Handle scope)".as_ptr();
                }
                VisitorSynchronization::kIdentityMap => {
                    name = c"(Identity map)".as_ptr();
                }
                VisitorSynchronization::kMicroTasks => {
                    name = c"(Micro tasks)".as_ptr();
                }
                VisitorSynchronization::kReadOnlyRootList => {
                    name = c"(Read-only roots)".as_ptr();
                }
                VisitorSynchronization::kRelocatable => {
                    name = c"(Relocatable)".as_ptr();
                }
                VisitorSynchronization::kRetainMaps => {
                    name = c"(Retain maps)".as_ptr();
                }
                VisitorSynchronization::kSharedHeapObjectCache => {
                    name = c"(Shareable object cache)".as_ptr();
                }
                VisitorSynchronization::kSmiRootList => {
                    name = c"(Smi roots)".as_ptr();
                }
                VisitorSynchronization::kStackRoots => {
                    name = c"(Stack roots)".as_ptr();
                }
                VisitorSynchronization::kStartupObjectCache => {
                    name = c"(Startup object cache)".as_ptr();
                }
                VisitorSynchronization::kStringTable => {
                    name = c"(Internalized strings)".as_ptr();
                }
                VisitorSynchronization::kStrongRootList => {
                    name = c"(Strong root list)".as_ptr();
                }
                VisitorSynchronization::kStrongRoots => {
                    name = c"(Strong roots)".as_ptr();
                }
                VisitorSynchronization::kThreadManager => {
                    name = c"(Thread manager)".as_ptr();
                }
                VisitorSynchronization::kTracedHandles => {
                    name = c"(Traced handles)".as_ptr();
                }
                VisitorSynchronization::kWeakRoots => {
                    name = c"(Weak roots)".as_ptr();
                }
                VisitorSynchronization::kWriteBarrier => {
                    name = c"(Write barrier)".as_ptr();
                }
                _ => {
                    name = c"(!unknown!)".as_ptr();
                }
            }
            PrintF(c"Synchronize %d %s\n".as_ptr(), rt::va!(tag as i32, name));
        }
    }
}

pub const Deserializer_Isolate_Synchronize_expected: u8 = SerializerDeserializer::kSynchronize;

pub const Deserializer_LocalIsolate_Synchronize_expected: u8 = SerializerDeserializer::kSynchronize;

impl Deserializer_Isolate {
    pub unsafe fn DeserializeDeferredObjects(this: *mut Self) {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Deferred objects\n".as_ptr(), rt::va!());
        }
        let mut code = SnapshotByteSource::Get(&raw mut (*this).source_);
        while code as i32 != SerializerDeserializer::kSynchronize as i32 {
            let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(code);
            Self::ReadObject_SnapshotSpace(this, space);
            code = SnapshotByteSource::Get(&raw mut (*this).source_);
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn DeserializeDeferredObjects(this: *mut Self) {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Deferred objects\n".as_ptr(), rt::va!());
        }
        let mut code = SnapshotByteSource::Get(&raw mut (*this).source_);
        while code as i32 != SerializerDeserializer::kSynchronize as i32 {
            let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(code);
            Self::ReadObject_SnapshotSpace(this, space);
            code = SnapshotByteSource::Get(&raw mut (*this).source_);
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn DeserializeFixedTrustedSection(this: *mut Self) {
        // The trusted section starts with the external references that the untrusted
        // section refers to by index.
        let mut table = SnapshotByteSource::new((*this).trusted_payload_);
        let count = SnapshotByteSource::GetUint30(&raw mut table);
        Vector_const_u8::op_add_assign(
            &raw mut (*this).trusted_payload_,
            SnapshotByteSource::position(&raw const table),
        );
        let entries =
            span_887b::new_6760((*this).trusted_payload_.begin() as *const DiscriminatedUnion_f0d8, count as usize);
        Vector_const_u8::op_add_assign(&raw mut (*this).trusted_payload_, entries.size_bytes());
        vector_1b58::assign_2ece(&raw mut (*this).external_references_, entries.begin(), entries.end());
        vector_JSDispatchHandle::resize(
            &raw mut (*this).trusted_dispatch_handles_,
            count as usize,
            kNullJSDispatchHandle_.p(),
        );
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn DeserializeFixedTrustedSection(this: *mut Self) {
        // The trusted section starts with the external references that the untrusted
        // section refers to by index.
        let mut table = SnapshotByteSource::new((*this).trusted_payload_);
        let count = SnapshotByteSource::GetUint30(&raw mut table);
        Vector_const_u8::op_add_assign(
            &raw mut (*this).trusted_payload_,
            SnapshotByteSource::position(&raw const table),
        );
        let entries =
            span_887b::new_6760((*this).trusted_payload_.begin() as *const DiscriminatedUnion_f0d8, count as usize);
        Vector_const_u8::op_add_assign(&raw mut (*this).trusted_payload_, entries.size_bytes());
        vector_1b58::assign_2ece(&raw mut (*this).external_references_, entries.begin(), entries.end());
        vector_JSDispatchHandle::resize(
            &raw mut (*this).trusted_dispatch_handles_,
            count as usize,
            kNullJSDispatchHandle_.p(),
        );
    }
}

impl Deserializer_Isolate {
    pub unsafe fn DeserializeUntrustedSection(this: *mut Self) -> DirectHandle_HeapObject {
        Self::DeserializeFixedTrustedSection(this);
        let result = Self::ReadObject(this);
        Self::DeserializeDeferredObjects(this);
        result
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn DeserializeUntrustedSection(this: *mut Self) -> DirectHandle_HeapObject {
        Self::DeserializeFixedTrustedSection(this);
        let result = Self::ReadObject(this);
        Self::DeserializeDeferredObjects(this);
        result
    }
}

impl Deserializer_Isolate {
    pub unsafe fn DeserializeTrustedSection(this: *mut Self) {
        while SnapshotByteSource::Peek(&raw const (*this).source_) as i32 != SerializerDeserializer::kSynchronize as i32
        {
            Self::ReadObject(this);
            Self::DeserializeDeferredObjects(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::Reset(&raw mut (*this).source_, (*this).trusted_payload_);
        (*this).section_ = deserializer_isolate_section::kTrusted;
        {
            rt::temp!(t_2, vector_Handle_HeapObject);
            rt::temp!(t_1, vector_Handle_HeapObject);
            exchange_6b8a(t_1.p(), &raw mut (*this).back_refs_, {
                *t_2.p() = vector_Handle_HeapObject::new();
                t_2.live()
            });
            vector_Handle_HeapObject::op_assign(&raw mut (*this).untrusted_back_refs_, t_1.live())
        };
        (*this).num_fixed_back_refs_ = 0;
        let mut trusted_exports = DirectHandleVector_HeapObject::new_Isolate(Self::isolate(this));
        let _trusted_exports = rt::guard(&raw mut trusted_exports);
        while SnapshotByteSource::Peek(&raw const (*this).source_) as i32 != SerializerDeserializer::kSynchronize as i32
        {
            DirectHandleVector_HeapObject::push_back(&raw mut trusted_exports, Self::ReadObject(this));
        }
        let mut begin_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::begin(&raw mut (*this).trusted_export_refs_);
        let end_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::end(&raw mut (*this).trusted_export_refs_);
        while !op_eq___wrap_iter_c710_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_u32_UnresolvedForwardRef_55b09 = begin_1.op_deref();
            let index: *const u32 =
                __Cr_get_0_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_a0f38(parts);
            let ref_: *const Deserializer_Isolate_UnresolvedForwardRef =
                __Cr_get_1_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_f5a06(parts);
            Self::WriteHeapPointer_SlotAccessorForHeapObject(
                this,
                SlotAccessorForHeapObject::ForSlotOffset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector_HeapObject::op_index(&raw mut trusted_exports, *index as usize)).op_deref(),
                (*ref_).descr,
                UPDATE_WRITE_BARRIER,
            );
            __wrap_iter_c710::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn DeserializeTrustedSection(this: *mut Self) {
        while SnapshotByteSource::Peek(&raw const (*this).source_) as i32 != SerializerDeserializer::kSynchronize as i32
        {
            Self::ReadObject(this);
            Self::DeserializeDeferredObjects(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::Reset(&raw mut (*this).source_, (*this).trusted_payload_);
        (*this).section_ = deserializer_local_isolate_section::kTrusted;
        {
            rt::temp!(t_2, vector_Handle_HeapObject);
            rt::temp!(t_1, vector_Handle_HeapObject);
            exchange_6b8a(t_1.p(), &raw mut (*this).back_refs_, {
                *t_2.p() = vector_Handle_HeapObject::new();
                t_2.live()
            });
            vector_Handle_HeapObject::op_assign(&raw mut (*this).untrusted_back_refs_, t_1.live())
        };
        (*this).num_fixed_back_refs_ = 0;
        let mut trusted_exports = DirectHandleVector_HeapObject::new_LocalIsolate(Self::isolate(this));
        let _trusted_exports = rt::guard(&raw mut trusted_exports);
        while SnapshotByteSource::Peek(&raw const (*this).source_) as i32 != SerializerDeserializer::kSynchronize as i32
        {
            DirectHandleVector_HeapObject::push_back(&raw mut trusted_exports, Self::ReadObject(this));
        }
        let mut begin_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::begin(&raw mut (*this).trusted_export_refs_);
        let end_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::end(&raw mut (*this).trusted_export_refs_);
        while !op_eq___wrap_iter_9327_ref(begin_1, end_1) {
            let parts: *const __Cr_pair_u32_UnresolvedForwardRef_a616e = begin_1.op_deref();
            let index: *const u32 =
                __Cr_get_0_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_d82fd(parts);
            let ref_: *const Deserializer_LocalIsolate_UnresolvedForwardRef =
                __Cr_get_1_u32_UnresolvedForwardRef_pair_u32_UnresolvedForwardRef_ref_604_5daa0(parts);
            Self::WriteHeapPointer_SlotAccessorForHeapObject(
                this,
                SlotAccessorForHeapObject::ForSlotOffset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector_HeapObject::op_index(&raw mut trusted_exports, *index as usize)).op_deref(),
                (*ref_).descr,
                UPDATE_WRITE_BARRIER,
            );
            __wrap_iter_9327::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn LogNewMapEvents(this: *mut Self) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        let mut begin_1 = DirectHandleVector_Map::begin(&raw mut (*this).new_maps_);
        let end_1 = DirectHandleVector_Map::end(&raw mut (*this).new_maps_);
        while !WrappedIterator_c5c2::op_eq_4c91(&raw const begin_1, &raw const end_1) {
            let map = *begin_1.op_deref();
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapCreate(Isolate::v8_file_logger(Self::isolate(this)), map.op_deref());
            }
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapDetails(Isolate::v8_file_logger(Self::isolate(this)), map.op_deref());
            }
            WrappedIterator_c5c2::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn LogNewMapEvents(this: *mut Self) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        let mut begin_1 = DirectHandleVector_Map::begin(&raw mut (*this).new_maps_);
        let end_1 = DirectHandleVector_Map::end(&raw mut (*this).new_maps_);
        while !WrappedIterator_c5c2::op_eq_4c91(&raw const begin_1, &raw const end_1) {
            let map = *begin_1.op_deref();
            if (*v8_flags.p()).log.to_bool() {
                LocalLogger::MapCreate(LocalIsolate::v8_file_logger(Self::isolate(this)), map.op_deref());
            }
            if (*v8_flags.p()).log.to_bool() {
                LocalLogger::MapDetails(LocalIsolate::v8_file_logger(Self::isolate(this)), map.op_deref());
            }
            WrappedIterator_c5c2::op_inc(&raw mut begin_1);
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn LogScriptEvents(this: *mut Self, script: Tagged_Script) {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::ScriptEvent(
                Isolate::v8_file_logger(Self::isolate(this)),
                script_event_type::kDeserialize,
                Script::id(script.op_arrow()),
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::ScriptDetails(Isolate::v8_file_logger(Self::isolate(this)), script);
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn LogScriptEvents(this: *mut Self, script: Tagged_Script) {
        if (*v8_flags.p()).log.to_bool() {
            LocalLogger::ScriptEvent(
                LocalIsolate::v8_file_logger(Self::isolate(this)),
                script_event_type::kDeserialize,
                Script::id(script.op_arrow()),
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            LocalLogger::ScriptDetails(LocalIsolate::v8_file_logger(Self::isolate(this)), script);
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn PostProcessExposedTrustedObjects(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            Isolate::allocator(Self::isolate(this)),
            c"PostProcessExposedTrustedObjects".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let range_1 = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range_1.begin(), range_1.end()) {
            if Is_BytecodeArray_6959(obj.op_deref()) {
                let bytecode = TrustedCast_BytecodeArray_223b(obj, SourceLocation::CurrentIfDebug());
                BytecodeVerifier::Verify(
                    IsolateForSandbox::new_Isolate(Self::isolate(this)),
                    indirect_handle_BytecodeArray(bytecode, Self::isolate(this)),
                    &raw mut zone,
                );
            } else {
                ExposedTrustedObject::Publish(obj.op_arrow().op_arrow().op_arrow(), Self::isolate(this));
            }
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn PostProcessExposedTrustedObjects(this: *mut Self) {
        let mut zone = rt::room!(Zone);
        Zone::ctor(
            &raw mut zone,
            LocalIsolate::allocator(Self::isolate(this)),
            c"PostProcessExposedTrustedObjects".as_ptr(),
        );
        let _zone = rt::guard(&raw mut zone);
        let range_1 = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range_1.begin(), range_1.end()) {
            if Is_BytecodeArray_6959(obj.op_deref()) {
                let bytecode = TrustedCast_BytecodeArray_223b(obj, SourceLocation::CurrentIfDebug());
                BytecodeVerifier::Verify(
                    IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                    indirect_handle_BytecodeArray_LocalIsolate_ptr(bytecode, Self::isolate(this)),
                    &raw mut zone,
                );
            } else {
                ExposedTrustedObject::Publish_IsolateForSandbox(
                    obj.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                );
            }
        }
    }
}

pub unsafe fn ComputeRawHashField_Isolate(isolate: *mut Isolate, string: Tagged_String_) -> u32 {
    // Make sure raw_hash_field() is computed.
    Name::EnsureHash_SharedStringAccessGuardIfNeeded_ref(
        string.op_arrow() as *mut Name,
        &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
    );
    Name::raw_hash_field(string.op_arrow() as *const Name)
}

pub unsafe fn ComputeRawHashField_LocalIsolate(isolate: *mut LocalIsolate, string: Tagged_String_) -> u32 {
    // Make sure raw_hash_field() is computed.
    {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        Name::EnsureHash_SharedStringAccessGuardIfNeeded_ref(string.op_arrow() as *mut Name, {
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_1.p(), isolate);
            t_1.live()
        })
    };
    Name::raw_hash_field(string.op_arrow() as *const Name)
}

impl StringTableInsertionKey {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle_InternalizedString,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            ComputeRawHashField_Isolate(isolate, Tagged_String_::new_InternalizedString(string.op_deref())),
            String_::length(string.op_arrow().op_arrow().op_arrow() as *const String_),
        );
        (*this).base.vptr = &raw const StringTableInsertionKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
    }

    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        string: DirectHandle_InternalizedString,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            ComputeRawHashField_LocalIsolate(isolate, Tagged_String_::new_InternalizedString(string.op_deref())),
            String_::length(string.op_arrow().op_arrow().op_arrow() as *const String_),
        );
        (*this).base.vptr = &raw const StringTableInsertionKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
    }

    pub unsafe fn IsMatch_Isolate(this: *mut Self, isolate: *mut Isolate, string: Tagged_String_) -> bool {
        // We want to compare the content of two strings here.
        String_::SlowEquals_SharedStringAccessGuardIfNeeded_ref(
            (*this).string_.op_arrow().op_arrow().op_arrow() as *const String_,
            string,
            &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
        )
    }

    pub unsafe fn IsMatch_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, string: Tagged_String_) -> bool {
        // We want to compare the content of two strings here.
        {
            rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
            String_::SlowEquals_SharedStringAccessGuardIfNeeded_ref(
                (*this).string_.op_arrow().op_arrow().op_arrow() as *const String_,
                string,
                {
                    SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_1.p(), isolate);
                    t_1.live()
                },
            )
        }
    }
}

pub unsafe fn NoExternalReferencesCallback() { rt::fatal!(V8_Fatal, c"No external references provided via API") }

pub unsafe fn PostProcessExternalString(string: Tagged_ExternalString, isolate: *mut Isolate) {
    ExternalString::InitResourceDataAfterDeserialization(string.op_arrow(), isolate);
    Heap::RegisterExternalString(Isolate::heap(isolate), Tagged_String_::new_ExternalString(string));
}

impl Deserializer_Isolate {
    // Should be called only on the main thread (not thread safe).
    pub unsafe fn PostProcessNewJSReceiver(
        this: *mut Self,
        map: Tagged_Map,
        obj: DirectHandle_JSReceiver,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        if IsJSDataView_InstanceType(instance_type) || IsJSRabGsabDataView_InstanceType(instance_type) {
            let data_view = Cast_1c5c(obj.op_deref(), SourceLocation::CurrentIfDebug());
            let buffer = Cast_JSArrayBuffer_6400(
                JSArrayBufferView::buffer(data_view.op_arrow() as *const JSArrayBufferView),
                SourceLocation::CurrentIfDebug(),
            );
            if JSArrayBuffer::was_detached(buffer.op_arrow()) {
                // Directly set the data pointer to point to the EmptyBackingStoreBuffer.
                // Otherwise, we might end up setting it to EmptyBackingStoreBuffer() +
                // byte_offset() which would result in an invalid pointer.
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.op_arrow(),
                    Self::main_thread_isolate(this),
                    EmptyBackingStoreBuffer(),
                );
            } else {
                let backing_store = JSArrayBuffer::backing_store(buffer.op_arrow());
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.op_arrow(),
                    Self::main_thread_isolate(this),
                    (backing_store as *mut u8)
                        .add(JSArrayBufferView::byte_offset(data_view.op_arrow() as *const JSArrayBufferView))
                        as *mut rt::c_void,
                );
            }
        } else if IsJSTypedArray_InstanceType(instance_type) {
            let typed_array = Cast_JSTypedArray_JSReceiver_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug());
            let store_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
            // Note: ByteArray objects must not be deferred s.t. they are
            // available here for is_on_heap(). See also: CanBeDeferred.
            // Fixup typed array pointers.
            if JSTypedArray::is_on_heap(typed_array.op_arrow()) {
                JSTypedArray::InitOnHeapDataPtrAfterDeserialization(
                    typed_array.op_arrow(),
                    Self::main_thread_isolate(this),
                );
            } else {
                let mut bs = Self::backing_store(this, store_index as usize);
                let _bs = rt::guard(&raw mut bs);
                if bs.to_bool() && !BackingStore::buffer_start(bs.op_arrow()).is_null() {
                    JSTypedArray::SetOffHeapDataPtr(
                        typed_array.op_arrow(),
                        Self::main_thread_isolate(this),
                        BackingStore::buffer_start(bs.op_arrow()),
                        JSArrayBufferView::byte_offset(typed_array.op_arrow() as *const JSArrayBufferView),
                    );
                } else {
                    // Directly set the data pointer to point to the
                    // EmptyBackingStoreBuffer. Otherwise, we might end up setting it to
                    // EmptyBackingStoreBuffer() + byte_offset() which would result in an
                    // invalid pointer.
                    JSTypedArray::SetOffHeapDataPtr(
                        typed_array.op_arrow(),
                        Self::main_thread_isolate(this),
                        EmptyBackingStoreBuffer(),
                        0,
                    );
                }
            }
        } else if IsJSArrayBuffer_InstanceType(instance_type) {
            let buffer = Cast_JSArrayBuffer_JSReceiver_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug());
            let store_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
            JSArrayBuffer::init_extension(buffer.op_arrow());
            if store_index == SerializerDeserializer::kEmptyBackingStoreRefSentinel {
                JSArrayBuffer::set_backing_store(
                    buffer.op_arrow(),
                    Self::main_thread_isolate(this),
                    EmptyBackingStoreBuffer(),
                );
            } else {
                let mut bs = Self::backing_store(this, store_index as usize);
                let _bs_2 = rt::guard(&raw mut bs);
                let shared: SharedFlag = if bs.to_bool() {
                    BackingStore::is_shared(bs.op_arrow())
                } else {
                    SharedFlag::base_new_bool_ref_758fd(false)
                };
                let resizable: ResizableFlag = if bs.to_bool() {
                    BackingStore::is_resizable_by_js(bs.op_arrow())
                } else {
                    ResizableFlag::new(false)
                };
                JSArrayBuffer::Setup(
                    buffer.op_arrow(),
                    shared,
                    resizable,
                    __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(bs),
                    Self::main_thread_isolate(this),
                    JSArrayBuffer::views(buffer.op_arrow()),
                );
            }
        } else if IsJSDate_InstanceType(instance_type) {
            JSDate::UpdateFieldsAfterDeserialization(
                Cast_JSDate_JSReceiver_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                Self::main_thread_isolate(this),
            );
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn PostProcessNewJSReceiver(
        this: *mut Self,
        map: Tagged_Map,
        obj: DirectHandle_JSReceiver,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Deserializer_Isolate {
    pub unsafe fn PostProcessNewObject(
        this: *mut Self,
        map: DirectHandle_Map,
        mut obj: Handle_HeapObject,
        space: SnapshotSpace,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let raw_map: Tagged_Map = map.op_deref();
        let instance_type = Map::instance_type(raw_map.op_arrow());
        let raw_obj: Tagged_HeapObject = obj.op_deref();
        if Self::should_rehash(this) {
            if IsString_InstanceType(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = Cast_String__HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
                Name::set_raw_hash_field(string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if space == snapshot_space::kReadOnlyHeap {
                    Self::PushObjectToRehash(this, DirectHandle_HeapObject::new_HeapObject(obj));
                }
            } else if HeapObject::NeedsRehashing_InstanceType(raw_obj.op_arrow(), instance_type) {
                Self::PushObjectToRehash(this, DirectHandle_HeapObject::new_HeapObject(obj));
            }
            if Self::deserializing_user_code(this) {
                if IsInternalizedString_InstanceType(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = DirectHandle_InternalizedString::new_InternalizedString(Cast_5df1(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ));
                    let mut key = rt::room!(StringTableInsertionKey);
                    StringTableInsertionKey::ctor(
                        &raw mut key,
                        Self::isolate(this),
                        string,
                        deserializing_user_code_option::kIsDeserializingUserCode,
                    );
                    let result: Tagged_InternalizedString = StringTable::LookupKey_StringTableInsertionKey_Isolate(
                        Isolate::string_table(Self::isolate(this)),
                        Self::isolate(this),
                        &raw mut key,
                    )
                    .op_deref();
                    if result.base.base.op_ne_1_usize(raw_obj.base) {
                        String_::MakeThin_Isolate(
                            Cast_String__HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                            Self::isolate(this),
                            result,
                        );
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        Handle_HeapObject::PatchValue(&raw mut obj, result.base);
                    }
                    return;
                } else if IsScript_InstanceType(instance_type) {
                    DirectHandleVector_Script::push_back(
                        &raw mut (*this).new_scripts_,
                        DirectHandle_Script::new_Script(Cast_Script_HeapObject_Handle(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        )),
                    );
                }
            }
        }
        if IsInstructionStream_InstanceType(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if Self::deserializing_user_code(this) {
                DirectHandleVector_InstructionStream::push_back(
                    &raw mut (*this).new_instruction_stream_objects_,
                    DirectHandle_InstructionStream::new_InstructionStream(TrustedCast_83af(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            }
        } else if IsCode_InstanceType(instance_type) {
            let code = TrustedCast_Code_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
            if !Code::has_instruction_stream(code.op_arrow()) {
                Code::SetInstructionStartForOffHeapBuiltin(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                    EmbeddedData::InstructionStartOf(
                        &EmbeddedData::FromBlob_Isolate_ptr(Self::main_thread_isolate(this)),
                        Code::builtin_id(code.op_arrow()),
                    ),
                );
            } else {
                Code::UpdateInstructionStart(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                    Code::instruction_stream(code.op_arrow()),
                );
            }
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let sfi = Cast_d483(raw_obj, SourceLocation::CurrentIfDebug());
            // Reset the id to avoid collisions - it must be unique in this isolate.
            SharedFunctionInfo::set_unique_id(
                sfi.op_arrow(),
                Isolate::GetAndIncNextUniqueSfiId(Self::isolate(this)) as i32,
            );
        } else if IsMap_InstanceType(instance_type) {
            if (*v8_flags.p()).log_maps.to_bool() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                DirectHandleVector_Map::push_back(
                    &raw mut (*this).new_maps_,
                    DirectHandle_Map::new_Map(Cast_Map_HeapObject_Handle(obj, SourceLocation::CurrentIfDebug())),
                );
            }
        } else if IsAccessorInfo_InstanceType(instance_type) {
            DirectHandleVector_AccessorInfo::push_back(
                &raw mut (*this).accessor_infos_,
                DirectHandle_AccessorInfo::new_AccessorInfo(Cast_AccessorInfo_HeapObject_Handle(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsInterceptorInfo_InstanceType(instance_type) {
            DirectHandleVector_InterceptorInfo::push_back(
                &raw mut (*this).interceptor_infos_,
                DirectHandle_InterceptorInfo::new_InterceptorInfo(Cast_InterceptorInfo_74f1(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            DirectHandleVector_FunctionTemplateInfo::push_back(
                &raw mut (*this).function_template_infos_,
                DirectHandle_FunctionTemplateInfo::new_FunctionTemplateInfo(Cast_288c(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsExternalString_InstanceType(instance_type) {
            PostProcessExternalString(
                Cast_ExternalString_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug()),
                Self::main_thread_isolate(this),
            );
        } else if IsJSReceiver_InstanceType(instance_type) {
            // PostProcessNewJSReceiver may trigger GC.
            Self::PostProcessNewJSReceiver(
                this,
                raw_map,
                DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
                instance_type,
                space,
            );
            return;
        } else if IsNativeContext_InstanceType(instance_type) {
            let context = Cast_NativeContext_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
            NativeContext::init_microtask_queue(
                context.op_arrow(),
                IsolateForPointerCompression::new_Isolate(Self::main_thread_isolate(this)),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
            Heap::AddToWeakNativeContextList(
                Isolate::heap(Self::main_thread_isolate(this)),
                Tagged_Context::new_NativeContext(context),
            );
        } else if IsScript_InstanceType(instance_type) {
            Self::LogScriptEvents(
                this,
                Cast_Script_HeapObject_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()),
            );
        }
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn PostProcessNewObject(
        this: *mut Self,
        map: DirectHandle_Map,
        mut obj: Handle_HeapObject,
        space: SnapshotSpace,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let raw_map: Tagged_Map = map.op_deref();
        let instance_type = Map::instance_type(raw_map.op_arrow());
        let raw_obj: Tagged_HeapObject = obj.op_deref();
        if Self::should_rehash(this) {
            if IsString_InstanceType(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = Cast_String__HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
                Name::set_raw_hash_field(string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if space == snapshot_space::kReadOnlyHeap {
                    Self::PushObjectToRehash(this, DirectHandle_HeapObject::new_HeapObject(obj));
                }
            } else if HeapObject::NeedsRehashing_InstanceType(raw_obj.op_arrow(), instance_type) {
                Self::PushObjectToRehash(this, DirectHandle_HeapObject::new_HeapObject(obj));
            }
            if Self::deserializing_user_code(this) {
                if IsInternalizedString_InstanceType(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = DirectHandle_InternalizedString::new_InternalizedString(Cast_5df1(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ));
                    let mut key = rt::room!(StringTableInsertionKey);
                    StringTableInsertionKey::ctor_LocalIsolate_ptr(
                        &raw mut key,
                        Self::isolate(this),
                        string,
                        deserializing_user_code_option::kIsDeserializingUserCode,
                    );
                    let result: Tagged_InternalizedString = StringTable::LookupKey_c205(
                        LocalIsolate::string_table(Self::isolate(this)),
                        Self::isolate(this),
                        &raw mut key,
                    )
                    .op_deref();
                    if result.base.base.op_ne_1_usize(raw_obj.base) {
                        String_::MakeThin_LocalIsolate(
                            Cast_String__HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                            Self::isolate(this),
                            result,
                        );
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        Handle_HeapObject::PatchValue(&raw mut obj, result.base);
                    }
                    return;
                } else if IsScript_InstanceType(instance_type) {
                    DirectHandleVector_Script::push_back(
                        &raw mut (*this).new_scripts_,
                        DirectHandle_Script::new_Script(Cast_Script_HeapObject_Handle(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        )),
                    );
                }
            }
        }
        if IsInstructionStream_InstanceType(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if Self::deserializing_user_code(this) {
                DirectHandleVector_InstructionStream::push_back(
                    &raw mut (*this).new_instruction_stream_objects_,
                    DirectHandle_InstructionStream::new_InstructionStream(TrustedCast_83af(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    )),
                );
            }
        } else if IsCode_InstanceType(instance_type) {
            let code = TrustedCast_Code_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
            if !Code::has_instruction_stream(code.op_arrow()) {
                Code::SetInstructionStartForOffHeapBuiltin(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                    EmbeddedData::InstructionStartOf(
                        &EmbeddedData::FromBlob_Isolate_ptr(Self::main_thread_isolate(this)),
                        Code::builtin_id(code.op_arrow()),
                    ),
                );
            } else {
                Code::UpdateInstructionStart(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::main_thread_isolate(this)),
                    Code::instruction_stream(code.op_arrow()),
                );
            }
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let sfi = Cast_d483(raw_obj, SourceLocation::CurrentIfDebug());
            // Reset the id to avoid collisions - it must be unique in this isolate.
            SharedFunctionInfo::set_unique_id(
                sfi.op_arrow(),
                LocalIsolate::GetAndIncNextUniqueSfiId(Self::isolate(this)) as i32,
            );
        } else if IsMap_InstanceType(instance_type) {
            if (*v8_flags.p()).log_maps.to_bool() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                DirectHandleVector_Map::push_back(
                    &raw mut (*this).new_maps_,
                    DirectHandle_Map::new_Map(Cast_Map_HeapObject_Handle(obj, SourceLocation::CurrentIfDebug())),
                );
            }
        } else if IsAccessorInfo_InstanceType(instance_type) {
            DirectHandleVector_AccessorInfo::push_back(
                &raw mut (*this).accessor_infos_,
                DirectHandle_AccessorInfo::new_AccessorInfo(Cast_AccessorInfo_HeapObject_Handle(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsInterceptorInfo_InstanceType(instance_type) {
            DirectHandleVector_InterceptorInfo::push_back(
                &raw mut (*this).interceptor_infos_,
                DirectHandle_InterceptorInfo::new_InterceptorInfo(Cast_InterceptorInfo_74f1(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            DirectHandleVector_FunctionTemplateInfo::push_back(
                &raw mut (*this).function_template_infos_,
                DirectHandle_FunctionTemplateInfo::new_FunctionTemplateInfo(Cast_288c(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if IsExternalString_InstanceType(instance_type) {
            PostProcessExternalString(
                Cast_ExternalString_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug()),
                Self::main_thread_isolate(this),
            );
        } else if IsJSReceiver_InstanceType(instance_type) {
            // PostProcessNewJSReceiver may trigger GC.
            Self::PostProcessNewJSReceiver(
                this,
                raw_map,
                DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )),
                instance_type,
                space,
            );
            return;
        } else if IsNativeContext_InstanceType(instance_type) {
            let context = Cast_NativeContext_HeapObject_Tagged(raw_obj, SourceLocation::CurrentIfDebug());
            NativeContext::init_microtask_queue(
                context.op_arrow(),
                IsolateForPointerCompression::new_Isolate(Self::main_thread_isolate(this)),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
            Heap::AddToWeakNativeContextList(
                Isolate::heap(Self::main_thread_isolate(this)),
                Tagged_Context::new_NativeContext(context),
            );
        } else if IsScript_InstanceType(instance_type) {
            Self::LogScriptEvents(
                this,
                Cast_Script_HeapObject_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()),
            );
        }
    }
}

impl Deserializer_Isolate {
    pub unsafe fn GetAndResetNextReferenceDescriptor(this: *mut Self) -> Deserializer_Isolate_ReferenceDescriptor {
        let mut desc = rt::room!(Deserializer_Isolate_ReferenceDescriptor);
        desc.type_ = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        desc.is_trusted_pointer = (*this).next_reference_is_trusted_pointer_;
        (*this).next_reference_is_trusted_pointer_ = false;
        desc.is_protected_pointer = (*this).next_reference_is_protected_pointer;
        (*this).next_reference_is_protected_pointer = false;
        desc
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn GetAndResetNextReferenceDescriptor(this: *mut Self) -> Deserializer_LocalIsolate_ReferenceDescriptor {
        let mut desc = rt::room!(Deserializer_LocalIsolate_ReferenceDescriptor);
        desc.type_ = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        desc.is_trusted_pointer = (*this).next_reference_is_trusted_pointer_;
        (*this).next_reference_is_trusted_pointer_ = false;
        desc.is_protected_pointer = (*this).next_reference_is_protected_pointer;
        (*this).next_reference_is_protected_pointer = false;
        desc
    }
}

impl Deserializer_Isolate {
    pub unsafe fn GetBackReferencedObject(this: *mut Self) -> Handle_HeapObject {
        Self::GetBackReferencedObject_u32(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_))
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn GetBackReferencedObject(this: *mut Self) -> Handle_HeapObject {
        Self::GetBackReferencedObject_u32(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_))
    }
}

impl Deserializer_Isolate {
    pub unsafe fn GetBackReferencedObject_u32(this: *mut Self, index: u32) -> Handle_HeapObject {
        let obj = *vector_Handle_HeapObject::op_index(&raw mut (*this).back_refs_, index as usize);
        obj
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn GetBackReferencedObject_u32(this: *mut Self, index: u32) -> Handle_HeapObject {
        let obj = *vector_Handle_HeapObject::op_index(&raw mut (*this).back_refs_, index as usize);
        obj
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadObject(this: *mut Self) -> DirectHandle_HeapObject {
        let mut ret_ = DirectHandle_HeapObject::new();
        let _cmp = CmpEQImpl_i32_i32(
            Self::ReadSingleBytecodeData_SlotAccessorForHandle_Isolate(
                this,
                SnapshotByteSource::Get(&raw mut (*this).source_),
                SlotAccessorForHandle_Isolate::new(&raw mut ret_, Self::isolate(this)),
            ),
            1,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"ReadSingleBytecodeData( source_.Get(), SlotAccessorForHandle<IsolateT>(&ret, isolate())) == 1"
        );
        ret_
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadObject(this: *mut Self) -> DirectHandle_HeapObject {
        let mut ret_ = DirectHandle_HeapObject::new();
        let _cmp = CmpEQImpl_i32_i32(
            Self::ReadSingleBytecodeData_7655(
                this,
                SnapshotByteSource::Get(&raw mut (*this).source_),
                SlotAccessorForHandle_LocalIsolate::new(&raw mut ret_, Self::isolate(this)),
            ),
            1,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"ReadSingleBytecodeData( source_.Get(), SlotAccessorForHandle<IsolateT>(&ret, isolate())) == 1"
        );
        ret_
    }
}

pub unsafe fn SpaceToAllocation(space: SnapshotSpace) -> AllocationType {
    match space {
        snapshot_space::kCode => return allocation_type::kCode,
        snapshot_space::kOld => return allocation_type::kOld,
        snapshot_space::kReadOnlyHeap => return allocation_type::kReadOnly,
        snapshot_space::kTrusted => return allocation_type::kTrusted,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Deserializer_Isolate {
    pub unsafe fn ReadObject_SnapshotSpace(this: *mut Self, space: SnapshotSpace) -> Handle_HeapObject {
        let map = Cast_Map_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        // Fixed-size objects don't serialize their size, see SerializePrologue.
        let instance_size_in_words = Map::instance_size_in_words(map.op_arrow().op_arrow().op_arrow());
        let size_in_tagged: u32 = if instance_size_in_words == kVariableSizeSentinel {
            SnapshotByteSource::GetUint30(&raw mut (*this).source_)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes: u32 = size_in_tagged.wrapping_mul(kTaggedSize as u32);
        let mut allocation = SpaceToAllocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::shared_string_table.to_bool() {
            let instance_type = Map::instance_type(map.op_arrow().op_arrow().op_arrow());
            if IsInternalizedString_InstanceType(instance_type) || String_::IsInPlaceInternalizable(instance_type) {
                allocation = FactoryBase_Factory::RefineAllocationTypeForInPlaceInternalizableString(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase_Factory,
                    allocation,
                    map.op_deref(),
                );
            }
        }
        let in_shared_space = InSharedSpace::new(IsSharedAllocationType(allocation));
        let raw_obj = Self::Allocate(
            this,
            allocation,
            size_in_bytes,
            HeapObject::RequiredAlignment(in_shared_space, map.op_deref()),
        );
        HeapObject::set_map_after_allocation_Isolate(
            raw_obj.op_arrow(),
            (*this).isolate_,
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::new_Smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if IsSharedFunctionInfo_Tagged_HeapObject(raw_obj) {
            SharedFunctionInfo::set_age(Cast_d483(raw_obj, SourceLocation::CurrentIfDebug()).op_arrow(), 0);
        } else if IsEphemeronHashTable(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::VisitEphemeronHashTable.
            let table = Cast_605f(raw_obj, SourceLocation::CurrentIfDebug());
            MemsetTagged_CompressedObjectSlot(
                HeapObject::RawField(
                    Cast_HeapObject_0e77(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                    *HashTable_0777_kElementsStartOffset_.p(),
                )
                .base,
                Tagged_MaybeObject::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value(),
                ),
                (size_in_bytes.wrapping_sub(*HashTable_0777_kElementsStartOffset_.p() as u32) / kTaggedSize as u32)
                    as usize,
            );
        }
        let obj = handle_HeapObject(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_Handle_HeapObject_ref_0d451(
            &raw mut (*this).back_refs_,
            &raw const obj,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth_,
                    rt::EMPTY.as_ptr(),
                    vector_Handle_HeapObject::size(&raw const (*this).back_refs_).wrapping_sub(1) as i32
                ),
            );
        }
        Self::ReadData_Handle_HeapObject(this, obj, 1, size_in_tagged as i32);
        Self::PostProcessNewObject(this, map, obj, space);
        obj
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadObject_SnapshotSpace(this: *mut Self, space: SnapshotSpace) -> Handle_HeapObject {
        let map = Cast_Map_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        // Fixed-size objects don't serialize their size, see SerializePrologue.
        let instance_size_in_words = Map::instance_size_in_words(map.op_arrow().op_arrow().op_arrow());
        let size_in_tagged: u32 = if instance_size_in_words == kVariableSizeSentinel {
            SnapshotByteSource::GetUint30(&raw mut (*this).source_)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes: u32 = size_in_tagged.wrapping_mul(kTaggedSize as u32);
        let mut allocation = SpaceToAllocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::shared_string_table.to_bool() {
            let instance_type = Map::instance_type(map.op_arrow().op_arrow().op_arrow());
            if IsInternalizedString_InstanceType(instance_type) || String_::IsInPlaceInternalizable(instance_type) {
                allocation = FactoryBase_LocalFactory::RefineAllocationTypeForInPlaceInternalizableString(
                    LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
                    allocation,
                    map.op_deref(),
                );
            }
        }
        let in_shared_space = InSharedSpace::new(IsSharedAllocationType(allocation));
        let raw_obj = Self::Allocate(
            this,
            allocation,
            size_in_bytes,
            HeapObject::RequiredAlignment(in_shared_space, map.op_deref()),
        );
        HeapObject::set_map_after_allocation_LocalIsolate(
            raw_obj.op_arrow(),
            (*this).isolate_,
            map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::new_Smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if IsSharedFunctionInfo_Tagged_HeapObject(raw_obj) {
            SharedFunctionInfo::set_age(Cast_d483(raw_obj, SourceLocation::CurrentIfDebug()).op_arrow(), 0);
        } else if IsEphemeronHashTable(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::VisitEphemeronHashTable.
            let table = Cast_605f(raw_obj, SourceLocation::CurrentIfDebug());
            MemsetTagged_CompressedObjectSlot(
                HeapObject::RawField(
                    Cast_HeapObject_0e77(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                    *HashTable_0777_kElementsStartOffset_.p(),
                )
                .base,
                Tagged_MaybeObject::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_LocalIsolate_ptr(Self::isolate(this)).undefined_value(),
                ),
                (size_in_bytes.wrapping_sub(*HashTable_0777_kElementsStartOffset_.p() as u32) / kTaggedSize as u32)
                    as usize,
            );
        }
        let obj = handle_HeapObject_LocalIsolate_ptr(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_Handle_HeapObject_ref_0d451(
            &raw mut (*this).back_refs_,
            &raw const obj,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth_,
                    rt::EMPTY.as_ptr(),
                    vector_Handle_HeapObject::size(&raw const (*this).back_refs_).wrapping_sub(1) as i32
                ),
            );
        }
        Self::ReadData_Handle_HeapObject(this, obj, 1, size_in_tagged as i32);
        Self::PostProcessNewObject(this, map, obj, space);
        obj
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadMetaMap(this: *mut Self, space: SnapshotSpace) -> Handle_HeapObject {
        let size_in_bytes = Map::kSize as u32;
        let size_in_tagged: u32 = size_in_bytes / kTaggedSize as u32;
        let instance_type = SnapshotByteSource::GetUint30(&raw mut (*this).source_) as InstanceType;
        let raw_obj = Self::Allocate(this, SpaceToAllocation(space), size_in_bytes, kTaggedAligned);
        HeapObject::set_map_after_allocation_Isolate(
            raw_obj.op_arrow(),
            (*this).isolate_,
            UncheckedCast_Map_HeapObject_Tagged_HeapObject(raw_obj),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::new_Smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        let obj = handle_HeapObject(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_Handle_HeapObject_ref_0d451(
            &raw mut (*this).back_refs_,
            &raw const obj,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth_,
                    rt::EMPTY.as_ptr(),
                    vector_Handle_HeapObject::size(&raw const (*this).back_refs_).wrapping_sub(1) as i32
                ),
            );
        }
        Map::set_instance_type(
            UncheckedCast_Map_HeapObject_Tagged_HeapObject(obj.op_deref()).op_arrow(),
            instance_type,
        );
        Self::ReadData_Handle_HeapObject(this, obj, 1, size_in_tagged as i32);
        Self::PostProcessNewObject(
            this,
            DirectHandle_Map::new_Map(Cast_Map_HeapObject_Handle(obj, SourceLocation::CurrentIfDebug())),
            obj,
            space,
        );
        obj
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadMetaMap(this: *mut Self, space: SnapshotSpace) -> Handle_HeapObject {
        let size_in_bytes = Map::kSize as u32;
        let size_in_tagged: u32 = size_in_bytes / kTaggedSize as u32;
        let instance_type = SnapshotByteSource::GetUint30(&raw mut (*this).source_) as InstanceType;
        let raw_obj = Self::Allocate(this, SpaceToAllocation(space), size_in_bytes, kTaggedAligned);
        HeapObject::set_map_after_allocation_LocalIsolate(
            raw_obj.op_arrow(),
            (*this).isolate_,
            UncheckedCast_Map_HeapObject_Tagged_HeapObject(raw_obj),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::new_Smi(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        let obj = handle_HeapObject_LocalIsolate_ptr(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_Handle_HeapObject_ref_0d451(
            &raw mut (*this).back_refs_,
            &raw const obj,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"   %*s(set obj backref %u)\n".as_ptr(),
                rt::va!(
                    (*this).depth_,
                    rt::EMPTY.as_ptr(),
                    vector_Handle_HeapObject::size(&raw const (*this).back_refs_).wrapping_sub(1) as i32
                ),
            );
        }
        Map::set_instance_type(
            UncheckedCast_Map_HeapObject_Tagged_HeapObject(obj.op_deref()).op_arrow(),
            instance_type,
        );
        Self::ReadData_Handle_HeapObject(this, obj, 1, size_in_tagged as i32);
        Self::PostProcessNewObject(
            this,
            DirectHandle_Map::new_Map(Cast_Map_HeapObject_Handle(obj, SourceLocation::CurrentIfDebug())),
            obj,
            space,
        );
        obj
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRepeatedRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForHandle_Isolate::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn ReadRepeatedRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForHeapObject::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn ReadRepeatedRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForRootSlots::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRepeatedRoot_31e5(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForHandle_LocalIsolate::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn ReadRepeatedRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForHeapObject::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn ReadRepeatedRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        repeat_count: i32,
    ) -> i32 {
        let _cmp = CmpLEImpl_i32_i32(2, repeat_count);
        rt::check!(_cmp, V8_Fatal, c"2 <= repeat_count");
        let id = SnapshotByteSource::Get(&raw mut (*this).source_);
        let root_index = id as RootIndex;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%s".as_ptr(), rt::va!(RootsTable::name(root_index)));
        }
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        for i in 0..repeat_count {
            SlotAccessorForRootSlots::Write_Tagged_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadData_Handle_HeapObject(
        this: *mut Self,
        object: Handle_HeapObject,
        start_slot_index: i32,
        end_slot_index: i32,
    ) {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            current = current.wrapping_add(Self::ReadSingleBytecodeData_SlotAccessorForHeapObject(
                this,
                data,
                SlotAccessorForHeapObject::ForSlotIndex(object, current),
            ));
        }
        let _cmp = CmpEQImpl_i32_i32(current, end_slot_index);
        rt::check!(_cmp, V8_Fatal, c"current == end_slot_index");
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadData_Handle_HeapObject(
        this: *mut Self,
        object: Handle_HeapObject,
        start_slot_index: i32,
        end_slot_index: i32,
    ) {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            current = current.wrapping_add(Self::ReadSingleBytecodeData_SlotAccessorForHeapObject(
                this,
                data,
                SlotAccessorForHeapObject::ForSlotIndex(object, current),
            ));
        }
        let _cmp = CmpEQImpl_i32_i32(current, end_slot_index);
        rt::check!(_cmp, V8_Fatal, c"current == end_slot_index");
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadData(this: *mut Self, start: FullMaybeObjectSlot, end: FullMaybeObjectSlot) {
        let mut current = start;
        while current.base.op_lt(end.base) {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            SlotBase_FullMaybeObjectSlot_usize_8::op_add_assign(
                &raw mut current.base,
                Self::ReadSingleBytecodeData_SlotAccessorForRootSlots(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = CmpEQImpl_5604(current, end);
        rt::check!(_cmp, V8_Fatal, c"current == end");
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadData(this: *mut Self, start: FullMaybeObjectSlot, end: FullMaybeObjectSlot) {
        let mut current = start;
        while current.base.op_lt(end.base) {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            SlotBase_FullMaybeObjectSlot_usize_8::op_add_assign(
                &raw mut current.base,
                Self::ReadSingleBytecodeData_SlotAccessorForRootSlots(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = CmpEQImpl_5604(current, end);
        rt::check!(_cmp, V8_Fatal, c"current == end");
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForHandle_Isolate(this, data, slot_accessor),
            SerializerDeserializer::kBackref => {
                return Self::ReadBackref_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => {
                return Self::ReadRootArray_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kBackref => {
                return Self::ReadBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => {
                return Self::ReadRootArray_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kBackref => {
                return Self::ReadBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => {
                return Self::ReadRootArray_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadSingleBytecodeData_7655(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_c19a(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref_feef(this, data, slot_accessor),
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_b0b9(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => return Self::ReadRootArray_d048(this, data, slot_accessor),
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_3f8f(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_502f(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_2e2e(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_6eba(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_0fce(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_71d4(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_e6d4(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_7602(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_a96e(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_5a3f(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_969c(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_711c(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_b161(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_1169(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_048e(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => return Self::ReadWeakPrefix_0f4b(this, data, slot_accessor),
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_562f(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_ee13(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_6cc9(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_f476(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_57ce(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_75e6(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef_52e5(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_c5e2(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_4589(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_19ff(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_195c(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_a75d(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_bd05(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kBackref => {
                return Self::ReadBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => {
                return Self::ReadRootArray_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kBackref => {
                return Self::ReadBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kReadOnlyHeapRef => {
                return Self::ReadReadOnlyHeapRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kRootArray => {
                return Self::ReadRootArray_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kStartupObjectCache => {
                return Self::ReadStartupObjectCache_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSharedHeapObjectCache => {
                return Self::ReadSharedHeapObjectCache_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => {
                return Self::ReadNewMetaMap_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kExtendedMapBitFieldEx => {
                return Self::ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => {
                return Self::ReadVariableRawData_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::ReadOffHeapBackingStore_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => {
                return Self::ReadTrustedExportRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => {
                return Self::ReadFixedRepeatRoot_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144
            | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161
            | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178
            | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195
            | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212
            | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229
            | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246
            | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => {
                return Self::ReadFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn SnapshotSpaceName(space: SnapshotSpace) -> *const i8 {
    match space {
        snapshot_space::kReadOnlyHeap => return c"ReadOnlyHeap".as_ptr(),
        snapshot_space::kOld => return c"Old".as_ptr(),
        snapshot_space::kCode => return c"Code".as_ptr(),
        snapshot_space::kTrusted => return c"Trusted".as_ptr(),
        _ => {}
    }
    c"(!unknown space!)".as_ptr()
}

impl Deserializer_Isolate {
    pub unsafe fn ReadNewObject_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewObject_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewObject_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadNewObject_c19a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_e5dd(this, slot_accessor, heap_object, descr, UPDATE_WRITE_BARRIER)
    }

    pub unsafe fn ReadNewObject_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewObject_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadObject_SnapshotSpace(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadBackref_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadBackref_feef(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_e5dd(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRegisterFixedBackref_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterFixedBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterFixedBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRegisterFixedBackref_4589(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_e5dd(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterFixedBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterFixedBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadReadOnlyHeapRef_b0b9(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_2473(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index: u32 = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset: u32 = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page = *vector_ReadOnlyPage_ptr::op_index(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRootArray_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            Isolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadRootArray_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            Isolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadRootArray_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            Isolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRootArray_d048(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            LocalIsolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_e5dd(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadRootArray_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            LocalIsolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadRootArray_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_Object_Handle(
            LocalIsolate::root_handle(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadStartupObjectCache_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadStartupObjectCache_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadStartupObjectCache_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadStartupObjectCache_3f8f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_2473(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadStartupObjectCache_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadStartupObjectCache_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::startup_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadSharedHeapObjectCache_502f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_2473(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::at(
                Isolate::shared_heap_object_cache(Self::main_thread_isolate(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadNewMetaMap_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHandle_Isolate::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHeapObject::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForRootSlots::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadNewMetaMap_2e2e(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHandle_LocalIsolate::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHeapObject::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space: SnapshotSpace = if data as i32 == SerializerDeserializer::kNewContextlessMetaMap as i32 {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle_HeapObject::new_HeapObject(Self::ReadMetaMap(this, space));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForRootSlots::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadExternalReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadExternalReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadExternalReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadExternalReference_0fce(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadExternalReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadExternalReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::ReadExternalReferenceCase(this);
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRawExternalReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRawExternalReference_71d4(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedRawExternalReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadAttachedReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadAttachedReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadAttachedReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadAttachedReference_e6d4(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_e5dd(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadAttachedReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadAttachedReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = *DirectHandleVector_HeapObject::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint_1_usize__IO_FILE_ptr(heap_object.op_deref().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_42873::emplace_back_ff3f(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_42873::emplace_back_ff3f(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_42873::emplace_back_ff3f(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRegisterPendingForwardRef_7602(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_b43bc::emplace_back_67f3(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_b43bc::emplace_back_67f3(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_UnresolvedForwardRef_b43bc::emplace_back_67f3(
            &raw mut (*this).unresolved_forward_refs_,
            &mut slot_accessor.object(),
            &mut slot_accessor.offset(),
            &raw mut descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_Isolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_42873::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_42873::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_Isolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_42873::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_42873::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_Isolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_42873::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_42873::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadResolvePendingForwardRef_a96e(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_LocalIsolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_b43bc::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_b43bc::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_LocalIsolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_b43bc::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_b43bc::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let obj = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref: *mut Deserializer_LocalIsolate_UnresolvedForwardRef =
            __Cr_vector_UnresolvedForwardRef_b43bc::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot,
            obj,
            (*forward_ref).descr,
            UPDATE_WRITE_BARRIER,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_sub(1);
        if (*this).num_unresolved_forward_refs_ == 0 {
            // If there's no more pending fields, clear the entire pending field
            // vector.
            __Cr_vector_UnresolvedForwardRef_b43bc::clear(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle_HeapObject::new();
        }
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadVariableRawData_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn ReadVariableRawData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn ReadVariableRawData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots_usize_ptr(
            &raw mut (*this).source_,
            slot_accessor.slot().base.location(),
            size_in_tagged,
        );
        size_in_tagged as i32
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadVariableRawData_5a3f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn ReadVariableRawData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_tagged);
        size_in_tagged as i32
    }

    pub unsafe fn ReadVariableRawData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let size_in_tagged = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots_usize_ptr(
            &raw mut (*this).source_,
            slot_accessor.slot().base.location(),
            size_in_tagged,
        );
        size_in_tagged as i32
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHandle_Isolate(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHeapObject(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForRootSlots(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadVariableRepeatRoot_969c(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_31e5(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHeapObject(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_VariableRepeatRootCount::Decode(SnapshotByteSource::GetUint30(
            &raw mut (*this).source_,
        ) as i32);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sVariableRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForRootSlots(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadOffHeapBackingStore_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }

    pub unsafe fn ReadOffHeapBackingStore_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }

    pub unsafe fn ReadOffHeapBackingStore_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadOffHeapBackingStore_711c(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }

    pub unsafe fn ReadOffHeapBackingStore_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }

    pub unsafe fn ReadOffHeapBackingStore_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_default_delete_BackingStore_0();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data as i32 == SerializerDeserializer::kOffHeapBackingStore as i32 {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    InitializedFlag::new(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            let result = JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Self::main_thread_isolate(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    HasGuardRegions::new(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq_BackingStore_07b1(backing_store, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(backing_store) != nullptr"
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_usize_usize(
            SnapshotByteSource::position(&raw const (*this).source_).wrapping_add(byte_length as usize),
            SnapshotByteSource::length(&raw const (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"source_.position() + byte_length <= source_.length()");
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            BackingStore::buffer_start(backing_store.op_arrow()),
            byte_length as usize,
        );
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_shared_ptr_BackingStore_ref_0354b(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(__Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store)).0,
        );
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadApiReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadApiReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadApiReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadApiReference_b161(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadApiReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadApiReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let address = Self::GetApiReferenceAddress(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_));
        let mut tag: ExternalPointerTag = kExternalPointerNullTag;
        if data as i32 == SerializerDeserializer::kSandboxedApiReference as i32 {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::WriteExternalPointer(
            this,
            slot_accessor.object().op_deref(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadExternalStringResource_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForHandle_Isolate(this, slot_accessor, reference_id)
    }

    pub unsafe fn ReadExternalStringResource_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForHeapObject(this, slot_accessor, reference_id)
    }

    pub unsafe fn ReadExternalStringResource_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForRootSlots(this, slot_accessor, reference_id)
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadExternalStringResource_1169(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_e54b(this, slot_accessor, reference_id)
    }

    pub unsafe fn ReadExternalStringResource_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForHeapObject(this, slot_accessor, reference_id)
    }

    pub unsafe fn ReadExternalStringResource_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForRootSlots(this, slot_accessor, reference_id)
    }
}

impl Deserializer_Isolate {
    pub unsafe fn WriteExternalStringResource_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        slot_accessor: SlotAccessorForHandle_Isolate,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(Cast_ExternalString_HeapObject_Tagged(
                slot_accessor.object().op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            kExternalStringResourceTag,
        );
        kCppHeapPointerSlotSize / kTaggedSize
    }

    pub unsafe fn WriteExternalStringResource_SlotAccessorForHeapObject(
        this: *mut Self,
        slot_accessor: SlotAccessorForHeapObject,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(Cast_ExternalString_HeapObject_Tagged(
                slot_accessor.object().op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            kExternalStringResourceTag,
        );
        kCppHeapPointerSlotSize / kTaggedSize
    }

    pub unsafe fn WriteExternalStringResource_SlotAccessorForRootSlots(
        this: *mut Self,
        slot_accessor: SlotAccessorForRootSlots,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::main_thread_isolate(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::main_thread_isolate(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(Cast_ExternalString_HeapObject_Tagged(
                slot_accessor.object().op_deref(),
                SourceLocation::CurrentIfDebug(),
            )),
            IsolateForPointerCompression::new_Isolate(Self::main_thread_isolate(this)),
            wrapper as *mut rt::c_void,
            kExternalStringResourceTag,
        );
        kCppHeapPointerSlotSize / kTaggedSize
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn WriteExternalStringResource_e54b(
        this: *mut Self,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
        reference_id: u32,
    ) -> i32 {
        rt::fatal!(V8_Fatal, c"External strings are not supported in off-thread deserialization")
    }

    pub unsafe fn WriteExternalStringResource_SlotAccessorForHeapObject(
        this: *mut Self,
        slot_accessor: SlotAccessorForHeapObject,
        reference_id: u32,
    ) -> i32 {
        rt::fatal!(V8_Fatal, c"External strings are not supported in off-thread deserialization")
    }

    pub unsafe fn WriteExternalStringResource_SlotAccessorForRootSlots(
        this: *mut Self,
        slot_accessor: SlotAccessorForRootSlots,
        reference_id: u32,
    ) -> i32 {
        rt::fatal!(V8_Fatal, c"External strings are not supported in off-thread deserialization")
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadClearedWeakReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForHandle_Isolate::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadClearedWeakReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForHeapObject::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadClearedWeakReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForRootSlots::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadClearedWeakReference_048e(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForHandle_LocalIsolate::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadClearedWeakReference_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForHeapObject::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadClearedWeakReference_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForRootSlots::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadWeakPrefix_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }

    pub unsafe fn ReadWeakPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }

    pub unsafe fn ReadWeakPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadWeakPrefix_0f4b(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }

    pub unsafe fn ReadWeakPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }

    pub unsafe fn ReadWeakPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_weak_ = true;
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadTrustedPointerPrefix_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }

    pub unsafe fn ReadTrustedPointerPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }

    pub unsafe fn ReadTrustedPointerPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadTrustedPointerPrefix_562f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }

    pub unsafe fn ReadTrustedPointerPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }

    pub unsafe fn ReadTrustedPointerPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadInitializeSelfTrustedPointer_ee13(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = TrustedCast_cd9e(slot_accessor.object().op_deref(), SourceLocation::CurrentIfDebug());
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector_ExposedTrustedObject::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle_ExposedTrustedObject::new_ExposedTrustedObject(TrustedCast_dda6(
                slot_accessor.object(),
                SourceLocation::CurrentIfDebug(),
            )),
        );
        1
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadAllocateJSDispatchEntry_6cc9(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
            parameter_count as u16,
            code,
            space,
        );
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
            parameter_count as u16,
            code,
            space,
        );
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = TrustedCast_Code_HeapObject_DirectHandle(Self::ReadObject(this), SourceLocation::CurrentIfDebug());
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
        );
        let mut handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
            parameter_count as u16,
            code,
            space,
        );
        vector_JSDispatchHandle::push_back(&raw mut (*this).js_dispatch_entries_, &raw const handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadJSDispatchEntry_f476(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().op_arrow().op_arrow(),
            slot_accessor.offset() as usize,
            *JSDispatchHandle::base_value_d5577(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), handle, UPDATE_WRITE_BARRIER);
        1
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadProtectedPointerPrefix_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn ReadProtectedPointerPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn ReadProtectedPointerPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadProtectedPointerPrefix_57ce(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn ReadProtectedPointerPrefix_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn ReadProtectedPointerPrefix_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(Self::InTrustedSection(this), V8_Fatal, c"InTrustedSection()");
        (*this).next_reference_is_protected_pointer = true;
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadTrustedExportRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_Isolate_UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr),
        );
        1
    }

    pub unsafe fn ReadTrustedExportRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_Isolate_UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr),
        );
        1
    }

    pub unsafe fn ReadTrustedExportRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_Isolate_UnresolvedForwardRef::new(slot_accessor.object(), slot_accessor.offset(), descr),
        );
        1
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadTrustedExportRef_75e6(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_LocalIsolate_UnresolvedForwardRef::new(
                slot_accessor.object(),
                slot_accessor.offset(),
                descr,
            ),
        );
        1
    }

    pub unsafe fn ReadTrustedExportRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_LocalIsolate_UnresolvedForwardRef::new(
                slot_accessor.object(),
                slot_accessor.offset(),
                descr,
            ),
        );
        1
    }

    pub unsafe fn ReadTrustedExportRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let mut index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::emplace_back_u32_ref_UnresolvedForwardRef(
            &raw mut (*this).trusted_export_refs_,
            &raw mut index,
            &mut Deserializer_LocalIsolate_UnresolvedForwardRef::new(
                slot_accessor.object(),
                slot_accessor.offset(),
                descr,
            ),
        );
        1
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadUntrustedRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadUntrustedRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadUntrustedRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadUntrustedRef_52e5(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_2473(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadUntrustedRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadUntrustedRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize)).op_deref(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_SlotAccessorForHandle_Isolate(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_SlotAccessorForHeapObject(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_SlotAccessorForRootSlots(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadTrustedExternalRef_c5e2(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_e54b(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code_LocalIsolate_ptr(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
                        LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
                        parameter_count,
                        code,
                        LocalIsolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_SlotAccessorForHeapObject(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code_LocalIsolate_ptr(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
                        LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
                        parameter_count,
                        code,
                        LocalIsolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer: *const SerializerDeserializer_EncodedExternalPointer =
                    DiscriminatedUnion_f0d8::get_0(&raw mut entry);
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::GetApiReferenceAddress(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::main_thread_isolate(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::WriteExternalPointer(
                    this,
                    slot_accessor.object().op_deref(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer: *const SerializerDeserializer_EncodedCppHeapPointer =
                    DiscriminatedUnion_f0d8::get_1(&raw mut entry);
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource_SlotAccessorForRootSlots(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch: *const SerializerDeserializer_EncodedJSDispatchEntry =
                    DiscriminatedUnion_f0d8::get_2(&raw mut entry);
                let host = DirectHandle_HeapObject::new_HeapObject(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle: *mut JSDispatchHandle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if op_eq_JSDispatchHandle_ref(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_Code_LocalIsolate_ptr(
                        Builtins::code(Isolate::builtins(Self::main_thread_isolate(this)), builtin),
                        Self::isolate(this),
                    );
                    *handle = FactoryBase_LocalFactory::NewJSDispatchHandle(
                        LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase_LocalFactory,
                        parameter_count,
                        code,
                        LocalIsolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().op_arrow().op_arrow()),
                        ),
                    );
                }
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : JSDispatchEntry %s, %u\n".as_ptr(),
                        rt::va!(
                            (*this).depth_,
                            rt::EMPTY.as_ptr(),
                            index,
                            Builtins::name(builtin),
                            parameter_count as i32
                        ),
                    );
                }
                HeapObject::Relaxed_WriteField_u32(
                    host.op_arrow().op_arrow().op_arrow(),
                    slot_accessor.offset() as usize,
                    *JSDispatchHandle::base_value_d5577(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.op_deref(), *handle, UPDATE_WRITE_BARRIER);
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadRootArrayConstants_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForHandle_Isolate::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArrayConstants_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForHeapObject::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArrayConstants_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            Isolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForRootSlots::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadRootArrayConstants_19ff(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForHandle_LocalIsolate::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArrayConstants_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForHeapObject::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArrayConstants_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Decode(data);
        let heap_object = Cast_HeapObject_Object_Tagged(
            LocalIsolate::root(Self::isolate(this), root_index),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArrayConstants [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), root_index as i32, RootsTable::name(root_index)),
            );
        }
        let ref_type: HeapObjectReferenceType = if (*this).next_reference_is_weak_ {
            heap_object_reference_type::WEAK
        } else {
            heap_object_reference_type::STRONG
        };
        (*this).next_reference_is_weak_ = false;
        SlotAccessorForRootSlots::Write_Tagged_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadFixedRawData_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = size_in_tagged;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn ReadFixedRawData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = size_in_tagged;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn ReadFixedRawData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = (size_in_tagged as usize
            / (SlotBase_FullMaybeObjectSlot_usize_8::kSlotDataSize / kTaggedSize as usize))
            as u32;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots_usize_ptr(
            &raw mut (*this).source_,
            slot_accessor.slot().base.location(),
            size_in_slots,
        );
        size_in_slots as i32
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadFixedRawData_195c(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = size_in_tagged;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn ReadFixedRawData_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = size_in_tagged;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots(&raw mut (*this).source_, slot_accessor.slot().base.location(), size_in_slots);
        size_in_slots as i32
    }

    pub unsafe fn ReadFixedRawData_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged = SerializerDeserializer_BytecodeValueEncoder_96_1_32::Decode(data) as u32;
        let size_in_slots = (size_in_tagged as usize
            / (SlotBase_FullMaybeObjectSlot_usize_8::kSlotDataSize / kTaggedSize as usize))
            as u32;
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRawData [%u] :".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), size_in_tagged));
            for i in 0..size_in_tagged {
                PrintF(
                    c" %0*x".as_ptr(),
                    rt::va!(
                        kTaggedSize / 2,
                        *(SnapshotByteSource::data(&raw const (*this).source_) as *const u32).offset(i as isize)
                    ),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        // TODO(leszeks): Only copy slots when there are Smis in the serialized
        // data.
        SnapshotByteSource::CopySlots_usize_ptr(
            &raw mut (*this).source_,
            slot_accessor.slot().base.location(),
            size_in_slots,
        );
        size_in_slots as i32
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadExtendedMapBitfieldEx_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_CompressedMaybeObjectSlot_u32_4::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }

    pub unsafe fn ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_CompressedMaybeObjectSlot_u32_4::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }

    pub unsafe fn ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_FullMaybeObjectSlot_usize_8::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadExtendedMapBitfieldEx_6eba(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_CompressedMaybeObjectSlot_u32_4::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }

    pub unsafe fn ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_CompressedMaybeObjectSlot_u32_4::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }

    pub unsafe fn ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let bit_field_ex = SnapshotByteSource::Get(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExtendedMapBitfieldEx : 0x%x\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), bit_field_ex as i32),
            );
        }
        // The slot_accessor points to the slot after HeapObject::map field, so the
        // ExtendedMap object address is one slot before the slot_accessor location.
        let extended_map = SlotBase_FullMaybeObjectSlot_usize_8::op_sub(&mut slot_accessor.slot().base, 1)
            .base
            .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHandle_Isolate(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHeapObject(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForRootSlots(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadFixedRepeatRoot_a75d(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_31e5(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHeapObject(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::Decode(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForRootSlots(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadFixedBackref_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_Isolate,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadFixedBackref_bd05(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle_LocalIsolate,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_e5dd(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::Decode(data) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle_HeapObject::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObject(
            this,
            slot_accessor,
            DirectHandle_HeapObject::new_HeapObject(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn ReadExternalReferenceCase(this: *mut Self) -> usize {
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        ExternalReferenceTable::address(
            Isolate::external_reference_table(Self::main_thread_isolate(this)),
            reference_id,
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn ReadExternalReferenceCase(this: *mut Self) -> usize {
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        ExternalReferenceTable::address(
            Isolate::external_reference_table(Self::main_thread_isolate(this)),
            reference_id,
        )
    }
}

impl Deserializer_Isolate {
    pub unsafe fn GetApiReferenceAddress(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::main_thread_isolate(this)).is_null() {
            return *Isolate::api_external_references(Self::main_thread_isolate(this)).offset(reference_id as isize)
                as usize;
        }
        rt::fn_address(NoExternalReferencesCallback as unsafe fn())
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn GetApiReferenceAddress(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::main_thread_isolate(this)).is_null() {
            return *Isolate::api_external_references(Self::main_thread_isolate(this)).offset(reference_id as isize)
                as usize;
        }
        rt::fn_address(NoExternalReferencesCallback as unsafe fn())
    }
}

impl Deserializer_Isolate {
    pub unsafe fn ReadExternalPointerTag(this: *mut Self) -> ExternalPointerTag {
        SnapshotByteSource::GetUint30(&raw mut (*this).source_) as ExternalPointerTag
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn ReadExternalPointerTag(this: *mut Self) -> ExternalPointerTag {
        SnapshotByteSource::GetUint30(&raw mut (*this).source_) as ExternalPointerTag
    }
}

impl Deserializer_Isolate {
    pub unsafe fn Allocate(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(!Self::InUntrustedSection(this) || (allocation == allocation_type::kOld || allocation == allocation_type::kSharedOld), V8_Fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        let obj = HeapObject::FromAddress(Heap::AllocateRawOrFail(
            Isolate::heap(Self::isolate(this)),
            size as i32,
            allocation,
            allocation_origin::kRuntime,
            alignment,
        ));
        obj
    }
}

impl Deserializer_LocalIsolate {
    pub unsafe fn Allocate(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(!Self::InUntrustedSection(this) || (allocation == allocation_type::kOld || allocation == allocation_type::kSharedOld), V8_Fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        let obj = HeapObject::FromAddress(LocalHeap::AllocateRawOrFail(
            LocalIsolate::heap(Self::isolate(this)),
            size as i32,
            allocation,
            allocation_origin::kRuntime,
            alignment,
            AllocationHint::new(),
        ));
        obj
    }
}

// A Deserializer reads a snapshot and reconstructs the Object graph it defines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_Isolate {
    pub base: SerializerDeserializer,
    // Cached current isolate.
    pub isolate_: *mut Isolate,
    // Objects from the attached object descriptions in the serialized user code.
    pub attached_objects_: DirectHandleVector_HeapObject,
    pub source_: SnapshotByteSource,
    pub magic_number_: u32,
    pub new_maps_: DirectHandleVector_Map,
    pub new_instruction_stream_objects_: DirectHandleVector_InstructionStream,
    pub accessor_infos_: DirectHandleVector_AccessorInfo,
    pub interceptor_infos_: DirectHandleVector_InterceptorInfo,
    pub function_template_infos_: DirectHandleVector_FunctionTemplateInfo,
    pub new_scripts_: DirectHandleVector_Script,
    pub new_exposed_trusted_objects_: DirectHandleVector_ExposedTrustedObject,
    pub backing_stores_: __Cr_vector_shared_ptr_BackingStore_ac584,
    // Vector of allocated objects that can be accessed by a backref, by index.
    pub back_refs_: vector_Handle_HeapObject,
    pub fixed_back_refs_: [*mut usize; 128],
    pub num_fixed_back_refs_: u32,
    // Vector of already allocated JSDispatchTable entries.
    pub js_dispatch_entries_: vector_JSDispatchHandle,
    pub unresolved_forward_refs_: __Cr_vector_UnresolvedForwardRef_42873,
    pub num_unresolved_forward_refs_: i32,
    pub trusted_payload_: Vector_const_u8,
    pub external_references_: vector_1b58,
    pub trusted_dispatch_handles_: vector_JSDispatchHandle,
    pub untrusted_back_refs_: vector_Handle_HeapObject,
    pub trusted_export_refs_: __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5,
    pub section_: Deserializer_Isolate_Section,
    pub deserializing_user_code_: bool,
    pub next_reference_is_weak_: bool,
    pub next_reference_is_trusted_pointer_: bool,
    pub next_reference_is_protected_pointer: bool,
    // TODO(6593): generalize rehashing, and remove this flag.
    pub should_rehash_: bool,
    pub to_rehash_: DirectHandleVector_HeapObject,
    pub no_gc_stats_: Deserializer_Isolate_DisableGCStats,
    pub depth_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_Isolate_vtable {
    pub destroy: unsafe fn(*mut Deserializer_Isolate),
    pub delete: unsafe fn(*mut Deserializer_Isolate),
    pub VisitRootPointers: unsafe fn(*mut Deserializer_Isolate, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut Deserializer_Isolate, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut Deserializer_Isolate, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut Deserializer_Isolate, usize, usize),
    pub Synchronize: unsafe fn(*mut Deserializer_Isolate, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const Deserializer_Isolate) -> GarbageCollector,
}

pub static Deserializer_Isolate_VTABLE: rt::Const<(rt::VTable<Deserializer_Isolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Deserializer_Isolate_vtable {
            destroy: Deserializer_Isolate::dtor,
            delete: |p0| unsafe {
                Deserializer_Isolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_Isolate::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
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
            Synchronize: Deserializer_Isolate::Synchronize,
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_LocalIsolate {
    pub base: SerializerDeserializer,
    // Cached current isolate.
    pub isolate_: *mut LocalIsolate,
    // Objects from the attached object descriptions in the serialized user code.
    pub attached_objects_: DirectHandleVector_HeapObject,
    pub source_: SnapshotByteSource,
    pub magic_number_: u32,
    pub new_maps_: DirectHandleVector_Map,
    pub new_instruction_stream_objects_: DirectHandleVector_InstructionStream,
    pub accessor_infos_: DirectHandleVector_AccessorInfo,
    pub interceptor_infos_: DirectHandleVector_InterceptorInfo,
    pub function_template_infos_: DirectHandleVector_FunctionTemplateInfo,
    pub new_scripts_: DirectHandleVector_Script,
    pub new_exposed_trusted_objects_: DirectHandleVector_ExposedTrustedObject,
    pub backing_stores_: __Cr_vector_shared_ptr_BackingStore_ac584,
    // Vector of allocated objects that can be accessed by a backref, by index.
    pub back_refs_: vector_Handle_HeapObject,
    pub fixed_back_refs_: [*mut usize; 128],
    pub num_fixed_back_refs_: u32,
    // Vector of already allocated JSDispatchTable entries.
    pub js_dispatch_entries_: vector_JSDispatchHandle,
    pub unresolved_forward_refs_: __Cr_vector_UnresolvedForwardRef_b43bc,
    pub num_unresolved_forward_refs_: i32,
    pub trusted_payload_: Vector_const_u8,
    pub external_references_: vector_1b58,
    pub trusted_dispatch_handles_: vector_JSDispatchHandle,
    pub untrusted_back_refs_: vector_Handle_HeapObject,
    pub trusted_export_refs_: __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a,
    pub section_: Deserializer_LocalIsolate_Section,
    pub deserializing_user_code_: bool,
    pub next_reference_is_weak_: bool,
    pub next_reference_is_trusted_pointer_: bool,
    pub next_reference_is_protected_pointer: bool,
    // TODO(6593): generalize rehashing, and remove this flag.
    pub should_rehash_: bool,
    pub to_rehash_: DirectHandleVector_HeapObject,
    pub no_gc_stats_: Deserializer_LocalIsolate_DisableGCStats,
    pub depth_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_LocalIsolate_vtable {
    pub destroy: unsafe fn(*mut Deserializer_LocalIsolate),
    pub delete: unsafe fn(*mut Deserializer_LocalIsolate),
    pub VisitRootPointers: unsafe fn(*mut Deserializer_LocalIsolate, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut Deserializer_LocalIsolate, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut Deserializer_LocalIsolate, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut Deserializer_LocalIsolate, usize, usize),
    pub Synchronize: unsafe fn(*mut Deserializer_LocalIsolate, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const Deserializer_LocalIsolate) -> GarbageCollector,
}

pub static Deserializer_LocalIsolate_VTABLE: rt::Const<(rt::VTable<Deserializer_LocalIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Deserializer_LocalIsolate_vtable {
            destroy: Deserializer_LocalIsolate::dtor,
            delete: |p0| unsafe {
                Deserializer_LocalIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_LocalIsolate::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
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
            Synchronize: Deserializer_LocalIsolate::Synchronize,
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

pub type Deserializer_Isolate_SnapshotTrustLevel = i32;
pub mod deserializer_isolate_snapshot_trust_level {
    pub const kTrusted: i32 = 0;
    pub const kUntrustedWithTrustedSection: i32 = 1;
}

pub type Deserializer_LocalIsolate_SnapshotTrustLevel = i32;
pub mod deserializer_local_isolate_snapshot_trust_level {
    pub const kTrusted: i32 = 0;
    pub const kUntrustedWithTrustedSection: i32 = 1;
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn HasUntrustedSection(trust_level: Deserializer_Isolate_SnapshotTrustLevel) -> bool {
        trust_level != deserializer_isolate_snapshot_trust_level::kTrusted
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn HasUntrustedSection(trust_level: Deserializer_LocalIsolate_SnapshotTrustLevel) -> bool {
        trust_level != deserializer_local_isolate_snapshot_trust_level::kTrusted
    }
}

impl Deserializer_Isolate {
    // Add an object to back an attached reference. The order to add objects must
    // mirror the order they are added in the serializer.
    #[inline]
    pub unsafe fn AddAttachedObject(this: *mut Self, attached_object: DirectHandle_HeapObject) {
        DirectHandleVector_HeapObject::push_back(&raw mut (*this).attached_objects_, attached_object);
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn AddAttachedObject(this: *mut Self, attached_object: DirectHandle_HeapObject) {
        DirectHandleVector_HeapObject::push_back(&raw mut (*this).attached_objects_, attached_object);
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut LocalIsolate { (*this).isolate_ }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn main_thread_isolate(this: *const Self) -> *mut Isolate { Isolate::AsIsolate((*this).isolate_) }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn main_thread_isolate(this: *const Self) -> *mut Isolate { LocalIsolate::AsIsolate((*this).isolate_) }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn source(this: *mut Self) -> *mut SnapshotByteSource { &raw mut (*this).source_ }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn source(this: *mut Self) -> *mut SnapshotByteSource { &raw mut (*this).source_ }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn new_instruction_stream_objects(this: *const Self) -> Vector_0add {
        Vector_0add::new(
            DirectHandleVector_InstructionStream::data(&raw const (*this).new_instruction_stream_objects_),
            DirectHandleVector_InstructionStream::size(&raw const (*this).new_instruction_stream_objects_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn new_instruction_stream_objects(this: *const Self) -> Vector_0add {
        Vector_0add::new(
            DirectHandleVector_InstructionStream::data(&raw const (*this).new_instruction_stream_objects_),
            DirectHandleVector_InstructionStream::size(&raw const (*this).new_instruction_stream_objects_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn new_maps(this: *const Self) -> Vector_const_DirectHandle_Map {
        Vector_const_DirectHandle_Map::new(
            DirectHandleVector_Map::data_const(&raw const (*this).new_maps_),
            DirectHandleVector_Map::size(&raw const (*this).new_maps_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn new_maps(this: *const Self) -> Vector_const_DirectHandle_Map {
        Vector_const_DirectHandle_Map::new(
            DirectHandleVector_Map::data_const(&raw const (*this).new_maps_),
            DirectHandleVector_Map::size(&raw const (*this).new_maps_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn accessor_infos(this: *const Self) -> Vector_const_DirectHandle_AccessorInfo {
        Vector_const_DirectHandle_AccessorInfo::new(
            DirectHandleVector_AccessorInfo::data(&raw const (*this).accessor_infos_),
            DirectHandleVector_AccessorInfo::size(&raw const (*this).accessor_infos_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn accessor_infos(this: *const Self) -> Vector_const_DirectHandle_AccessorInfo {
        Vector_const_DirectHandle_AccessorInfo::new(
            DirectHandleVector_AccessorInfo::data(&raw const (*this).accessor_infos_),
            DirectHandleVector_AccessorInfo::size(&raw const (*this).accessor_infos_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn interceptor_infos(this: *const Self) -> Vector_3445 {
        Vector_3445::new(
            DirectHandleVector_InterceptorInfo::data(&raw const (*this).interceptor_infos_),
            DirectHandleVector_InterceptorInfo::size(&raw const (*this).interceptor_infos_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn interceptor_infos(this: *const Self) -> Vector_3445 {
        Vector_3445::new(
            DirectHandleVector_InterceptorInfo::data(&raw const (*this).interceptor_infos_),
            DirectHandleVector_InterceptorInfo::size(&raw const (*this).interceptor_infos_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn function_template_infos(this: *const Self) -> Vector_91c8 {
        Vector_91c8::new(
            DirectHandleVector_FunctionTemplateInfo::data(&raw const (*this).function_template_infos_),
            DirectHandleVector_FunctionTemplateInfo::size(&raw const (*this).function_template_infos_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn function_template_infos(this: *const Self) -> Vector_91c8 {
        Vector_91c8::new(
            DirectHandleVector_FunctionTemplateInfo::data(&raw const (*this).function_template_infos_),
            DirectHandleVector_FunctionTemplateInfo::size(&raw const (*this).function_template_infos_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn new_scripts(this: *const Self) -> Vector_const_DirectHandle_Script {
        Vector_const_DirectHandle_Script::new(
            DirectHandleVector_Script::data(&raw const (*this).new_scripts_),
            DirectHandleVector_Script::size(&raw const (*this).new_scripts_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn new_scripts(this: *const Self) -> Vector_const_DirectHandle_Script {
        Vector_const_DirectHandle_Script::new(
            DirectHandleVector_Script::data(&raw const (*this).new_scripts_),
            DirectHandleVector_Script::size(&raw const (*this).new_scripts_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn new_exposed_trusted_objects(this: *const Self) -> Vector_4064 {
        Vector_4064::new(
            DirectHandleVector_ExposedTrustedObject::data(&raw const (*this).new_exposed_trusted_objects_),
            DirectHandleVector_ExposedTrustedObject::size(&raw const (*this).new_exposed_trusted_objects_),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn new_exposed_trusted_objects(this: *const Self) -> Vector_4064 {
        Vector_4064::new(
            DirectHandleVector_ExposedTrustedObject::data(&raw const (*this).new_exposed_trusted_objects_),
            DirectHandleVector_ExposedTrustedObject::size(&raw const (*this).new_exposed_trusted_objects_),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn backing_store(this: *mut Self, i: usize) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(
            *__Cr_vector_shared_ptr_BackingStore_ac584::op_index(&raw mut (*this).backing_stores_, i),
        )
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn backing_store(this: *mut Self, i: usize) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(
            *__Cr_vector_shared_ptr_BackingStore_ac584::op_index(&raw mut (*this).backing_stores_, i),
        )
    }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn deserializing_user_code(this: *const Self) -> bool { (*this).deserializing_user_code_ }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn deserializing_user_code(this: *const Self) -> bool { (*this).deserializing_user_code_ }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn should_rehash(this: *const Self) -> bool { (*this).should_rehash_ }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn should_rehash(this: *const Self) -> bool { (*this).should_rehash_ }
}

impl Deserializer_Isolate {
    #[inline]
    pub unsafe fn PushObjectToRehash(this: *mut Self, object: DirectHandle_HeapObject) {
        DirectHandleVector_HeapObject::push_back(&raw mut (*this).to_rehash_, object);
    }
}

impl Deserializer_LocalIsolate {
    #[inline]
    pub unsafe fn PushObjectToRehash(this: *mut Self, object: DirectHandle_HeapObject) {
        DirectHandleVector_HeapObject::push_back(&raw mut (*this).to_rehash_, object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_Isolate_ReferenceDescriptor {
    pub type_: HeapObjectReferenceType,
    pub is_trusted_pointer: bool,
    pub is_protected_pointer: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_LocalIsolate_ReferenceDescriptor {
    pub type_: HeapObjectReferenceType,
    pub is_trusted_pointer: bool,
    pub is_protected_pointer: bool,
}

// Unresolved forward references (registered with kRegisterPendingForwardRef)
// are collected in order as (object, field offset) pairs. The subsequent
// forward ref resolution (with kResolvePendingForwardRef) accesses this
// vector by index.
//
// The vector is cleared when there are no more unresolved forward refs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_Isolate_UnresolvedForwardRef {
    pub object: Handle_HeapObject,
    pub offset: i32,
    pub descr: Deserializer_Isolate_ReferenceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_LocalIsolate_UnresolvedForwardRef {
    pub object: Handle_HeapObject,
    pub offset: i32,
    pub descr: Deserializer_LocalIsolate_ReferenceDescriptor,
}

impl Deserializer_Isolate_UnresolvedForwardRef {
    #[inline]
    pub unsafe fn new(object: Handle_HeapObject, offset: i32, descr: Deserializer_Isolate_ReferenceDescriptor) -> Self {
        Self { object, offset, descr }
    }
}

impl Deserializer_LocalIsolate_UnresolvedForwardRef {
    #[inline]
    pub unsafe fn new(
        object: Handle_HeapObject,
        offset: i32,
        descr: Deserializer_LocalIsolate_ReferenceDescriptor,
    ) -> Self {
        Self { object, offset, descr }
    }
}

// With the sandbox, the SnapshotTrustLevel decides which sections a snapshot
// has. Without the sandbox, every snapshot has a single section that combines
// both and is trusted as a whole.
pub type Deserializer_Isolate_Section = u8;
pub mod deserializer_isolate_section {
    pub const kUntrusted: u8 = 1 << 0;
    pub const kTrusted: u8 = 1 << 1;
    pub const kCombined: u8 = kUntrusted | kTrusted;
}

pub type Deserializer_LocalIsolate_Section = u8;
pub mod deserializer_local_isolate_section {
    pub const kUntrusted: u8 = 1 << 0;
    pub const kTrusted: u8 = 1 << 1;
    pub const kCombined: u8 = kUntrusted | kTrusted;
}

impl Deserializer_Isolate {
    #[inline(always)]
    pub unsafe fn InTrustedSection(this: *const Self) -> bool {
        ((*this).section_ & deserializer_isolate_section::kTrusted) != 0
    }
}

impl Deserializer_LocalIsolate {
    #[inline(always)]
    pub unsafe fn InTrustedSection(this: *const Self) -> bool {
        ((*this).section_ & deserializer_local_isolate_section::kTrusted) != 0
    }
}

impl Deserializer_Isolate {
    #[inline(always)]
    pub unsafe fn InUntrustedSection(this: *const Self) -> bool { !Self::InTrustedSection(this) }
}

impl Deserializer_LocalIsolate {
    #[inline(always)]
    pub unsafe fn InUntrustedSection(this: *const Self) -> bool { !Self::InTrustedSection(this) }
}

// Do not collect any gc stats during deserialization since objects might
// be in an invalid state
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_Isolate_DisableGCStats {
    pub original_gc_stats_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_LocalIsolate_DisableGCStats {
    pub original_gc_stats_: u32,
}

impl Deserializer_Isolate_DisableGCStats {
    #[inline]
    pub unsafe fn new() -> Self {
        let this =
            Self { original_gc_stats_: __atomic_base_u32_0::to_u32(&raw const (*TracingFlags_gc_stats.p()).base.base) };
        atomic_u32::op_assign(TracingFlags_gc_stats.p(), 0);
        this
    }
}

impl Deserializer_LocalIsolate_DisableGCStats {
    #[inline]
    pub unsafe fn new() -> Self {
        let this =
            Self { original_gc_stats_: __atomic_base_u32_0::to_u32(&raw const (*TracingFlags_gc_stats.p()).base.base) };
        atomic_u32::op_assign(TracingFlags_gc_stats.p(), 0);
        this
    }
}

impl Deserializer_Isolate_DisableGCStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        atomic_u32::op_assign(TracingFlags_gc_stats.p(), (*this).original_gc_stats_);
    }
}

impl Deserializer_LocalIsolate_DisableGCStats {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        atomic_u32::op_assign(TracingFlags_gc_stats.p(), (*this).original_gc_stats_);
    }
}

pub type DeserializingUserCodeOption = i32;
pub mod deserializing_user_code_option {
    pub const kNotDeserializingUserCode: i32 = 0;
    pub const kIsDeserializingUserCode: i32 = 1;
}

// Used to insert a deserialized internalized string into the string table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKey {
    pub base: StringTableKey,
    pub string_: DirectHandle_InternalizedString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKey_vtable {
    pub destroy: unsafe fn(*mut StringTableInsertionKey),
    pub delete: unsafe fn(*mut StringTableInsertionKey),
    pub IsThinString: unsafe fn(*mut StringTableInsertionKey) -> bool,
    pub UnwrapThinString: unsafe fn(*mut StringTableInsertionKey) -> Tagged_InternalizedString,
}

pub static StringTableInsertionKey_VTABLE: rt::Const<(rt::VTable<StringTableInsertionKey_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringTableInsertionKey_vtable {
            destroy: StringTableInsertionKey::dtor,
            delete: |p0| unsafe {
                StringTableInsertionKey::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsThinString: |p0| unsafe { StringTableKey::IsThinString(p0 as *mut StringTableKey) },
            UnwrapThinString: |p0| unsafe { StringTableKey::UnwrapThinString(p0 as *mut StringTableKey) },
        },
    },));

impl StringTableInsertionKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringTableKey::dtor(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_InternalizedString {
        (*this).string_
    }
}
