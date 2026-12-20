// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/deserializer.cc, src/snapshot/deserializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ExternalPointerTag, IsManagedExternalPointerType, TagRange, WrappedIterator_8a29, WrappedIterator_c5c2,
    kExternalPointerNullTag, kNullAddress, kNullExternalPointerHandle,
};
use crate::include::v8_primitive::String__ExternalStringResourceBase;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_BackingStore_43bf7, op_eq};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__utility::exchange::__Cr_exchange_T_T_42_dec93;
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_pair_u32_UnresolvedForwardRef_55b09,
    __Cr_pair_u32_UnresolvedForwardRef_a616e, pair,
};
use crate::lib::__vector::vector::{
    __Cr_vector_UnresolvedForwardRef_42873, __Cr_vector_UnresolvedForwardRef_b43bc, __Cr_vector_a38e9,
    __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5, __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a,
    __Cr_vector_shared_ptr_BackingStore_ac584, vector_1b58, vector_Handle_HeapObject, vector_JSDispatchHandle,
    vector_ReadOnlyPage_ptr, vector_Tagged_Object,
};
use crate::lib::span::__Cr_span_af3c9;
use crate::opaque::{
    HasGuardRegionsTag, InSharedSpaceTag, InitializedFlagTag, JSDispatchHandleAliasTag, ResizableFlagTag, SharedFlagTag,
};
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, GarbageCollector, HeapObjectReferenceType,
    IsSharedAllocationType, allocation_type, heap_object_reference_type, kCppHeapPointerSlotSize, kDontThrow,
    kExternalPointerSlotSize, kNullJSDispatchHandle, kNullJSDispatchHandle_, kObjectAlignmentBits, kSystemPointerSize,
    kTaggedAligned, kTaggedSize, script_event_type,
};
use crate::src::copies::base::logging::{CmpEQImpl_5604, CmpLTImpl_u32_i32, CmpLTImpl_u32_u32, CmpLTImpl_u32_usize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, direct_handle_HeapObject, direct_handle_HeapObject_LocalIsolate_ptr,
    direct_handle_T_LocalIsolate_ptr_145, handle_HeapObject, handle_HeapObject_LocalIsolate_ptr,
    indirect_handle_Isolate_ptr, indirect_handle_LocalIsolate_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::tracing_flags::TracingFlags_gc_stats;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::backing_store::{BackingStore, wasm_memory_flag};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TrustedCast_Tagged_HeapObject, internal_Cast_T_SourceLocation_520_00f89,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Is_T_202_26b05, internal_TrustedCast_T_SourceLocation_390_5e17d,
    internal_TrustedCast_T_SourceLocation_390_77a4d, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::hash_table::{EphemeronHashTable, HashTable_0777_kElementsStartOffset_};
use crate::src::objects::heap_object::{HeapObject, IsEphemeronHashTable, IsSharedFunctionInfo_Tagged_HeapObject};
use crate::src::objects::instance_type::{
    InstanceType, IsAccessorInfo_InstanceType, IsCode_InstanceType, IsExternalString_InstanceType,
    IsFunctionTemplateInfo_InstanceType, IsInstructionStream_InstanceType, IsInterceptorInfo_InstanceType,
    IsInternalizedString_InstanceType, IsJSArrayBuffer_InstanceType, IsJSDataView_InstanceType, IsJSDate_InstanceType,
    IsJSRabGsabDataView_InstanceType, IsJSReceiver_InstanceType, IsJSTypedArray_InstanceType, IsMap_InstanceType,
    IsNativeContext_InstanceType, IsScript_InstanceType, IsSharedFunctionInfo_InstanceType, IsString_InstanceType,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::map::{ExtendedMap, ExtendedMap_BitsEx, Map};
use crate::src::objects::maybe_object::ClearedValue;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    FastInReadOnlySpaceOrSmallSmi_Tagged_MaybeObject, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER,
    WriteBarrierMode, kVariableSizeSentinel,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullMaybeObjectSlot, FullObjectSlot, MemsetTagged_T, SlotBase_CompressedMaybeObjectSlot_u32_4,
    SlotBase_FullMaybeObjectSlot_usize_8, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalString, ExternalStringResourceWrapper, InternalizedString, SharedStringAccessGuardIfNeeded, String_,
};
use crate::src::objects::string_table::{StringTable, StringTableKey};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_HeapObjectReference, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::ShortPrint__IO_FILE_ptr;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::HeapObjectReference;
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

// Has to be the last include (doesn't have include guards)

/// A SlotAccessor for a slot in a HeapObject, which abstracts the slot
/// operations done by the deserializer in a way which is GC-safe. In particular,
/// rather than an absolute slot address, this accessor holds a Handle to the
/// HeapObject, which is updated if the HeapObject moves.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHeapObject {
    pub object_: Handle<HeapObject>,
    pub offset_: i32,
}

impl SlotAccessorForHeapObject {
    #[inline]
    pub unsafe fn ForSlotIndex(object: Handle<HeapObject>, index: i32) -> Self {
        Self::new(object, index.wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn ForSlotOffset(object: Handle<HeapObject>, offset: i32) -> Self { Self::new(object, offset) }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot {
        HeapObject::RawMaybeWeakField(self.object_.internal_op_arrow_const_3ce6b().op_arrow(), self.offset_)
    }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        HeapObject::RawExternalPointerField(
            self.object_.internal_op_arrow_const_3ce6b().op_arrow(),
            self.offset_,
            TagRange::new(tag),
        )
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<HeapObject> { self.object_ }

    #[inline]
    pub unsafe fn offset(self) -> i32 { self.offset_ }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn Write(
        this: *mut Self,
        value: Tagged_MaybeObject,
        slot_offset: i32,
        mut mode: WriteBarrierMode,
    ) -> i32 {
        let current_slot = (*this).slot().base.internal_op_add_u32_const_28566(slot_offset as u32);
        current_slot.Relaxed_Store(value);
        if mode != SKIP_WRITE_BARRIER && FastInReadOnlySpaceOrSmallSmi_Tagged_MaybeObject(value) {
            // TODO(jgruber): Remove this once WriteBarrier::ForValue() contains the
            // same check.
            mode = SKIP_WRITE_BARRIER;
        }
        WriteBarrier::ForValue_MaybeObject((*this).object_.internal_op_deref_const_34859(), current_slot, value, mode);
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
            Tagged_MaybeObject::internal_new_T_674_85e65::<HeapObjectReference>(
                Tagged_HeapObjectReference::new_HeapObject_HeapObjectReferenceType(value, ref_type),
            ),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write_Tagged_HeapObject(this, value.internal_op_deref_const_e170f(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        // Only ExposedTrustedObjects can be referenced via indirect pointers, so
        // we must have one of these objects here. See the comments in
        // trusted-object.h for more details.
        let object = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(value, SourceLocation::CurrentIfDebug());
        let instance_type = Map::instance_type(HeapObject::map(value.op_arrow()).op_arrow());
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InAnySharedSpace(value));
        let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
        let dest = HeapObject::RawTrustedPointerField(
            (*this).object_.internal_op_arrow_const_3ce6b().op_arrow(),
            (*this).offset_,
            TagRange::new(tag),
        );
        dest.store(object);
        WriteBarrier::ForTrustedPointer((*this).object_.internal_op_deref_const_34859(), dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerTo(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(
            (*this).object_.internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        let dest = TrustedObject::RawProtectedPointerField(host.op_arrow(), (*this).offset_);
        dest.base.store(Tagged_Object::new_TaggedImpl_1_usize(value.base.base));
        WriteBarrier::ForProtectedPointer(host, dest, value, mode);
        1
    }

    #[inline]
    pub unsafe fn new(object: Handle<HeapObject>, offset: i32) -> Self { Self { object_: object, offset_: offset } }
}

/// A SlotAccessor for absolute full slot addresses.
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
    pub unsafe fn object(self) -> Handle<HeapObject> { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn offset(self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// Writes the given value to this slot, with an offset (e.g. for repeat
    /// writes). Returns the number of slots written (which is one).
    #[inline]
    pub unsafe fn Write(this: *mut Self, value: Tagged_MaybeObject, slot_offset: i32, mode: WriteBarrierMode) -> i32 {
        let current_slot = (*this).slot().base.internal_op_add_u32_const_ef7a4(slot_offset as u32);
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
            Tagged_MaybeObject::internal_new_T_674_85e65::<HeapObjectReference>(
                Tagged_HeapObjectReference::new_HeapObject_HeapObjectReferenceType(value, ref_type),
            ),
            slot_offset,
            mode,
        )
    }

    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        Self::Write_Tagged_HeapObject(this, value.internal_op_deref_const_e170f(), ref_type, slot_offset, mode)
    }

    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerTo(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// A SlotAccessor for creating a Handle, which saves a Handle allocation when
/// a Handle already exists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotAccessorForHandle<IsolateT> {
    pub handle_: *mut DirectHandle<HeapObject>,
    pub isolate_: *mut IsolateT,
}

impl<IsolateT: Copy> SlotAccessorForHandle<IsolateT> {
    #[inline]
    pub unsafe fn new(handle: *mut DirectHandle<HeapObject>, isolate: *mut IsolateT) -> Self {
        Self { handle_: handle, isolate_: isolate }
    }

    #[inline]
    pub unsafe fn slot(self) -> CompressedMaybeObjectSlot { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn external_pointer_slot(self, tag: ExternalPointerTag) -> ExternalPointerSlot {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn object(self) -> Handle<HeapObject> { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn offset(self) -> i32 { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn Write(this: *mut Self, value: Tagged_MaybeObject, slot_offset: i32, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Write_DirectHandle_HeapObject(
        this: *mut Self,
        value: DirectHandle<HeapObject>,
        ref_type: HeapObjectReferenceType,
        slot_offset: i32,
        mode: WriteBarrierMode,
    ) -> i32 {
        *(*this).handle_ = value;
        1
    }

    #[inline]
    pub unsafe fn WriteTrustedPointerTo(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn WriteProtectedPointerTo(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) -> i32 {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl SlotAccessorForHandle<Isolate> {
    #[inline]
    pub unsafe fn internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_51fb5(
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

impl SlotAccessorForHandle<LocalIsolate> {
    #[inline]
    pub unsafe fn internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_d6ec3(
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

impl Deserializer<Isolate> {
    pub unsafe fn WriteHeapPointer_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle<Isolate>,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_ReferenceDescriptor<Isolate>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle::<Isolate>::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHandle::<Isolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_51fb5(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    #[inline]
    pub unsafe fn internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32 {
        let mut managed_resource: *mut ExternalPointerTable_ManagedResource =
            std::ptr::null_mut::<ExternalPointerTable_ManagedResource>();
        let mut owning_table: *mut ExternalPointerTable = std::ptr::null_mut::<ExternalPointerTable>();
        let mut original_handle = kNullExternalPointerHandle;
        if IsManagedExternalPointerType(TagRange::new(tag)) {
            // This can currently only happen during snapshot stress mode as we cannot
            // normally serialized managed resources. In snapshot stress mode, the new
            // isolate will be destroyed and the old isolate (really, the old isolate's
            // external pointer table) therefore effectively retains ownership of the
            // resource. As such, we need to save and restore the relevant fields of
            // the external resource. Once the external pointer table itself destroys
            // the managed resource when freeing the corresponding table entry, this
            // workaround can be removed again.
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
                IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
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

    /// Create a deserializer from a snapshot byte source.
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        untrusted_payload: base_Vector_d161b<u8>,
        trusted_payload: base_Vector_d161b<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: Deserializer_SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = &raw const Deserializer_Isolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).attached_objects_ = DirectHandleVector::<HeapObject>::new_T::<Isolate>(isolate);
        (*this).source_ = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number_ = magic_number;
        (*this).new_maps_ = DirectHandleVector::<Map>::new_T::<Isolate>(isolate);
        (*this).new_instruction_stream_objects_ = DirectHandleVector::<InstructionStream>::new_T::<Isolate>(isolate);
        (*this).accessor_infos_ = DirectHandleVector::<AccessorInfo>::new_T::<Isolate>(isolate);
        (*this).interceptor_infos_ = DirectHandleVector::<InterceptorInfo>::new_T::<Isolate>(isolate);
        (*this).function_template_infos_ = DirectHandleVector::<FunctionTemplateInfo>::new_T::<Isolate>(isolate);
        (*this).new_scripts_ = DirectHandleVector::<Script>::new_T::<Isolate>(isolate);
        (*this).new_exposed_trusted_objects_ = DirectHandleVector::<ExposedTrustedObject>::new_T::<Isolate>(isolate);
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
        (*this).to_rehash_ = DirectHandleVector::<HeapObject>::new_T::<Isolate>(isolate);
        (*this).no_gc_stats_ = Deserializer_DisableGCStats::<Isolate>::new();
        (*this).depth_ = 0;
        Isolate::RegisterDeserializerStarted(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // kEmptyBackingStoreRefSentinel) in a deserialized object requiring fix-up.
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_T_8df2d(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_2f63b()).0,
        );
        vector_Handle_HeapObject::__Cr_reserve_usize_4df19(&raw mut (*this).back_refs_, 2048);
        vector_JSDispatchHandle::__Cr_reserve_usize_4df19(&raw mut (*this).js_dispatch_entries_, 512);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3((*this).magic_number_, SerializedData::kMagicNumber);
        rt::check!(_cmp, V8_Fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn internal_Rehash_dc94b(this: *mut Self) {
        let mut begin_1 = DirectHandleVector::<HeapObject>::begin(&raw mut (*this).to_rehash_);
        let end_1 = DirectHandleVector::<HeapObject>::end(&raw mut (*this).to_rehash_);
        while !WrappedIterator_8a29::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let item = *begin_1.internal_op_deref_const_f1dff();
            HeapObject::RehashBasedOnMap_Isolate(
                item.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                Self::isolate(this),
            );
            WrappedIterator_8a29::internal_op_inc_44c09(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_dtor_3c613(this: *mut Self) {
        (*this).base.base.vptr = &raw const Deserializer_Isolate_VTABLE.0.0.slots as *const rt::Table;
        Isolate::RegisterDeserializerFinished((*this).isolate_);
        Deserializer_DisableGCStats::<Isolate>::dtor(&raw mut (*this).no_gc_stats_);
        DirectHandleVector::<HeapObject>::dtor(&raw mut (*this).to_rehash_);
        __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::__Cr_dtor_6810b(&raw mut (*this).trusted_export_refs_);
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).untrusted_back_refs_);
        vector_JSDispatchHandle::__Cr_dtor_6810b(&raw mut (*this).trusted_dispatch_handles_);
        vector_1b58::__Cr_dtor_6810b(&raw mut (*this).external_references_);
        __Cr_vector_UnresolvedForwardRef_42873::__Cr_dtor_6810b(&raw mut (*this).unresolved_forward_refs_);
        vector_JSDispatchHandle::__Cr_dtor_6810b(&raw mut (*this).js_dispatch_entries_);
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).back_refs_);
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_dtor_9a447(&raw mut (*this).backing_stores_);
        DirectHandleVector::<ExposedTrustedObject>::dtor(&raw mut (*this).new_exposed_trusted_objects_);
        DirectHandleVector::<Script>::dtor(&raw mut (*this).new_scripts_);
        DirectHandleVector::<FunctionTemplateInfo>::dtor(&raw mut (*this).function_template_infos_);
        DirectHandleVector::<InterceptorInfo>::dtor(&raw mut (*this).interceptor_infos_);
        DirectHandleVector::<AccessorInfo>::dtor(&raw mut (*this).accessor_infos_);
        DirectHandleVector::<InstructionStream>::dtor(&raw mut (*this).new_instruction_stream_objects_);
        DirectHandleVector::<Map>::dtor(&raw mut (*this).new_maps_);
        DirectHandleVector::<HeapObject>::dtor(&raw mut (*this).attached_objects_);
        SerializerDeserializer::dtor(this as *mut SerializerDeserializer);
    }

    /// This is called on the roots.  It is the driver of the deserialization
    /// process.  It is also called on the body of each function.
    pub unsafe fn internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::internal_ReadData_FullMaybeObjectSlot_FullMaybeObjectSlot_de885(
            this,
            FullMaybeObjectSlot::new_FullObjectSlot(start.base),
            FullMaybeObjectSlot::new_FullObjectSlot(end.base),
        );
    }

    pub unsafe fn internal_Synchronize_SyncTag_70fcf(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            Deserializer_Synchronize_expected,
            SnapshotByteSource::Get(&raw mut (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == source_.Get()");
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            let name: *const i8 = match tag {
                VisitorSynchronization::kBootstrapper => c"(Bootstrapper)".as_ptr(),
                VisitorSynchronization::kBuiltins => c"(Builtins)".as_ptr(),
                VisitorSynchronization::kClientHeap => c"(Client heap)".as_ptr(),
                VisitorSynchronization::kCodeFlusher => c"(Code flusher)".as_ptr(),
                VisitorSynchronization::kCompilationCache => c"(Compilation cache)".as_ptr(),
                VisitorSynchronization::kDebug => c"(Debugger)".as_ptr(),
                VisitorSynchronization::kExtensions => c"(Extensions)".as_ptr(),
                VisitorSynchronization::kEternalHandles => c"(Eternal handles)".as_ptr(),
                VisitorSynchronization::kExternalStringsTable => c"(External strings)".as_ptr(),
                VisitorSynchronization::kGlobalHandles => c"(Global handles)".as_ptr(),
                VisitorSynchronization::kHandleScope => c"(Handle scope)".as_ptr(),
                VisitorSynchronization::kIdentityMap => c"(Identity map)".as_ptr(),
                VisitorSynchronization::kMicroTasks => c"(Micro tasks)".as_ptr(),
                VisitorSynchronization::kReadOnlyRootList => c"(Read-only roots)".as_ptr(),
                VisitorSynchronization::kRelocatable => c"(Relocatable)".as_ptr(),
                VisitorSynchronization::kRetainMaps => c"(Retain maps)".as_ptr(),
                VisitorSynchronization::kSharedHeapObjectCache => c"(Shareable object cache)".as_ptr(),
                VisitorSynchronization::kSmiRootList => c"(Smi roots)".as_ptr(),
                VisitorSynchronization::kStackRoots => c"(Stack roots)".as_ptr(),
                VisitorSynchronization::kStartupObjectCache => c"(Startup object cache)".as_ptr(),
                VisitorSynchronization::kStringTable => c"(Internalized strings)".as_ptr(),
                VisitorSynchronization::kStrongRootList => c"(Strong root list)".as_ptr(),
                VisitorSynchronization::kStrongRoots => c"(Strong roots)".as_ptr(),
                VisitorSynchronization::kThreadManager => c"(Thread manager)".as_ptr(),
                VisitorSynchronization::kTracedHandles => c"(Traced handles)".as_ptr(),
                VisitorSynchronization::kWeakRoots => c"(Weak roots)".as_ptr(),
                VisitorSynchronization::kWriteBarrier => c"(Write barrier)".as_ptr(),
                _ => c"(!unknown!)".as_ptr(),
            };
            PrintF(c"Synchronize %d %s\n".as_ptr(), rt::va!(tag as i32, name));
        }
    }

    pub unsafe fn internal_DeserializeDeferredObjects_4284c(this: *mut Self) {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Deferred objects\n".as_ptr(), rt::va!());
        }
        let mut code = SnapshotByteSource::Get(&raw mut (*this).source_);
        while code != SerializerDeserializer::kSynchronize {
            let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(code);
            Self::internal_ReadObject_SnapshotSpace_e3f7e(this, space);
            code = SnapshotByteSource::Get(&raw mut (*this).source_);
        }
    }

    /// For code caches. The untrusted section has the root and is read first.
    pub unsafe fn internal_DeserializeUntrustedSection_200c6(this: *mut Self) -> DirectHandle<HeapObject> {
        Self::DeserializeFixedTrustedSection(this);
        let result = Self::internal_ReadObject_c7ca2(this);
        Self::internal_DeserializeDeferredObjects_4284c(this);
        result
    }

    pub unsafe fn internal_DeserializeTrustedSection_35061(this: *mut Self) {
        while SnapshotByteSource::Peek(&raw const (*this).source_) != SerializerDeserializer::kSynchronize {
            Self::internal_ReadObject_c7ca2(this);
            Self::internal_DeserializeDeferredObjects_4284c(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::Reset(&raw mut (*this).source_, (*this).trusted_payload_);
        (*this).section_ = deserializer_isolate_section::kTrusted;
        {
            rt::temp!(t_2, vector_Handle_HeapObject);
            rt::temp!(t_1, vector_Handle_HeapObject);
            __Cr_exchange_T_T_42_dec93::<Handle<HeapObject>>(t_1.p(), &raw mut (*this).back_refs_, {
                *t_2.p() = vector_Handle_HeapObject::new();
                t_2.live()
            });
            vector_Handle_HeapObject::__Cr_op_assign_T_3184f(&raw mut (*this).untrusted_back_refs_, t_1.live());
        }
        (*this).num_fixed_back_refs_ = 0;
        let mut trusted_exports = DirectHandleVector::<HeapObject>::new_T::<Isolate>(Self::isolate(this));
        let _trusted_exports = rt::guard(&raw mut trusted_exports);
        while SnapshotByteSource::Peek(&raw const (*this).source_) != SerializerDeserializer::kSynchronize {
            DirectHandleVector::<HeapObject>::push_back(
                &raw mut trusted_exports,
                Self::internal_ReadObject_c7ca2(this),
            );
        }
        let mut begin_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::begin(&raw mut (*this).trusted_export_refs_);
        let end_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_2e3d5::end(&raw mut (*this).trusted_export_refs_);
        while !__Cr_op_eq_T_T_bc68b::<__Cr_pair_u32_UnresolvedForwardRef_55b09>(begin_1, end_1) {
            let parts = begin_1.op_deref() as *const __Cr_pair_u32_UnresolvedForwardRef_55b09;
            let index = __Cr_get_T_604_b0417::<u32, Deserializer_UnresolvedForwardRef<Isolate>>(parts);
            let ref_ = __Cr_get_T_604_94f2d::<u32, Deserializer_UnresolvedForwardRef<Isolate>>(parts);
            Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
                this,
                SlotAccessorForHeapObject::ForSlotOffset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector::<HeapObject>::op_index(&raw mut trusted_exports, *index as usize))
                    .internal_op_deref_const_e170f(),
                (*ref_).descr,
                UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut __Cr_pair_u32_UnresolvedForwardRef_55b09>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_LogNewMapEvents_2ca80(this: *mut Self) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        let mut begin_1 = DirectHandleVector::<Map>::begin(&raw mut (*this).new_maps_);
        let end_1 = DirectHandleVector::<Map>::end(&raw mut (*this).new_maps_);
        while !WrappedIterator_c5c2::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let map = *begin_1.internal_op_deref_const_f1dff();
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapCreate(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    map.internal_op_deref_const_6bcd5(),
                );
            }
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapDetails(
                    Isolate::v8_file_logger(Self::isolate(this)),
                    map.internal_op_deref_const_6bcd5(),
                );
            }
            WrappedIterator_c5c2::internal_op_inc_44c09(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_LogScriptEvents_Tagged_Script_263f5(
        this: *mut Self,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) {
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

    pub unsafe fn internal_PostProcessExposedTrustedObjects_ab96b(this: *mut Self) {
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(Self::isolate(this)), c"PostProcessExposedTrustedObjects".as_ptr());
        let _zone = rt::guard(zone);
        let range_1 = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range_1.begin(), range_1.end()) {
            if internal_Is_T_202_26b05::<ExposedTrustedObject>(obj.internal_op_deref_const_6bcd5()) {
                let bytecode = internal_TrustedCast_T_SourceLocation_390_5e17d::<ExposedTrustedObject, BytecodeArray>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                BytecodeVerifier::Verify(
                    IsolateForSandbox::new_Isolate(Self::isolate(this)),
                    indirect_handle_Isolate_ptr::<BytecodeArray>(bytecode, Self::isolate(this)),
                    zone,
                );
            } else {
                ExposedTrustedObject::Publish(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Self::isolate(this),
                );
            }
        }
    }

    /// Should be called only on the main thread (not thread safe).
    pub unsafe fn internal_PostProcessNewJSReceiver_Tagged_Map_DirectHandle_JSReceiver_InstanceType_9528c(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        if IsJSDataView_InstanceType(instance_type) || IsJSRabGsabDataView_InstanceType(instance_type) {
            let data_view = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSDataViewOrRabGsabDataView>(
                obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            );
            let buffer = internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                JSArrayBufferView::buffer(data_view.op_arrow() as *const JSArrayBufferView),
                SourceLocation::CurrentIfDebug(),
            );
            if JSArrayBuffer::was_detached(buffer.op_arrow()) {
                // Directly set the data pointer to point to the EmptyBackingStoreBuffer.
                // Otherwise, we might end up setting it to EmptyBackingStoreBuffer() +
                // byte_offset() which would result in an invalid pointer.
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.op_arrow(),
                    Self::internal_main_thread_isolate_const_2c7a2(this),
                    EmptyBackingStoreBuffer(),
                );
            } else {
                let backing_store = JSArrayBuffer::backing_store(buffer.op_arrow());
                JSDataViewOrRabGsabDataView::set_data_pointer(
                    data_view.op_arrow(),
                    Self::internal_main_thread_isolate_const_2c7a2(this),
                    (backing_store as *mut u8)
                        .add(JSArrayBufferView::byte_offset(data_view.op_arrow() as *const JSArrayBufferView))
                        as *mut rt::c_void,
                );
            }
        } else if IsJSTypedArray_InstanceType(instance_type) {
            let typed_array = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSTypedArray>(
                obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            );
            let store_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
            // Note: ByteArray objects must not be deferred s.t. they are
            // available here for is_on_heap(). See also: CanBeDeferred.
            // Fixup typed array pointers.
            if JSTypedArray::is_on_heap(typed_array.op_arrow()) {
                JSTypedArray::InitOnHeapDataPtrAfterDeserialization(
                    typed_array.op_arrow(),
                    Self::internal_main_thread_isolate_const_2c7a2(this),
                );
            } else {
                let mut bs = Self::backing_store(this, store_index as usize);
                let _bs = rt::guard(&raw mut bs);
                if bs.__Cr_to_bool_const_8afed() && !BackingStore::buffer_start(bs.op_arrow()).is_null() {
                    JSTypedArray::SetOffHeapDataPtr(
                        typed_array.op_arrow(),
                        Self::internal_main_thread_isolate_const_2c7a2(this),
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
                        Self::internal_main_thread_isolate_const_2c7a2(this),
                        EmptyBackingStoreBuffer(),
                        0,
                    );
                }
            }
        } else if IsJSArrayBuffer_InstanceType(instance_type) {
            let buffer = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSArrayBuffer>(
                obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            );
            let store_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
            JSArrayBuffer::init_extension(buffer.op_arrow());
            if store_index == SerializerDeserializer::kEmptyBackingStoreRefSentinel {
                JSArrayBuffer::set_backing_store(
                    buffer.op_arrow(),
                    Self::internal_main_thread_isolate_const_2c7a2(this),
                    EmptyBackingStoreBuffer(),
                );
            } else {
                let mut bs = Self::backing_store(this, store_index as usize);
                let _bs_2 = rt::guard(&raw mut bs);
                let shared: StrongAlias<SharedFlagTag, bool> = if bs.__Cr_to_bool_const_8afed() {
                    BackingStore::is_shared(bs.op_arrow())
                } else {
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)
                };
                let resizable: StrongAlias<ResizableFlagTag, bool> = if bs.__Cr_to_bool_const_8afed() {
                    BackingStore::is_resizable_by_js(bs.op_arrow())
                } else {
                    StrongAlias::<ResizableFlagTag, bool>::base_new_T_68e01(false)
                };
                JSArrayBuffer::Setup(
                    buffer.op_arrow(),
                    shared,
                    resizable,
                    shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(bs),
                    Self::internal_main_thread_isolate_const_2c7a2(this),
                    JSArrayBuffer::views(buffer.op_arrow()),
                );
            }
        } else if IsJSDate_InstanceType(instance_type) {
            JSDate::UpdateFieldsAfterDeserialization(
                internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSDate>(
                    obj.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                Self::internal_main_thread_isolate_const_2c7a2(this),
            );
        }
    }

    /// Special handling for serialized code like hooking up internalized strings.
    pub unsafe fn internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_7c652(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut obj: Handle<HeapObject>,
        space: SnapshotSpace,
    ) {
        let raw_map = map.internal_op_deref_const_6bcd5();
        let instance_type = Map::instance_type(raw_map.op_arrow());
        let raw_obj = obj.internal_op_deref_const_34859();
        if Self::should_rehash(this) {
            if IsString_InstanceType(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                );
                Name::set_raw_hash_field(string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if space == snapshot_space::kReadOnlyHeap {
                    Self::PushObjectToRehash(this, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj));
                }
            } else if HeapObject::NeedsRehashing_InstanceType(raw_obj.op_arrow(), instance_type) {
                Self::PushObjectToRehash(this, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj));
            }
            if Self::deserializing_user_code(this) {
                if IsInternalizedString_InstanceType(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                        internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, InternalizedString>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    rt::local!(key, StringTableInsertionKey);
                    StringTableInsertionKey::ctor(
                        key,
                        Self::isolate(this),
                        string,
                        deserializing_user_code_option::kIsDeserializingUserCode,
                    );
                    let result = StringTable::LookupKey_StringTableInsertionKey_Isolate(
                        Isolate::string_table(Self::isolate(this)),
                        Self::isolate(this),
                        key,
                    )
                    .internal_op_deref_const_6bcd5();
                    if result.base.base.op_ne::<1>(raw_obj.base) {
                        String_::MakeThin_Isolate(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                                raw_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            Self::isolate(this),
                            result,
                        );
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        Handle::<HeapObject>::PatchValue_Tagged_HeapObject(&raw mut obj, result.base);
                    }
                    return;
                } else if IsScript_InstanceType(instance_type) {
                    DirectHandleVector::<Script>::push_back(
                        &raw mut (*this).new_scripts_,
                        DirectHandle::<Script>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                            HeapObject,
                            Script,
                        >(
                            obj, SourceLocation::CurrentIfDebug()
                        )),
                    );
                } else {
                    // We dont defer ByteArray because JSTypedArray needs the base_pointer
                    // ByteArray immediately if it's on heap.
                }
            }
        }
        if IsInstructionStream_InstanceType(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if Self::deserializing_user_code(this) {
                DirectHandleVector::<InstructionStream>::push_back(
                    &raw mut (*this).new_instruction_stream_objects_,
                    DirectHandle::<InstructionStream>::internal_new_T_674_f08ef(
                        internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, InstructionStream>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ),
                );
            }
        } else if IsCode_InstanceType(instance_type) {
            let code = TrustedCast_Tagged_HeapObject::<Code>(raw_obj, SourceLocation::CurrentIfDebug());
            if !Code::has_instruction_stream(code.op_arrow()) {
                Code::SetInstructionStartForOffHeapBuiltin(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
                    EmbeddedData::InstructionStartOf(
                        &EmbeddedData::FromBlob_Isolate_ptr(Self::internal_main_thread_isolate_const_2c7a2(this)),
                        Code::builtin_id(code.op_arrow()),
                    ),
                );
            } else {
                Code::UpdateInstructionStart(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
                    Code::instruction_stream(code.op_arrow()),
                );
            }
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // Reset the id to avoid collisions - it must be unique in this isolate.
            SharedFunctionInfo::set_unique_id(
                sfi.op_arrow(),
                Isolate::GetAndIncNextUniqueSfiId(Self::isolate(this)) as i32,
            );
        } else if IsMap_InstanceType(instance_type) {
            if (*v8_flags.p()).log_maps.to_bool() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                DirectHandleVector::<Map>::push_back(
                    &raw mut (*this).new_maps_,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        HeapObject,
                        Map,
                    >(
                        obj, SourceLocation::CurrentIfDebug()
                    )),
                );
            }
        } else if IsAccessorInfo_InstanceType(instance_type) {
            DirectHandleVector::<AccessorInfo>::push_back(
                &raw mut (*this).accessor_infos_,
                DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    AccessorInfo,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            );
        } else if IsInterceptorInfo_InstanceType(instance_type) {
            DirectHandleVector::<InterceptorInfo>::push_back(
                &raw mut (*this).interceptor_infos_,
                DirectHandle::<InterceptorInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    InterceptorInfo,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            );
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            DirectHandleVector::<FunctionTemplateInfo>::push_back(
                &raw mut (*this).function_template_infos_,
                DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FunctionTemplateInfo>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
            );
        } else if IsExternalString_InstanceType(instance_type) {
            PostProcessExternalString(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::internal_main_thread_isolate_const_2c7a2(this),
            );
        } else if IsJSReceiver_InstanceType(instance_type) {
            // PostProcessNewJSReceiver may trigger GC.
            Self::internal_PostProcessNewJSReceiver_Tagged_Map_DirectHandle_JSReceiver_InstanceType_9528c(
                this,
                raw_map,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    JSReceiver,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
                instance_type,
                space,
            );
            return;
        } else if IsNativeContext_InstanceType(instance_type) {
            let context = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<NativeContext>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            NativeContext::init_microtask_queue(
                context.op_arrow(),
                IsolateForPointerCompression::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
            Heap::AddToWeakNativeContextList(
                Isolate::heap(Self::internal_main_thread_isolate_const_2c7a2(this)),
                internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(context),
            );
        } else if IsScript_InstanceType(instance_type) {
            Self::internal_LogScriptEvents_Tagged_Script_263f5(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    obj.internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }

    pub unsafe fn internal_ReadObject_c7ca2(this: *mut Self) -> DirectHandle<HeapObject> {
        let mut ret_ = DirectHandle::<HeapObject>::new();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Self::ReadSingleBytecodeData_SlotAccessorForHandle_Isolate(
                this,
                SnapshotByteSource::Get(&raw mut (*this).source_),
                SlotAccessorForHandle::<Isolate>::new(&raw mut ret_, Self::isolate(this)),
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

    pub unsafe fn internal_ReadObject_SnapshotSpace_e3f7e(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        let map = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, Map>(
            Self::internal_ReadObject_c7ca2(this),
            SourceLocation::CurrentIfDebug(),
        );
        // Fixed-size objects don't serialize their size, see SerializePrologue.
        let instance_size_in_words =
            Map::instance_size_in_words(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let size_in_tagged: u32 = if instance_size_in_words == kVariableSizeSentinel {
            SnapshotByteSource::GetUint30(&raw mut (*this).source_)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(kTaggedSize as u32);
        let mut allocation = SpaceToAllocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::shared_string_table.to_bool() {
            let instance_type = Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if IsInternalizedString_InstanceType(instance_type) || String_::IsInPlaceInternalizable(instance_type) {
                allocation = FactoryBase::<Factory>::internal_RefineAllocationTypeForInPlaceInternalizableString_AllocationType_Tagged_Map_e822e(Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>, allocation, map.internal_op_deref_const_6bcd5());
            }
        }
        // Filling an object's fields can cause GCs and heap walks, so this object has
        // to be in a 'sufficiently initialised' state by the time the next allocation
        // can happen. For this to be the case, the object is carefully deserialized
        // as follows:
        //   * The space for the object is allocated.
        //   * The map is set on the object so that the GC knows what type the object
        //     has.
        //   * The rest of the object is filled with a fixed Smi value
        //     - This is a Smi so that tagged fields become initialized to a valid
        //       tagged value.
        //     - It's a fixed value, "Smi::uninitialized_deserialization_value()", so
        //       that we can DCHECK for it when reading objects that are assumed to be
        //       partially initialized objects.
        //   * The fields of the object are deserialized in order, under the
        //     assumption that objects are laid out in such a way that any fields
        //     required for object iteration (e.g. length fields) are deserialized
        //     before fields with objects.
        //     - We ensure this is the case by DCHECKing on object allocation that the
        //       previously allocated object has a valid size (see `Allocate`).

        let in_shared_space =
            StrongAlias::<InSharedSpaceTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation));
        let raw_obj = Self::internal_Allocate_AllocationType_u32_AllocationAlignment_efbd7(
            this,
            allocation,
            size_in_bytes,
            HeapObject::RequiredAlignment(in_shared_space, map.internal_op_deref_const_6bcd5()),
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw_obj.op_arrow(),
            (*this).isolate_,
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if IsSharedFunctionInfo_Tagged_HeapObject(raw_obj) {
            SharedFunctionInfo::set_age(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                0,
            );
        } else if IsEphemeronHashTable(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::VisitEphemeronHashTable.
            let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EphemeronHashTable>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            MemsetTagged_T::<CompressedObjectSlot>(
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<EphemeronHashTable>(
                        table,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    *HashTable_0777_kElementsStartOffset_.p(),
                )
                .base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value(),
                ),
                (size_in_bytes.wrapping_sub(*HashTable_0777_kElementsStartOffset_.p() as u32) / kTaggedSize as u32)
                    as usize,
            );
        }
        let obj = handle_HeapObject(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).back_refs_, obj);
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
        Self::internal_ReadData_Handle_HeapObject_i32_i32_5b9de(this, obj, 1, size_in_tagged as i32);
        Self::internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_7c652(
            this, map, obj, space,
        );
        obj
    }

    pub unsafe fn internal_ReadMetaMap_SnapshotSpace_2282e(
        this: *mut Self,
        space: SnapshotSpace,
    ) -> Handle<HeapObject> {
        let size_in_bytes = Map::kSize as u32;
        let size_in_tagged = size_in_bytes / kTaggedSize as u32;
        let instance_type = SnapshotByteSource::GetUint30(&raw mut (*this).source_) as InstanceType;
        let raw_obj = Self::internal_Allocate_AllocationType_u32_AllocationAlignment_efbd7(
            this,
            SpaceToAllocation(space),
            size_in_bytes,
            kTaggedAligned,
        );
        HeapObject::set_map_after_allocation::<Isolate>(
            raw_obj.op_arrow(),
            (*this).isolate_,
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(raw_obj),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        let obj = handle_HeapObject(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).back_refs_, obj);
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
        // Set the instance-type manually, to allow backrefs to read it.
        Map::set_instance_type(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj.internal_op_deref_const_34859()).op_arrow(),
            instance_type,
        );
        Self::internal_ReadData_Handle_HeapObject_i32_i32_5b9de(this, obj, 1, size_in_tagged as i32);
        Self::internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_7c652(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Map>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )),
            obj,
            space,
        );
        obj
    }

    pub unsafe fn ReadRepeatedRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle<Isolate>,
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
            SlotAccessorForHandle::<Isolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_51fb5(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_e1480(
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

    pub unsafe fn internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_94e47(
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

    // clang-format on

    /// Fills in a heap object's data from start to end (exclusive). Start and end
    /// are slot indices within the object.
    pub unsafe fn internal_ReadData_Handle_HeapObject_i32_i32_5b9de(
        this: *mut Self,
        object: Handle<HeapObject>,
        start_slot_index: i32,
        end_slot_index: i32,
    ) {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            current = current.wrapping_add(
                Self::internal_ReadSingleBytecodeData_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1076_5ce7a(
                    this,
                    data,
                    SlotAccessorForHeapObject::ForSlotIndex(object, current),
                ),
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(current, end_slot_index);
        rt::check!(_cmp, V8_Fatal, c"current == end_slot_index");
    }

    /// Fills in a contiguous range of full object slots (e.g. root pointers) from
    /// start to end (exclusive).
    pub unsafe fn internal_ReadData_FullMaybeObjectSlot_FullMaybeObjectSlot_de885(
        this: *mut Self,
        start: FullMaybeObjectSlot,
        end: FullMaybeObjectSlot,
    ) {
        let mut current = start;
        while current.base.op_lt(end.base) {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            SlotBase_FullMaybeObjectSlot_usize_8::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut current.base,
                Self::internal_ReadSingleBytecodeData_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1076_cae04(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = CmpEQImpl_5604(current, end);
        rt::check!(_cmp, V8_Fatal, c"current == end");
    }

    /// Helper for ReadData which reads the given bytecode and fills in some heap
    /// data into the given slot. May fill in zero or multiple slots, so it returns
    /// the number of slots filled.
    pub unsafe fn ReadSingleBytecodeData_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_SlotAccessorForHandle_Isolate(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref(this, data, slot_accessor),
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
                return Self::ReadExtendedMapBitfieldEx(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::internal_ReadOffHeapBackingStore_u8_T_1485_f6381::<SlotAccessorForHandle<Isolate>>(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix::<SlotAccessorForHandle<Isolate>>(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix::<SlotAccessorForHandle<Isolate>>(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry::<{ deserializer_isolate_section::kTrusted }>(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix::<
                    SlotAccessorForHandle<Isolate>,
                    { deserializer_isolate_section::kTrusted },
                >(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => {
                return Self::ReadUntrustedRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_SlotAccessorForHandle_Isolate(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData(this, data, slot_accessor);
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
                return Self::ReadFixedBackref(this, data, slot_accessor);
            }
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadSingleBytecodeData_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1076_5ce7a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::internal_ReadNewObject_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1194_764f9(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kReadOnlyHeapRef => return Self::internal_ReadReadOnlyHeapRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1248_f2fee(this, data, slot_accessor),
            SerializerDeserializer::kRootArray => return Self::internal_ReadRootArray_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1276_186b5(this, data, slot_accessor),
            SerializerDeserializer::kStartupObjectCache => return Self::internal_ReadStartupObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1298_a4815(this, data, slot_accessor),
            SerializerDeserializer::kSharedHeapObjectCache => return Self::internal_ReadSharedHeapObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1318_c8be2(this, data, slot_accessor),
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => return Self::internal_ReadNewMetaMap_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1334_0caae(this, data, slot_accessor),
            SerializerDeserializer::kExtendedMapBitFieldEx => return Self::ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => return Self::internal_ReadExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1351_8ac7d(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedRawExternalReference => return Self::internal_ReadRawExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1371_b2288(this, data, slot_accessor),
            SerializerDeserializer::kAttachedReference => return Self::ReadAttachedReference_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => return Self::ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kResolvePendingForwardRef => return Self::ReadResolvePendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => return Self::internal_ReadVariableRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1470_a421e(this, data, slot_accessor),
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => return Self::internal_ReadOffHeapBackingStore_u8_T_1485_f6381::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => return Self::internal_ReadApiReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1519_472bf(this, data, slot_accessor),
            SerializerDeserializer::kExternalStringResource => return Self::ReadExternalStringResource_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kClearedWeakReference => return Self::ReadClearedWeakReference_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kWeakPrefix => return Self::ReadWeakPrefix::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedPointerPrefix => return Self::ReadTrustedPointerPrefix::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kInitializeSelfTrustedPointer => return Self::internal_ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1630_67313(this, data, slot_accessor),
            SerializerDeserializer::kAllocateJSDispatchEntry => return Self::internal_ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1653_96129(this, data, slot_accessor),
            SerializerDeserializer::kJSDispatchEntry => return Self::ReadJSDispatchEntry_SlotAccessorForHeapObject::<{ deserializer_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kProtectedPointerPrefix => return Self::ReadProtectedPointerPrefix::<SlotAccessorForHeapObject, { deserializer_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => return Self::internal_ReadTrustedExternalRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1749_2d772(this, data, slot_accessor),
            SerializerDeserializer::kRegisterFixedBackref => return Self::ReadRegisterFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => return Self::internal_ReadRootArrayConstants_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1813_13e80(this, data, slot_accessor),
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => return Self::ReadFixedRawData_SlotAccessorForHeapObject(this, data, slot_accessor),
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => return Self::internal_ReadFixedRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1886_14b0e(this, data, slot_accessor),
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195 | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229 | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246 | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => return Self::ReadFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadSingleBytecodeData_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1076_cae04(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::internal_ReadNewObject_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1194_1eefe(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kReadOnlyHeapRef => return Self::internal_ReadReadOnlyHeapRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1248_b84ed(this, data, slot_accessor),
            SerializerDeserializer::kRootArray => return Self::internal_ReadRootArray_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1276_485d4(this, data, slot_accessor),
            SerializerDeserializer::kStartupObjectCache => return Self::internal_ReadStartupObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1298_67e73(this, data, slot_accessor),
            SerializerDeserializer::kSharedHeapObjectCache => return Self::internal_ReadSharedHeapObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1318_7f5cc(this, data, slot_accessor),
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => return Self::internal_ReadNewMetaMap_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1334_891ab(this, data, slot_accessor),
            SerializerDeserializer::kExtendedMapBitFieldEx => return Self::ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => return Self::internal_ReadExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1351_6181a(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedRawExternalReference => return Self::internal_ReadRawExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1371_d7d48(this, data, slot_accessor),
            SerializerDeserializer::kAttachedReference => return Self::ReadAttachedReference_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => return Self::ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kResolvePendingForwardRef => return Self::ReadResolvePendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => return Self::internal_ReadVariableRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1470_d5163(this, data, slot_accessor),
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => return Self::internal_ReadOffHeapBackingStore_u8_T_1485_f6381::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => return Self::internal_ReadApiReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1519_b3b54(this, data, slot_accessor),
            SerializerDeserializer::kExternalStringResource => return Self::ReadExternalStringResource_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kClearedWeakReference => return Self::ReadClearedWeakReference_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kWeakPrefix => return Self::ReadWeakPrefix::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedPointerPrefix => return Self::ReadTrustedPointerPrefix::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kInitializeSelfTrustedPointer => return Self::internal_ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1630_269c4(this, data, slot_accessor),
            SerializerDeserializer::kAllocateJSDispatchEntry => return Self::internal_ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1653_e6c38(this, data, slot_accessor),
            SerializerDeserializer::kJSDispatchEntry => return Self::ReadJSDispatchEntry_SlotAccessorForRootSlots::<{ deserializer_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kProtectedPointerPrefix => return Self::ReadProtectedPointerPrefix::<SlotAccessorForRootSlots, { deserializer_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => return Self::internal_ReadTrustedExternalRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1749_1e840(this, data, slot_accessor),
            SerializerDeserializer::kRegisterFixedBackref => return Self::ReadRegisterFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => return Self::internal_ReadRootArrayConstants_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1813_608be(this, data, slot_accessor),
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => return Self::ReadFixedRawData_SlotAccessorForRootSlots(this, data, slot_accessor),
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => return Self::internal_ReadFixedRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1886_0c3ad(this, data, slot_accessor),
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195 | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229 | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246 | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => return Self::ReadFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadNewObject_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_e3f7e(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer(this, slot_accessor, heap_object, descr, UPDATE_WRITE_BARRIER)
    }

    pub unsafe fn internal_ReadNewObject_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1194_764f9(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_e3f7e(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadNewObject_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1194_1eefe(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_e3f7e(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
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

    pub unsafe fn internal_ReadReadOnlyHeapRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1248_f2fee(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadReadOnlyHeapRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1248_b84ed(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArray_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                Isolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn internal_ReadRootArray_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1276_186b5(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                Isolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn internal_ReadRootArray_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1276_485d4(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                Isolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadStartupObjectCache_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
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

    pub unsafe fn internal_ReadStartupObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1298_a4815(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadStartupObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1298_67e73(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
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

    pub unsafe fn internal_ReadSharedHeapObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1318_c8be2(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadSharedHeapObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1318_7f5cc(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_2c7a2(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_2282e(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHandle::<Isolate>::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadNewMetaMap_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1334_0caae(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_2282e(this, space),
        );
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

    pub unsafe fn internal_ReadNewMetaMap_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1334_891ab(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_2282e(this, space),
        );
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

    pub unsafe fn ReadExternalReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_fbbfe(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1351_8ac7d(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_fbbfe(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1351_6181a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_fbbfe(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadRawExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1371_b2288(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadRawExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1371_d7d48(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadVariableRepeatRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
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

    pub unsafe fn internal_ReadVariableRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1470_a421e(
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
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_e1480(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadVariableRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1470_d5163(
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
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_94e47(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadApiReference_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_2ef9a(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadApiReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1519_472bf(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_2ef9a(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadApiReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1519_b3b54(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_2ef9a(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadExternalStringResource_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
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
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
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
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource_SlotAccessorForRootSlots(this, slot_accessor, reference_id)
    }

    /// Stores a new cppgc wrapper of the resource (an API reference) in the slot.
    pub unsafe fn WriteExternalStringResource_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        slot_accessor: SlotAccessorForHandle<Isolate>,
        reference_id: u32,
    ) -> i32 {
        let api_references = Isolate::api_external_references(Self::internal_main_thread_isolate_const_2c7a2(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::internal_main_thread_isolate_const_2c7a2(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    slot_accessor.object().internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            IsolateForPointerCompression::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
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
        let api_references = Isolate::api_external_references(Self::internal_main_thread_isolate_const_2c7a2(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::internal_main_thread_isolate_const_2c7a2(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    slot_accessor.object().internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            IsolateForPointerCompression::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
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
        let api_references = Isolate::api_external_references(Self::internal_main_thread_isolate_const_2c7a2(this));
        rt::check!(!api_references.is_null(), V8_Fatal, c"No external references provided via API");
        let resource =
            *api_references.offset(reference_id as isize) as usize as *mut String__ExternalStringResourceBase;
        // Allocating the cppgc wrapper may trigger a GC. This is safe here: the map,
        // hash and length are already deserialized, and the resource slots still
        // hold the null handles pre-filled by ReadObject().
        let wrapper = ExternalStringResourceWrapper::New(Self::internal_main_thread_isolate_const_2c7a2(this));
        ExternalStringResourceWrapper::SetResource(wrapper, resource);
        // resource_data_ is set up in PostProcessExternalString().
        CppHeapObjectWrapper::SetCppHeapWrappable(
            &mut CppHeapObjectWrapper::new_Tagged_ExternalString(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    slot_accessor.object().internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
            IsolateForPointerCompression::new_Isolate(Self::internal_main_thread_isolate_const_2c7a2(this)),
            wrapper as *mut rt::c_void,
            kExternalStringResourceTag,
        );
        kCppHeapPointerSlotSize / kTaggedSize
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn internal_ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1630_67313(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn internal_ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1630_269c4(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_c7ca2(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn internal_ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1653_96129(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_c7ca2(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn internal_ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1653_e6c38(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_c7ca2(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = Isolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            Factory::NewJSDispatchHandle(Isolate::factory(Self::isolate(this)), parameter_count as u16, code, space);
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn ReadUntrustedRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHandle_Isolate(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize))
                .internal_op_deref_const_34859(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadTrustedExternalRef_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_2ef9a(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_2c7a2(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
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
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_2c7a2(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadTrustedExternalRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1749_2d772(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_2ef9a(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_2c7a2(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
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
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_2c7a2(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadTrustedExternalRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1749_1e840(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_2ef9a(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_2c7a2(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_9e871(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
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
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_2c7a2(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle = Factory::NewJSDispatchHandle(
                        Isolate::factory(Self::isolate(this)),
                        parameter_count,
                        code,
                        Isolate::GetJSDispatchTableSpaceFor(
                            Self::isolate(this),
                            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadRootArrayConstants_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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
        SlotAccessorForHandle::<Isolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_51fb5(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadRootArrayConstants_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1813_13e80(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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

    pub unsafe fn internal_ReadRootArrayConstants_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1813_608be(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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

    pub unsafe fn ReadFixedRepeatRoot_SlotAccessorForHandle_Isolate(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<Isolate>,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_SlotAccessorForHandle_Isolate(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadFixedRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1886_14b0e(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_e1480(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadFixedRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1886_0c3ad(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_94e47(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    /// A helper function for ReadData for reading external references.
    #[inline]
    pub unsafe fn internal_ReadExternalReferenceCase_fbbfe(this: *mut Self) -> usize {
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        ExternalReferenceTable::address(
            Isolate::external_reference_table(Self::internal_main_thread_isolate_const_2c7a2(this)),
            reference_id,
        )
    }

    pub unsafe fn internal_GetApiReferenceAddress_u32_2ef9a(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::internal_main_thread_isolate_const_2c7a2(this)).is_null() {
            return *Isolate::api_external_references(Self::internal_main_thread_isolate_const_2c7a2(this))
                .offset(reference_id as isize) as usize;
        }
        rt::fn_address(NoExternalReferencesCallback as unsafe fn())
    }

    pub unsafe fn internal_Allocate_AllocationType_u32_AllocationAlignment_efbd7(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!Self::InUntrustedSection::<{ deserializer_isolate_section::kTrusted }>(this) || (allocation == allocation_type::kOld || allocation == allocation_type::kSharedOld), V8_Fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
        let obj = HeapObject::FromAddress(Heap::AllocateRawOrFail(
            Isolate::heap(Self::isolate(this)),
            size as i32,
            allocation,
            allocation_origin::kRuntime,
            alignment,
        ));
        obj
    }

    #[inline]
    pub unsafe fn internal_main_thread_isolate_const_2c7a2(this: *const Self) -> *mut Isolate {
        Isolate::AsIsolate((*this).isolate_)
    }
}

impl<IsolateT: Copy> Deserializer<IsolateT> {
    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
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

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForRootSlots::Write_Tagged_HeapObject(&raw mut slot_accessor, heap_object, descr.type_, 0, mode)
        }
    }

    pub unsafe fn WriteHeapPointer(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle<IsolateT>,
        heap_object: DirectHandle<HeapObject>,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle::<IsolateT>::WriteTrustedPointerTo(
                &raw mut slot_accessor,
                heap_object.internal_op_deref_const_e170f(),
                mode,
            )
        } else if descr.is_protected_pointer {
            SlotAccessorForHandle::<IsolateT>::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_Tagged_HeapObject::<TrustedObject>(
                    heap_object.internal_op_deref_const_e170f(),
                    SourceLocation::CurrentIfDebug(),
                ),
                mode,
            )
        } else {
            SlotAccessorForHandle::<IsolateT>::Write_DirectHandle_HeapObject(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    pub unsafe fn WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHeapObject,
        heap_object: DirectHandle<HeapObject>,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHeapObject::WriteTrustedPointerTo(
                &raw mut slot_accessor,
                heap_object.internal_op_deref_const_e170f(),
                mode,
            )
        } else if descr.is_protected_pointer {
            SlotAccessorForHeapObject::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_Tagged_HeapObject::<TrustedObject>(
                    heap_object.internal_op_deref_const_e170f(),
                    SourceLocation::CurrentIfDebug(),
                ),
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

    pub unsafe fn WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForRootSlots,
        heap_object: DirectHandle<HeapObject>,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForRootSlots::WriteTrustedPointerTo(
                &raw mut slot_accessor,
                heap_object.internal_op_deref_const_e170f(),
                mode,
            )
        } else if descr.is_protected_pointer {
            SlotAccessorForRootSlots::WriteProtectedPointerTo(
                &raw mut slot_accessor,
                TrustedCast_Tagged_HeapObject::<TrustedObject>(
                    heap_object.internal_op_deref_const_e170f(),
                    SourceLocation::CurrentIfDebug(),
                ),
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

    pub unsafe fn DeserializeFixedTrustedSection(this: *mut Self) {
        // The trusted section starts with the external references that the untrusted
        // section refers to by index.
        let mut table = SnapshotByteSource::new((*this).trusted_payload_);
        let count = SnapshotByteSource::GetUint30(&raw mut table);
        base_Vector_d161b::<u8>::op_add_assign(
            &raw mut (*this).trusted_payload_,
            SnapshotByteSource::position(&raw const table),
        );
        let entries =
            __Cr_span_af3c9::<DiscriminatedUnion_f0d8, *const DiscriminatedUnion_f0d8>::__Cr_new_T_usize_439_c8865(
                (*this).trusted_payload_.begin() as *const DiscriminatedUnion_f0d8,
                count as usize,
            );
        base_Vector_d161b::<u8>::op_add_assign(&raw mut (*this).trusted_payload_, entries.size_bytes());
        vector_1b58::__Cr_assign_T_T_319_90273(
            &raw mut (*this).external_references_,
            entries.begin(),
            entries.__Cr_end_const_2c54d(),
        );
        vector_JSDispatchHandle::resize_T(
            &raw mut (*this).trusted_dispatch_handles_,
            count as usize,
            kNullJSDispatchHandle_.p(),
        );
    }

    pub unsafe fn GetAndResetNextReferenceDescriptor(this: *mut Self) -> Deserializer_ReferenceDescriptor<IsolateT> {
        let mut desc = rt::room::<Deserializer_ReferenceDescriptor<IsolateT>>();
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

    /// This returns the address of an object that has been described in the
    /// snapshot by object vector index.
    pub unsafe fn GetBackReferencedObject(this: *mut Self) -> Handle<HeapObject> {
        Self::GetBackReferencedObject_u32(this, SnapshotByteSource::GetUint30(&raw mut (*this).source_))
    }

    pub unsafe fn GetBackReferencedObject_u32(this: *mut Self, index: u32) -> Handle<HeapObject> {
        let obj = *vector_Handle_HeapObject::op_index(&raw mut (*this).back_refs_, index as usize);
        // We don't allow ThinStrings in backreferences -- if internalization produces
        // a thin string, then it should also update the backref handle.
        obj
    }

    pub unsafe fn ReadBackref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            // Don't print the backref object, since it might still be being
            // initialized.
            // TODO(leszeks): Have some sort of initialization marker on backrefs to
            // allow them to be printed when valid.
        }
        Self::WriteHeapPointer(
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
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            // Don't print the backref object, since it might still be being
            // initialized.
            // TODO(leszeks): Have some sort of initialization marker on backrefs to
            // allow them to be printed when valid.
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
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
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(Self::GetBackReferencedObject_u32(this, index));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            // Don't print the backref object, since it might still be being
            // initialized.
            // TODO(leszeks): Have some sort of initialization marker on backrefs to
            // allow them to be printed when valid.
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterFixedBackref(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object = Self::GetBackReferencedObject_u32(this, index);
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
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
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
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
        let _cmp = CmpLTImpl_u32_i32((*this).num_fixed_back_refs_, SerializerDeserializer::kFixedBackrefCount);
        rt::check!(_cmp, V8_Fatal, c"num_fixed_back_refs_ < kFixedBackrefCount");
        let v_1 = (*this).num_fixed_back_refs_;
        (*this).num_fixed_back_refs_ = v_1.wrapping_add(1);
        *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(v_1 as isize) = heap_object.base.location();
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sRegisterFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadAttachedReference(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let heap_object =
            *DirectHandleVector::<HeapObject>::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.internal_op_deref_const_e170f().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer(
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
        let heap_object =
            *DirectHandleVector::<HeapObject>::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.internal_op_deref_const_e170f().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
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
        let heap_object =
            *DirectHandleVector::<HeapObject>::op_index(&raw mut (*this).attached_objects_, index as usize);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sAttachedReference [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.internal_op_deref_const_e170f().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRegisterPendingForwardRef(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32
    where
        __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::emplace_back_Handle_HeapObject_ref(
            &raw mut (*this).unresolved_forward_refs_,
            slot_accessor.object(),
            slot_accessor.offset(),
            descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32
    where
        __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::emplace_back_Handle_HeapObject_ref(
            &raw mut (*this).unresolved_forward_refs_,
            slot_accessor.object(),
            slot_accessor.offset(),
            descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32
    where
        __Cr___split_buffer_03b59<Deserializer_UnresolvedForwardRef<IsolateT>>: rt::Destroy,
    {
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::emplace_back_Handle_HeapObject_ref(
            &raw mut (*this).unresolved_forward_refs_,
            slot_accessor.object(),
            slot_accessor.offset(),
            descr,
        );
        (*this).num_unresolved_forward_refs_ = (*this).num_unresolved_forward_refs_.wrapping_add(1);
        1
    }

    pub unsafe fn ReadResolvePendingForwardRef(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref = __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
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
            __Cr_vector_a38e9::<
                Deserializer_UnresolvedForwardRef<IsolateT>,
                allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
            >::__Cr_clear_b473f(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref = __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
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
            __Cr_vector_a38e9::<
                Deserializer_UnresolvedForwardRef<IsolateT>,
                allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
            >::__Cr_clear_b473f(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn ReadResolvePendingForwardRef_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // Pending forward refs can only be resolved after the heap object's map
        // field is deserialized; currently they only appear immediately after
        // the map field or after the 'self' indirect pointer for trusted objects.
        let obj = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let forward_ref = __Cr_vector_a38e9::<
            Deserializer_UnresolvedForwardRef<IsolateT>,
            allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
        >::op_index(&raw mut (*this).unresolved_forward_refs_, index as usize);
        let slot = SlotAccessorForHeapObject::ForSlotOffset((*forward_ref).object, (*forward_ref).offset);
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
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
            __Cr_vector_a38e9::<
                Deserializer_UnresolvedForwardRef<IsolateT>,
                allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
            >::__Cr_clear_b473f(&raw mut (*this).unresolved_forward_refs_);
        } else {
            // Otherwise, at least clear the pending field.
            (*forward_ref).object = Handle::<HeapObject>::new();
        }
        0
    }

    pub unsafe fn ReadVariableRawData(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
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
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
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
        // This operation is only supported for tagged-size slots, else we might
        // become misaligned.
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

    pub unsafe fn ReadClearedWeakReference(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sClearedWeakReference\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        SlotAccessorForHandle::<IsolateT>::Write(
            &raw mut slot_accessor,
            Tagged_MaybeObject::new_Tagged_ClearedWeakValue(ClearedValue()),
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
            Tagged_MaybeObject::new_Tagged_ClearedWeakValue(ClearedValue()),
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
            Tagged_MaybeObject::new_Tagged_ClearedWeakValue(ClearedValue()),
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadWeakPrefix<SlotAccessor: Copy>(this: *mut Self, data: u8, slot_accessor: SlotAccessor) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sWeakPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        // We shouldn't have two weak prefixes in a row.
        // We shouldn't have weak refs without a current object.
        (*this).next_reference_is_weak_ = true;
        0
    }

    pub unsafe fn ReadTrustedPointerPrefix<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedPointerPrefix\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr()));
        }
        // We shouldn't have two indirect pointer prefixes in a row.
        // We shouldn't have a indirect pointer prefix without a current object.
        (*this).next_reference_is_trusted_pointer_ = true;
        0
    }

    pub unsafe fn ReadJSDispatchEntry<const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
    ) -> i32 {
        rt::check!(Self::InTrustedSection::<N>(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForHeapObject<const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(Self::InTrustedSection::<N>(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn ReadJSDispatchEntry_SlotAccessorForRootSlots<const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(Self::InTrustedSection::<N>(this), V8_Fatal, c"InTrustedSection()");
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let entry_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sJSDispatchEntry [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), entry_id));
        }
        let mut handle = *vector_JSDispatchHandle::op_index(&raw mut (*this).js_dispatch_entries_, entry_id as usize);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn ReadProtectedPointerPrefix<SlotAccessor: Copy, const N: u8>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        rt::check!(Self::InTrustedSection::<N>(this), V8_Fatal, c"InTrustedSection()");
        // We shouldn't have two protected pointer prefixes in a row.
        // We shouldn't have a protected pointer prefix without a current object.
        (*this).next_reference_is_protected_pointer = true;
        0
    }

    pub unsafe fn ReadTrustedExportRef(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32
    where
        __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>,
            allocator<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>,
        >::emplace_back_u32_ref_UnresolvedForwardRef_ref_1091(
            &raw mut (*this).trusted_export_refs_,
            index,
            &mut Deserializer_UnresolvedForwardRef::<IsolateT>::new(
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
    ) -> i32
    where
        __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>,
            allocator<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>,
        >::emplace_back_u32_ref_UnresolvedForwardRef_ref_1091(
            &raw mut (*this).trusted_export_refs_,
            index,
            &mut Deserializer_UnresolvedForwardRef::<IsolateT>::new(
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
    ) -> i32
    where
        __Cr___split_buffer_03b59<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>: rt::Destroy,
    {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sTrustedExportRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        __Cr_vector_a38e9::<
            pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>,
            allocator<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>,
        >::emplace_back_u32_ref_UnresolvedForwardRef_ref_1091(
            &raw mut (*this).trusted_export_refs_,
            index,
            &mut Deserializer_UnresolvedForwardRef::<IsolateT>::new(
                slot_accessor.object(),
                slot_accessor.offset(),
                descr,
            ),
        );
        1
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
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize))
                .internal_op_deref_const_34859(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadUntrustedRef(this: *mut Self, data: u8, slot_accessor: SlotAccessorForRootSlots) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize))
                .internal_op_deref_const_34859(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedRawData(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        // Deserialize raw data of fixed length from 1 to 32 times kTaggedSize.
        let size_in_tagged =
            SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Decode_u8_a5d49::<96>(data) as u32;
        let size_in_slots = size_in_tagged;
        // kFixedRawData can have kTaggedSize != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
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
        let size_in_tagged =
            SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Decode_u8_a5d49::<96>(data) as u32;
        let size_in_slots = size_in_tagged;
        // kFixedRawData can have kTaggedSize != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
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
        let size_in_tagged =
            SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Decode_u8_a5d49::<96>(data) as u32;
        let size_in_slots = (size_in_tagged as usize / (internal_kSlotDataSize_e5c4a / kTaggedSize as usize)) as u32;
        // kFixedRawData can have kTaggedSize != TSlot::kSlotDataSize when
        // serializing Smi roots in pointer-compressed builds. In this case, the
        // size in bytes is unconditionally the (full) slot size.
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

    pub unsafe fn ReadExtendedMapBitfieldEx(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<IsolateT>,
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
        let extended_map =
            SlotBase_CompressedMaybeObjectSlot_u32_4::internal_op_sub_u32_408ca(&mut slot_accessor.slot().base, 1)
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
        let extended_map =
            SlotBase_CompressedMaybeObjectSlot_u32_4::internal_op_sub_u32_408ca(&mut slot_accessor.slot().base, 1)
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
        let extended_map =
            SlotBase_FullMaybeObjectSlot_usize_8::internal_op_sub_u32_7b2c2(&mut slot_accessor.slot().base, 1)
                .base
                .location() as *mut ExtendedMap;
        ExtendedMap::set_bit_field_ex(extended_map, ExtendedMap_BitsEx::new_u8(bit_field_ex));
        0
    }

    pub unsafe fn ReadFixedBackref(this: *mut Self, data: u8, slot_accessor: SlotAccessorForHandle<IsolateT>) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::internal_Decode_u8_b40a9(data) as u32;
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle::<HeapObject>::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForHeapObject(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::internal_Decode_u8_b40a9(data) as u32;
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle::<HeapObject>::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadFixedBackref_SlotAccessorForRootSlots(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SerializerDeserializer_BytecodeValueEncoder_128_0_127::internal_Decode_u8_b40a9(data) as u32;
        let _cmp = CmpLTImpl_u32_u32(index, (*this).num_fixed_back_refs_);
        rt::check!(_cmp, V8_Fatal, c"index < num_fixed_back_refs_");
        let heap_object = Handle::<HeapObject>::new_usize_ptr(
            *(&raw mut (*this).fixed_back_refs_ as *mut *mut usize).offset(index as isize),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedBackref [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(heap_object),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    /// A helper function for reading external pointer tags.
    pub unsafe fn ReadExternalPointerTag(this: *mut Self) -> ExternalPointerTag {
        SnapshotByteSource::GetUint30(&raw mut (*this).source_) as ExternalPointerTag
    }

    #[inline]
    pub unsafe fn HasUntrustedSection(trust_level: Deserializer_SnapshotTrustLevel) -> bool {
        trust_level != deserializer_snapshot_trust_level::kTrusted
    }

    /// Add an object to back an attached reference. The order to add objects must
    /// mirror the order they are added in the serializer.
    #[inline]
    pub unsafe fn AddAttachedObject(this: *mut Self, attached_object: DirectHandle<HeapObject>) {
        DirectHandleVector::<HeapObject>::push_back(&raw mut (*this).attached_objects_, attached_object);
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut IsolateT { (*this).isolate_ }

    #[inline]
    pub unsafe fn source(this: *mut Self) -> *mut SnapshotByteSource { &raw mut (*this).source_ }

    #[inline]
    pub unsafe fn new_instruction_stream_objects(
        this: *const Self,
    ) -> base_Vector_d161b<DirectHandle<InstructionStream>> {
        base_Vector_d161b::<DirectHandle<InstructionStream>>::new_T_usize(
            DirectHandleVector::<InstructionStream>::data_const(&raw const (*this).new_instruction_stream_objects_),
            DirectHandleVector::<InstructionStream>::size(&raw const (*this).new_instruction_stream_objects_),
        )
    }

    #[inline]
    pub unsafe fn new_maps(this: *const Self) -> base_Vector_d161b<DirectHandle<Map>> {
        base_Vector_d161b::<DirectHandle<Map>>::new_T_usize(
            DirectHandleVector::<Map>::data_const(&raw const (*this).new_maps_),
            DirectHandleVector::<Map>::size(&raw const (*this).new_maps_),
        )
    }

    #[inline]
    pub unsafe fn accessor_infos(this: *const Self) -> base_Vector_d161b<DirectHandle<AccessorInfo>> {
        base_Vector_d161b::<DirectHandle<AccessorInfo>>::new_T_usize(
            DirectHandleVector::<AccessorInfo>::data_const(&raw const (*this).accessor_infos_),
            DirectHandleVector::<AccessorInfo>::size(&raw const (*this).accessor_infos_),
        )
    }

    #[inline]
    pub unsafe fn interceptor_infos(this: *const Self) -> base_Vector_d161b<DirectHandle<InterceptorInfo>> {
        base_Vector_d161b::<DirectHandle<InterceptorInfo>>::new_T_usize(
            DirectHandleVector::<InterceptorInfo>::data_const(&raw const (*this).interceptor_infos_),
            DirectHandleVector::<InterceptorInfo>::size(&raw const (*this).interceptor_infos_),
        )
    }

    #[inline]
    pub unsafe fn function_template_infos(this: *const Self) -> base_Vector_d161b<DirectHandle<FunctionTemplateInfo>> {
        base_Vector_d161b::<DirectHandle<FunctionTemplateInfo>>::new_T_usize(
            DirectHandleVector::<FunctionTemplateInfo>::data_const(&raw const (*this).function_template_infos_),
            DirectHandleVector::<FunctionTemplateInfo>::size(&raw const (*this).function_template_infos_),
        )
    }

    #[inline]
    pub unsafe fn new_scripts(this: *const Self) -> base_Vector_d161b<DirectHandle<Script>> {
        base_Vector_d161b::<DirectHandle<Script>>::new_T_usize(
            DirectHandleVector::<Script>::data_const(&raw const (*this).new_scripts_),
            DirectHandleVector::<Script>::size(&raw const (*this).new_scripts_),
        )
    }

    #[inline]
    pub unsafe fn new_exposed_trusted_objects(
        this: *const Self,
    ) -> base_Vector_d161b<DirectHandle<ExposedTrustedObject>> {
        base_Vector_d161b::<DirectHandle<ExposedTrustedObject>>::new_T_usize(
            DirectHandleVector::<ExposedTrustedObject>::data_const(&raw const (*this).new_exposed_trusted_objects_),
            DirectHandleVector::<ExposedTrustedObject>::size(&raw const (*this).new_exposed_trusted_objects_),
        )
    }

    #[inline]
    pub unsafe fn backing_store(this: *mut Self, i: usize) -> shared_ptr<BackingStore, *mut BackingStore> {
        shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(
            *__Cr_vector_shared_ptr_BackingStore_ac584::op_index(&raw mut (*this).backing_stores_, i),
        )
    }

    #[inline]
    pub unsafe fn deserializing_user_code(this: *const Self) -> bool { (*this).deserializing_user_code_ }

    #[inline]
    pub unsafe fn should_rehash(this: *const Self) -> bool { (*this).should_rehash_ }

    #[inline]
    pub unsafe fn PushObjectToRehash(this: *mut Self, object: DirectHandle<HeapObject>) {
        DirectHandleVector::<HeapObject>::push_back(&raw mut (*this).to_rehash_, object);
    }

    /// Bytecodes that could corrupt memory outside the sandbox are only allowed in
    /// the trusted and the combined section.
    #[inline(always)]
    pub unsafe fn InTrustedSection<const N: u8>(this: *const Self) -> bool { ((*this).section_ & N) != 0 }

    #[inline(always)]
    pub unsafe fn InUntrustedSection<const N: u8>(this: *const Self) -> bool { !Self::InTrustedSection::<N>(this) }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn WriteHeapPointer_2473(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle<LocalIsolate>,
        heap_object: Tagged_HeapObject,
        descr: Deserializer_ReferenceDescriptor<LocalIsolate>,
        mode: WriteBarrierMode,
    ) -> i32 {
        if descr.is_trusted_pointer {
            SlotAccessorForHandle::<LocalIsolate>::WriteTrustedPointerTo(&raw mut slot_accessor, heap_object, mode)
        } else {
            SlotAccessorForHandle::<LocalIsolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_d6ec3(
                &raw mut slot_accessor,
                heap_object,
                descr.type_,
                0,
                mode,
            )
        }
    }

    #[inline]
    pub unsafe fn internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
        this: *mut Self,
        host: Tagged_HeapObject,
        mut dest: ExternalPointerSlot,
        value: usize,
        tag: ExternalPointerTag,
    ) -> i32 {
        let mut managed_resource: *mut ExternalPointerTable_ManagedResource =
            std::ptr::null_mut::<ExternalPointerTable_ManagedResource>();
        let mut owning_table: *mut ExternalPointerTable = std::ptr::null_mut::<ExternalPointerTable>();
        let mut original_handle = kNullExternalPointerHandle;
        if IsManagedExternalPointerType(TagRange::new(tag)) {
            // This can currently only happen during snapshot stress mode as we cannot
            // normally serialized managed resources. In snapshot stress mode, the new
            // isolate will be destroyed and the old isolate (really, the old isolate's
            // external pointer table) therefore effectively retains ownership of the
            // resource. As such, we need to save and restore the relevant fields of
            // the external resource. Once the external pointer table itself destroys
            // the managed resource when freeing the corresponding table entry, this
            // workaround can be removed again.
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
                IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_ad958(this)),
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

    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        untrusted_payload: base_Vector_d161b<u8>,
        trusted_payload: base_Vector_d161b<u8>,
        magic_number: u32,
        deserializing_user_code: bool,
        can_rehash: bool,
        trust_level: Deserializer_SnapshotTrustLevel,
    ) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = &raw const Deserializer_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).attached_objects_ = DirectHandleVector::<HeapObject>::new_T::<LocalIsolate>(isolate);
        (*this).source_ = SnapshotByteSource::new(untrusted_payload);
        (*this).magic_number_ = magic_number;
        (*this).new_maps_ = DirectHandleVector::<Map>::new_T::<LocalIsolate>(isolate);
        (*this).new_instruction_stream_objects_ =
            DirectHandleVector::<InstructionStream>::new_T::<LocalIsolate>(isolate);
        (*this).accessor_infos_ = DirectHandleVector::<AccessorInfo>::new_T::<LocalIsolate>(isolate);
        (*this).interceptor_infos_ = DirectHandleVector::<InterceptorInfo>::new_T::<LocalIsolate>(isolate);
        (*this).function_template_infos_ = DirectHandleVector::<FunctionTemplateInfo>::new_T::<LocalIsolate>(isolate);
        (*this).new_scripts_ = DirectHandleVector::<Script>::new_T::<LocalIsolate>(isolate);
        (*this).new_exposed_trusted_objects_ =
            DirectHandleVector::<ExposedTrustedObject>::new_T::<LocalIsolate>(isolate);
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
        (*this).to_rehash_ = DirectHandleVector::<HeapObject>::new_T::<LocalIsolate>(isolate);
        (*this).no_gc_stats_ = Deserializer_DisableGCStats::<LocalIsolate>::new();
        (*this).depth_ = 0;
        LocalIsolate::RegisterDeserializerStarted(isolate);
        // We start the indices here at 1, so that we can distinguish between an
        // actual index and an empty backing store (serialized as
        // kEmptyBackingStoreRefSentinel) in a deserialized object requiring fix-up.
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_T_8df2d(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_2f63b()).0,
        );
        vector_Handle_HeapObject::__Cr_reserve_usize_4df19(&raw mut (*this).back_refs_, 2048);
        vector_JSDispatchHandle::__Cr_reserve_usize_4df19(&raw mut (*this).js_dispatch_entries_, 512);
        let _cmp = base_CmpEQImpl_T_T_424_88ed3((*this).magic_number_, SerializedData::kMagicNumber);
        rt::check!(_cmp, V8_Fatal, c"magic_number_ == SerializedData::kMagicNumber");
    }

    pub unsafe fn internal_Rehash_10aa1(this: *mut Self) {
        let mut begin_1 = DirectHandleVector::<HeapObject>::begin(&raw mut (*this).to_rehash_);
        let end_1 = DirectHandleVector::<HeapObject>::end(&raw mut (*this).to_rehash_);
        while !WrappedIterator_8a29::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let item = *begin_1.internal_op_deref_const_f1dff();
            HeapObject::RehashBasedOnMap_LocalIsolate(
                item.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                Self::isolate(this),
            );
            WrappedIterator_8a29::internal_op_inc_44c09(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_dtor_f57b6(this: *mut Self) {
        (*this).base.base.vptr = &raw const Deserializer_LocalIsolate_VTABLE.0.0.slots as *const rt::Table;
        LocalIsolate::RegisterDeserializerFinished((*this).isolate_);
        Deserializer_DisableGCStats::<LocalIsolate>::dtor(&raw mut (*this).no_gc_stats_);
        DirectHandleVector::<HeapObject>::dtor(&raw mut (*this).to_rehash_);
        __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::__Cr_dtor_6810b(&raw mut (*this).trusted_export_refs_);
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).untrusted_back_refs_);
        vector_JSDispatchHandle::__Cr_dtor_6810b(&raw mut (*this).trusted_dispatch_handles_);
        vector_1b58::__Cr_dtor_6810b(&raw mut (*this).external_references_);
        __Cr_vector_UnresolvedForwardRef_b43bc::__Cr_dtor_6810b(&raw mut (*this).unresolved_forward_refs_);
        vector_JSDispatchHandle::__Cr_dtor_6810b(&raw mut (*this).js_dispatch_entries_);
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).back_refs_);
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_dtor_9a447(&raw mut (*this).backing_stores_);
        DirectHandleVector::<ExposedTrustedObject>::dtor(&raw mut (*this).new_exposed_trusted_objects_);
        DirectHandleVector::<Script>::dtor(&raw mut (*this).new_scripts_);
        DirectHandleVector::<FunctionTemplateInfo>::dtor(&raw mut (*this).function_template_infos_);
        DirectHandleVector::<InterceptorInfo>::dtor(&raw mut (*this).interceptor_infos_);
        DirectHandleVector::<AccessorInfo>::dtor(&raw mut (*this).accessor_infos_);
        DirectHandleVector::<InstructionStream>::dtor(&raw mut (*this).new_instruction_stream_objects_);
        DirectHandleVector::<Map>::dtor(&raw mut (*this).new_maps_);
        DirectHandleVector::<HeapObject>::dtor(&raw mut (*this).attached_objects_);
        SerializerDeserializer::dtor(this as *mut SerializerDeserializer);
    }

    pub unsafe fn internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_06c2c(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        Self::internal_ReadData_FullMaybeObjectSlot_FullMaybeObjectSlot_a0d4d(
            this,
            FullMaybeObjectSlot::new_FullObjectSlot(start.base),
            FullMaybeObjectSlot::new_FullObjectSlot(end.base),
        );
    }

    pub unsafe fn internal_Synchronize_SyncTag_e8938(this: *mut Self, tag: VisitorSynchronization_SyncTag) {
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            Deserializer_Synchronize_expected,
            SnapshotByteSource::Get(&raw mut (*this).source_),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == source_.Get()");
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            let name: *const i8 = match tag {
                VisitorSynchronization::kBootstrapper => c"(Bootstrapper)".as_ptr(),
                VisitorSynchronization::kBuiltins => c"(Builtins)".as_ptr(),
                VisitorSynchronization::kClientHeap => c"(Client heap)".as_ptr(),
                VisitorSynchronization::kCodeFlusher => c"(Code flusher)".as_ptr(),
                VisitorSynchronization::kCompilationCache => c"(Compilation cache)".as_ptr(),
                VisitorSynchronization::kDebug => c"(Debugger)".as_ptr(),
                VisitorSynchronization::kExtensions => c"(Extensions)".as_ptr(),
                VisitorSynchronization::kEternalHandles => c"(Eternal handles)".as_ptr(),
                VisitorSynchronization::kExternalStringsTable => c"(External strings)".as_ptr(),
                VisitorSynchronization::kGlobalHandles => c"(Global handles)".as_ptr(),
                VisitorSynchronization::kHandleScope => c"(Handle scope)".as_ptr(),
                VisitorSynchronization::kIdentityMap => c"(Identity map)".as_ptr(),
                VisitorSynchronization::kMicroTasks => c"(Micro tasks)".as_ptr(),
                VisitorSynchronization::kReadOnlyRootList => c"(Read-only roots)".as_ptr(),
                VisitorSynchronization::kRelocatable => c"(Relocatable)".as_ptr(),
                VisitorSynchronization::kRetainMaps => c"(Retain maps)".as_ptr(),
                VisitorSynchronization::kSharedHeapObjectCache => c"(Shareable object cache)".as_ptr(),
                VisitorSynchronization::kSmiRootList => c"(Smi roots)".as_ptr(),
                VisitorSynchronization::kStackRoots => c"(Stack roots)".as_ptr(),
                VisitorSynchronization::kStartupObjectCache => c"(Startup object cache)".as_ptr(),
                VisitorSynchronization::kStringTable => c"(Internalized strings)".as_ptr(),
                VisitorSynchronization::kStrongRootList => c"(Strong root list)".as_ptr(),
                VisitorSynchronization::kStrongRoots => c"(Strong roots)".as_ptr(),
                VisitorSynchronization::kThreadManager => c"(Thread manager)".as_ptr(),
                VisitorSynchronization::kTracedHandles => c"(Traced handles)".as_ptr(),
                VisitorSynchronization::kWeakRoots => c"(Weak roots)".as_ptr(),
                VisitorSynchronization::kWriteBarrier => c"(Write barrier)".as_ptr(),
                _ => c"(!unknown!)".as_ptr(),
            };
            PrintF(c"Synchronize %d %s\n".as_ptr(), rt::va!(tag as i32, name));
        }
    }

    pub unsafe fn internal_DeserializeDeferredObjects_cd81d(this: *mut Self) {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Deferred objects\n".as_ptr(), rt::va!());
        }
        let mut code = SnapshotByteSource::Get(&raw mut (*this).source_);
        while code != SerializerDeserializer::kSynchronize {
            let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(code);
            Self::internal_ReadObject_SnapshotSpace_196c7(this, space);
            code = SnapshotByteSource::Get(&raw mut (*this).source_);
        }
    }

    pub unsafe fn internal_DeserializeUntrustedSection_03eda(this: *mut Self) -> DirectHandle<HeapObject> {
        Self::DeserializeFixedTrustedSection(this);
        let result = Self::internal_ReadObject_05fd5(this);
        Self::internal_DeserializeDeferredObjects_cd81d(this);
        result
    }

    pub unsafe fn internal_DeserializeTrustedSection_08de0(this: *mut Self) {
        while SnapshotByteSource::Peek(&raw const (*this).source_) != SerializerDeserializer::kSynchronize {
            Self::internal_ReadObject_05fd5(this);
            Self::internal_DeserializeDeferredObjects_cd81d(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"-- Trusted section\n".as_ptr(), rt::va!());
        }
        SnapshotByteSource::Reset(&raw mut (*this).source_, (*this).trusted_payload_);
        (*this).section_ = deserializer_local_isolate_section::kTrusted;
        {
            rt::temp!(t_2, vector_Handle_HeapObject);
            rt::temp!(t_1, vector_Handle_HeapObject);
            __Cr_exchange_T_T_42_dec93::<Handle<HeapObject>>(t_1.p(), &raw mut (*this).back_refs_, {
                *t_2.p() = vector_Handle_HeapObject::new();
                t_2.live()
            });
            vector_Handle_HeapObject::__Cr_op_assign_T_3184f(&raw mut (*this).untrusted_back_refs_, t_1.live());
        }
        (*this).num_fixed_back_refs_ = 0;
        let mut trusted_exports = DirectHandleVector::<HeapObject>::new_T::<LocalIsolate>(Self::isolate(this));
        let _trusted_exports = rt::guard(&raw mut trusted_exports);
        while SnapshotByteSource::Peek(&raw const (*this).source_) != SerializerDeserializer::kSynchronize {
            DirectHandleVector::<HeapObject>::push_back(
                &raw mut trusted_exports,
                Self::internal_ReadObject_05fd5(this),
            );
        }
        let mut begin_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::begin(&raw mut (*this).trusted_export_refs_);
        let end_1 = __Cr_vector_pair_u32_UnresolvedForwardRef_bf14a::end(&raw mut (*this).trusted_export_refs_);
        while !__Cr_op_eq_T_T_bc68b::<__Cr_pair_u32_UnresolvedForwardRef_a616e>(begin_1, end_1) {
            let parts = begin_1.op_deref() as *const __Cr_pair_u32_UnresolvedForwardRef_a616e;
            let index = __Cr_get_T_604_b0417::<u32, Deserializer_UnresolvedForwardRef<LocalIsolate>>(parts);
            let ref_ = __Cr_get_T_604_94f2d::<u32, Deserializer_UnresolvedForwardRef<LocalIsolate>>(parts);
            Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
                this,
                SlotAccessorForHeapObject::ForSlotOffset((*ref_).object, (*ref_).offset),
                (*DirectHandleVector::<HeapObject>::op_index(&raw mut trusted_exports, *index as usize))
                    .internal_op_deref_const_e170f(),
                (*ref_).descr,
                UPDATE_WRITE_BARRIER,
            );
            __wrap_iter::<*mut __Cr_pair_u32_UnresolvedForwardRef_a616e>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_LogNewMapEvents_8f035(this: *mut Self) {
        if !(*v8_flags.p()).log_maps.to_bool() {
            return;
        }
        let mut begin_1 = DirectHandleVector::<Map>::begin(&raw mut (*this).new_maps_);
        let end_1 = DirectHandleVector::<Map>::end(&raw mut (*this).new_maps_);
        while !WrappedIterator_c5c2::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
            let map = *begin_1.internal_op_deref_const_f1dff();
            if (*v8_flags.p()).log.to_bool() {
                LocalLogger::MapCreate(
                    LocalIsolate::v8_file_logger(Self::isolate(this)),
                    map.internal_op_deref_const_6bcd5(),
                );
            }
            if (*v8_flags.p()).log.to_bool() {
                LocalLogger::MapDetails(
                    LocalIsolate::v8_file_logger(Self::isolate(this)),
                    map.internal_op_deref_const_6bcd5(),
                );
            }
            WrappedIterator_c5c2::internal_op_inc_44c09(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_LogScriptEvents_Tagged_Script_a0b3a(
        this: *mut Self,
        script: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
    ) {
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

    pub unsafe fn internal_PostProcessExposedTrustedObjects_cee62(this: *mut Self) {
        rt::local!(zone, Zone);
        Zone::ctor(zone, LocalIsolate::allocator(Self::isolate(this)), c"PostProcessExposedTrustedObjects".as_ptr());
        let _zone = rt::guard(zone);
        let range_1 = Self::new_exposed_trusted_objects(this);
        for obj in rt::values(range_1.begin(), range_1.end()) {
            if internal_Is_T_202_26b05::<ExposedTrustedObject>(obj.internal_op_deref_const_6bcd5()) {
                let bytecode = internal_TrustedCast_T_SourceLocation_390_5e17d::<ExposedTrustedObject, BytecodeArray>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                );
                BytecodeVerifier::Verify(
                    IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                    indirect_handle_LocalIsolate_ptr::<BytecodeArray>(bytecode, Self::isolate(this)),
                    zone,
                );
            } else {
                ExposedTrustedObject::Publish_IsolateForSandbox(
                    obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate(Self::isolate(this)),
                );
            }
        }
    }

    pub unsafe fn internal_PostProcessNewJSReceiver_Tagged_Map_DirectHandle_JSReceiver_InstanceType_cd43e(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: DirectHandle<JSReceiver>,
        instance_type: InstanceType,
        space: SnapshotSpace,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_9ee18(
        this: *mut Self,
        map: DirectHandle<Map>,
        mut obj: Handle<HeapObject>,
        space: SnapshotSpace,
    ) {
        let raw_map = map.internal_op_deref_const_6bcd5();
        let instance_type = Map::instance_type(raw_map.op_arrow());
        let raw_obj = obj.internal_op_deref_const_34859();
        if Self::should_rehash(this) {
            if IsString_InstanceType(instance_type) {
                // Uninitialize hash field as we need to recompute the hash.
                let string = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                );
                Name::set_raw_hash_field(string.op_arrow() as *mut Name, Name::kEmptyHashField as u32);
                // Rehash strings before read-only space is sealed. Strings outside
                // read-only space are rehashed lazily. (e.g. when rehashing dictionaries)
                if space == snapshot_space::kReadOnlyHeap {
                    Self::PushObjectToRehash(this, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj));
                }
            } else if HeapObject::NeedsRehashing_InstanceType(raw_obj.op_arrow(), instance_type) {
                Self::PushObjectToRehash(this, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj));
            }
            if Self::deserializing_user_code(this) {
                if IsInternalizedString_InstanceType(instance_type) {
                    // Canonicalize the internalized string. If it already exists in the
                    // string table, set the string to point to the existing one and patch
                    // the deserialized string handle to point to the existing one.
                    // TODO(leszeks): This handle patching is ugly, consider adding an
                    // explicit internalized string bytecode. Also, the new thin string
                    // should be dead, try immediately freeing it.
                    let string = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                        internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, InternalizedString>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    rt::local!(key, StringTableInsertionKey);
                    StringTableInsertionKey::ctor_LocalIsolate_ptr(
                        key,
                        Self::isolate(this),
                        string,
                        deserializing_user_code_option::kIsDeserializingUserCode,
                    );
                    let result = StringTable::LookupKey_c205(
                        LocalIsolate::string_table(Self::isolate(this)),
                        Self::isolate(this),
                        key,
                    )
                    .internal_op_deref_const_6bcd5();
                    if result.base.base.op_ne::<1>(raw_obj.base) {
                        String_::MakeThin_LocalIsolate(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                                raw_obj,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            Self::isolate(this),
                            result,
                        );
                        // Mutate the given object handle so that the backreference entry is
                        // also updated.
                        Handle::<HeapObject>::PatchValue_Tagged_HeapObject(&raw mut obj, result.base);
                    }
                    return;
                } else if IsScript_InstanceType(instance_type) {
                    DirectHandleVector::<Script>::push_back(
                        &raw mut (*this).new_scripts_,
                        DirectHandle::<Script>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                            HeapObject,
                            Script,
                        >(
                            obj, SourceLocation::CurrentIfDebug()
                        )),
                    );
                } else {
                    // We dont defer ByteArray because JSTypedArray needs the base_pointer
                    // ByteArray immediately if it's on heap.
                }
            }
        }
        if IsInstructionStream_InstanceType(instance_type) {
            // We flush all code pages after deserializing the startup snapshot.
            // Hence we only remember each individual code object when deserializing
            // user code.
            if Self::deserializing_user_code(this) {
                DirectHandleVector::<InstructionStream>::push_back(
                    &raw mut (*this).new_instruction_stream_objects_,
                    DirectHandle::<InstructionStream>::internal_new_T_674_f08ef(
                        internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, InstructionStream>(
                            obj,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    ),
                );
            }
        } else if IsCode_InstanceType(instance_type) {
            let code = TrustedCast_Tagged_HeapObject::<Code>(raw_obj, SourceLocation::CurrentIfDebug());
            if !Code::has_instruction_stream(code.op_arrow()) {
                Code::SetInstructionStartForOffHeapBuiltin(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_ad958(this)),
                    EmbeddedData::InstructionStartOf(
                        &EmbeddedData::FromBlob_Isolate_ptr(Self::internal_main_thread_isolate_const_ad958(this)),
                        Code::builtin_id(code.op_arrow()),
                    ),
                );
            } else {
                Code::UpdateInstructionStart(
                    code.op_arrow(),
                    IsolateForSandbox::new_Isolate(Self::internal_main_thread_isolate_const_ad958(this)),
                    Code::instruction_stream(code.op_arrow()),
                );
            }
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            // Reset the id to avoid collisions - it must be unique in this isolate.
            SharedFunctionInfo::set_unique_id(
                sfi.op_arrow(),
                LocalIsolate::GetAndIncNextUniqueSfiId(Self::isolate(this)) as i32,
            );
        } else if IsMap_InstanceType(instance_type) {
            if (*v8_flags.p()).log_maps.to_bool() {
                // Keep track of all seen Maps to log them later since they might be only
                // partially initialized at this point.
                DirectHandleVector::<Map>::push_back(
                    &raw mut (*this).new_maps_,
                    DirectHandle::<Map>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        HeapObject,
                        Map,
                    >(
                        obj, SourceLocation::CurrentIfDebug()
                    )),
                );
            }
        } else if IsAccessorInfo_InstanceType(instance_type) {
            DirectHandleVector::<AccessorInfo>::push_back(
                &raw mut (*this).accessor_infos_,
                DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    AccessorInfo,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            );
        } else if IsInterceptorInfo_InstanceType(instance_type) {
            DirectHandleVector::<InterceptorInfo>::push_back(
                &raw mut (*this).interceptor_infos_,
                DirectHandle::<InterceptorInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    InterceptorInfo,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            );
        } else if IsFunctionTemplateInfo_InstanceType(instance_type) {
            DirectHandleVector::<FunctionTemplateInfo>::push_back(
                &raw mut (*this).function_template_infos_,
                DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FunctionTemplateInfo>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ),
                ),
            );
        } else if IsExternalString_InstanceType(instance_type) {
            PostProcessExternalString(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                ),
                Self::internal_main_thread_isolate_const_ad958(this),
            );
        } else if IsJSReceiver_InstanceType(instance_type) {
            // PostProcessNewJSReceiver may trigger GC.
            Self::internal_PostProcessNewJSReceiver_Tagged_Map_DirectHandle_JSReceiver_InstanceType_cd43e(
                this,
                raw_map,
                DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    JSReceiver,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
                instance_type,
                space,
            );
            return;
        } else if IsNativeContext_InstanceType(instance_type) {
            let context = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<NativeContext>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            NativeContext::init_microtask_queue(
                context.op_arrow(),
                IsolateForPointerCompression::new_Isolate(Self::internal_main_thread_isolate_const_ad958(this)),
                std::ptr::null_mut::<MicrotaskQueue>(),
            );
            Heap::AddToWeakNativeContextList(
                Isolate::heap(Self::internal_main_thread_isolate_const_ad958(this)),
                internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(context),
            );
        } else if IsScript_InstanceType(instance_type) {
            Self::internal_LogScriptEvents_Tagged_Script_a0b3a(
                this,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    obj.internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }

    pub unsafe fn internal_ReadObject_05fd5(this: *mut Self) -> DirectHandle<HeapObject> {
        let mut ret_ = DirectHandle::<HeapObject>::new();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Self::ReadSingleBytecodeData_7655(
                this,
                SnapshotByteSource::Get(&raw mut (*this).source_),
                SlotAccessorForHandle::<LocalIsolate>::new(&raw mut ret_, Self::isolate(this)),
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

    pub unsafe fn internal_ReadObject_SnapshotSpace_196c7(this: *mut Self, space: SnapshotSpace) -> Handle<HeapObject> {
        // The map can't be a forward ref. If you want the map to be a forward ref,
        // then you're probably serializing the meta-map, in which case you want to
        // use the kNewContextlessMetaMap/kNewContextfulMetaMap bytecode.
        let map = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, Map>(
            Self::internal_ReadObject_05fd5(this),
            SourceLocation::CurrentIfDebug(),
        );
        // Fixed-size objects don't serialize their size, see SerializePrologue.
        let instance_size_in_words =
            Map::instance_size_in_words(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let size_in_tagged: u32 = if instance_size_in_words == kVariableSizeSentinel {
            SnapshotByteSource::GetUint30(&raw mut (*this).source_)
        } else {
            instance_size_in_words as u32
        };
        let size_in_bytes = size_in_tagged.wrapping_mul(kTaggedSize as u32);
        let mut allocation = SpaceToAllocation(space);
        // When sharing a string table, all in-place internalizable and internalized
        // strings internalized strings are allocated in the shared heap.
        //
        // TODO(12007): When shipping, add a new SharedOld SnapshotSpace.
        if FlagValues::shared_string_table.to_bool() {
            let instance_type = Map::instance_type(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if IsInternalizedString_InstanceType(instance_type) || String_::IsInPlaceInternalizable(instance_type) {
                allocation = FactoryBase::<LocalFactory>::internal_RefineAllocationTypeForInPlaceInternalizableString_AllocationType_Tagged_Map_26173(LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>, allocation, map.internal_op_deref_const_6bcd5());
            }
        }
        // Filling an object's fields can cause GCs and heap walks, so this object has
        // to be in a 'sufficiently initialised' state by the time the next allocation
        // can happen. For this to be the case, the object is carefully deserialized
        // as follows:
        //   * The space for the object is allocated.
        //   * The map is set on the object so that the GC knows what type the object
        //     has.
        //   * The rest of the object is filled with a fixed Smi value
        //     - This is a Smi so that tagged fields become initialized to a valid
        //       tagged value.
        //     - It's a fixed value, "Smi::uninitialized_deserialization_value()", so
        //       that we can DCHECK for it when reading objects that are assumed to be
        //       partially initialized objects.
        //   * The fields of the object are deserialized in order, under the
        //     assumption that objects are laid out in such a way that any fields
        //     required for object iteration (e.g. length fields) are deserialized
        //     before fields with objects.
        //     - We ensure this is the case by DCHECKing on object allocation that the
        //       previously allocated object has a valid size (see `Allocate`).

        let in_shared_space =
            StrongAlias::<InSharedSpaceTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation));
        let raw_obj = Self::internal_Allocate_AllocationType_u32_AllocationAlignment_9c57f(
            this,
            allocation,
            size_in_bytes,
            HeapObject::RequiredAlignment(in_shared_space, map.internal_op_deref_const_6bcd5()),
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            raw_obj.op_arrow(),
            (*this).isolate_,
            map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        // Make sure BytecodeArrays have a valid age, so that the marker doesn't
        // break when making them older.
        if IsSharedFunctionInfo_Tagged_HeapObject(raw_obj) {
            SharedFunctionInfo::set_age(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    raw_obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                0,
            );
        } else if IsEphemeronHashTable(raw_obj) {
            // Make sure EphemeronHashTables have valid HeapObject keys, so that the
            // marker does not break when marking EphemeronHashTable, see
            // MarkingVisitorBase::VisitEphemeronHashTable.
            let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<EphemeronHashTable>(
                raw_obj,
                SourceLocation::CurrentIfDebug(),
            );
            MemsetTagged_T::<CompressedObjectSlot>(
                HeapObject::RawField(
                    internal_Cast_T_SourceLocation_520_00f89::<EphemeronHashTable>(
                        table,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    *HashTable_0777_kElementsStartOffset_.p(),
                )
                .base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(
                    ReadOnlyRoots::new_LocalIsolate_ptr(Self::isolate(this)).undefined_value(),
                ),
                (size_in_bytes.wrapping_sub(*HashTable_0777_kElementsStartOffset_.p() as u32) / kTaggedSize as u32)
                    as usize,
            );
        }
        let obj = handle_HeapObject_LocalIsolate_ptr(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).back_refs_, obj);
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
        Self::internal_ReadData_Handle_HeapObject_i32_i32_2dfaf(this, obj, 1, size_in_tagged as i32);
        Self::internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_9ee18(
            this, map, obj, space,
        );
        obj
    }

    pub unsafe fn internal_ReadMetaMap_SnapshotSpace_d18b7(
        this: *mut Self,
        space: SnapshotSpace,
    ) -> Handle<HeapObject> {
        let size_in_bytes = Map::kSize as u32;
        let size_in_tagged = size_in_bytes / kTaggedSize as u32;
        let instance_type = SnapshotByteSource::GetUint30(&raw mut (*this).source_) as InstanceType;
        let raw_obj = Self::internal_Allocate_AllocationType_u32_AllocationAlignment_9c57f(
            this,
            SpaceToAllocation(space),
            size_in_bytes,
            kTaggedAligned,
        );
        HeapObject::set_map_after_allocation::<LocalIsolate>(
            raw_obj.op_arrow(),
            (*this).isolate_,
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(raw_obj),
            UPDATE_WRITE_BARRIER,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(raw_obj.op_arrow(), kTaggedSize).base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::uninitialized_deserialization_value()),
            size_in_tagged.wrapping_sub(1) as usize,
        );
        let obj = handle_HeapObject_LocalIsolate_ptr(raw_obj, Self::isolate(this));
        vector_Handle_HeapObject::__Cr_push_back_T_7444b(&raw mut (*this).back_refs_, obj);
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
        // Set the instance-type manually, to allow backrefs to read it.
        Map::set_instance_type(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj.internal_op_deref_const_34859()).op_arrow(),
            instance_type,
        );
        Self::internal_ReadData_Handle_HeapObject_i32_i32_2dfaf(this, obj, 1, size_in_tagged as i32);
        Self::internal_PostProcessNewObject_DirectHandle_Map_Handle_HeapObject_SnapshotSpac_9ee18(
            this,
            DirectHandle::<Map>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Map>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )),
            obj,
            space,
        );
        obj
    }

    pub unsafe fn ReadRepeatedRoot_31e5(
        this: *mut Self,
        mut slot_accessor: SlotAccessorForHandle<LocalIsolate>,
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
            SlotAccessorForHandle::<LocalIsolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_d6ec3(
                &raw mut slot_accessor,
                heap_object,
                heap_object_reference_type::STRONG,
                i,
                SKIP_WRITE_BARRIER,
            );
        }
        repeat_count
    }

    pub unsafe fn internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_036dd(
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

    pub unsafe fn internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_56ba8(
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

    pub unsafe fn internal_ReadData_Handle_HeapObject_i32_i32_2dfaf(
        this: *mut Self,
        object: Handle<HeapObject>,
        start_slot_index: i32,
        end_slot_index: i32,
    ) {
        let mut current = start_slot_index;
        while current < end_slot_index {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            current = current.wrapping_add(
                Self::internal_ReadSingleBytecodeData_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1076_58e53(
                    this,
                    data,
                    SlotAccessorForHeapObject::ForSlotIndex(object, current),
                ),
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(current, end_slot_index);
        rt::check!(_cmp, V8_Fatal, c"current == end_slot_index");
    }

    pub unsafe fn internal_ReadData_FullMaybeObjectSlot_FullMaybeObjectSlot_a0d4d(
        this: *mut Self,
        start: FullMaybeObjectSlot,
        end: FullMaybeObjectSlot,
    ) {
        let mut current = start;
        while current.base.op_lt(end.base) {
            let data = SnapshotByteSource::Get(&raw mut (*this).source_);
            SlotBase_FullMaybeObjectSlot_usize_8::op_add_assign::<{ internal_kSlotDataSize_e5c4a }>(
                &raw mut current.base,
                Self::internal_ReadSingleBytecodeData_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1076_7aaad(
                    this,
                    data,
                    SlotAccessorForRootSlots::new(current),
                ) as u32,
            );
        }
        let _cmp = CmpEQImpl_5604(current, end);
        rt::check!(_cmp, V8_Fatal, c"current == end");
    }

    pub unsafe fn ReadSingleBytecodeData_7655(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::ReadNewObject_c19a(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref(this, data, slot_accessor),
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
                return Self::ReadExtendedMapBitfieldEx(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => {
                return Self::ReadExternalReference_0fce(this, data, slot_accessor);
            }
            SerializerDeserializer::kSandboxedRawExternalReference => {
                return Self::ReadRawExternalReference_71d4(this, data, slot_accessor);
            }
            SerializerDeserializer::kAttachedReference => {
                return Self::ReadAttachedReference(this, data, slot_accessor);
            }
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => {
                return Self::ReadRegisterPendingForwardRef(this, data, slot_accessor);
            }
            SerializerDeserializer::kResolvePendingForwardRef => {
                return Self::ReadResolvePendingForwardRef(this, data, slot_accessor);
            }
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => {
                return Self::ReadVariableRepeatRoot_969c(this, data, slot_accessor);
            }
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => {
                return Self::internal_ReadOffHeapBackingStore_u8_T_1485_411b1::<SlotAccessorForHandle<LocalIsolate>>(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => {
                return Self::ReadApiReference_b161(this, data, slot_accessor);
            }
            SerializerDeserializer::kExternalStringResource => {
                return Self::ReadExternalStringResource::<SlotAccessorForHandle<LocalIsolate>>(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::kClearedWeakReference => {
                return Self::ReadClearedWeakReference(this, data, slot_accessor);
            }
            SerializerDeserializer::kWeakPrefix => {
                return Self::ReadWeakPrefix::<SlotAccessorForHandle<LocalIsolate>>(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedPointerPrefix => {
                return Self::ReadTrustedPointerPrefix::<SlotAccessorForHandle<LocalIsolate>>(this, data, slot_accessor);
            }
            SerializerDeserializer::kInitializeSelfTrustedPointer => {
                return Self::ReadInitializeSelfTrustedPointer_ee13(this, data, slot_accessor);
            }
            SerializerDeserializer::kAllocateJSDispatchEntry => {
                return Self::ReadAllocateJSDispatchEntry_6cc9(this, data, slot_accessor);
            }
            SerializerDeserializer::kJSDispatchEntry => {
                return Self::ReadJSDispatchEntry::<{ deserializer_local_isolate_section::kTrusted }>(
                    this,
                    data,
                    slot_accessor,
                );
            }
            SerializerDeserializer::kProtectedPointerPrefix => {
                return Self::ReadProtectedPointerPrefix::<
                    SlotAccessorForHandle<LocalIsolate>,
                    { deserializer_local_isolate_section::kTrusted },
                >(this, data, slot_accessor);
            }
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef_52e5(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => {
                return Self::ReadTrustedExternalRef_c5e2(this, data, slot_accessor);
            }
            SerializerDeserializer::kRegisterFixedBackref => {
                return Self::ReadRegisterFixedBackref(this, data, slot_accessor);
            }
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84
            | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => {
                return Self::ReadRootArrayConstants_19ff(this, data, slot_accessor);
            }
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113
            | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => {
                return Self::ReadFixedRawData(this, data, slot_accessor);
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
                return Self::ReadFixedBackref(this, data, slot_accessor);
            }
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadSingleBytecodeData_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1076_58e53(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::internal_ReadNewObject_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1194_a4c40(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kReadOnlyHeapRef => return Self::internal_ReadReadOnlyHeapRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1248_820d0(this, data, slot_accessor),
            SerializerDeserializer::kRootArray => return Self::internal_ReadRootArray_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1276_63136(this, data, slot_accessor),
            SerializerDeserializer::kStartupObjectCache => return Self::internal_ReadStartupObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1298_2b035(this, data, slot_accessor),
            SerializerDeserializer::kSharedHeapObjectCache => return Self::internal_ReadSharedHeapObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1318_f0aa7(this, data, slot_accessor),
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => return Self::internal_ReadNewMetaMap_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1334_bf7d3(this, data, slot_accessor),
            SerializerDeserializer::kExtendedMapBitFieldEx => return Self::ReadExtendedMapBitfieldEx_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => return Self::internal_ReadExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1351_edeba(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedRawExternalReference => return Self::internal_ReadRawExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1371_70c90(this, data, slot_accessor),
            SerializerDeserializer::kAttachedReference => return Self::ReadAttachedReference_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => return Self::ReadRegisterPendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kResolvePendingForwardRef => return Self::ReadResolvePendingForwardRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => return Self::internal_ReadVariableRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1470_de886(this, data, slot_accessor),
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => return Self::internal_ReadOffHeapBackingStore_u8_T_1485_411b1::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => return Self::internal_ReadApiReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1519_c6d89(this, data, slot_accessor),
            SerializerDeserializer::kExternalStringResource => return Self::ReadExternalStringResource::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kClearedWeakReference => return Self::ReadClearedWeakReference_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kWeakPrefix => return Self::ReadWeakPrefix::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedPointerPrefix => return Self::ReadTrustedPointerPrefix::<SlotAccessorForHeapObject>(this, data, slot_accessor),
            SerializerDeserializer::kInitializeSelfTrustedPointer => return Self::internal_ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1630_9a4d5(this, data, slot_accessor),
            SerializerDeserializer::kAllocateJSDispatchEntry => return Self::internal_ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1653_5aac8(this, data, slot_accessor),
            SerializerDeserializer::kJSDispatchEntry => return Self::ReadJSDispatchEntry_SlotAccessorForHeapObject::<{ deserializer_local_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kProtectedPointerPrefix => return Self::ReadProtectedPointerPrefix::<SlotAccessorForHeapObject, { deserializer_local_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef_SlotAccessorForHeapObject(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => return Self::internal_ReadTrustedExternalRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1749_c2850(this, data, slot_accessor),
            SerializerDeserializer::kRegisterFixedBackref => return Self::ReadRegisterFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => return Self::internal_ReadRootArrayConstants_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1813_a668f(this, data, slot_accessor),
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => return Self::ReadFixedRawData_SlotAccessorForHeapObject(this, data, slot_accessor),
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => return Self::internal_ReadFixedRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1886_d6148(this, data, slot_accessor),
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195 | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229 | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246 | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => return Self::ReadFixedBackref_SlotAccessorForHeapObject(this, data, slot_accessor),
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadSingleBytecodeData_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1076_7aaad(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%02x ".as_ptr(), rt::va!(data as i32));
        }
        match data {
            1 | 2 | 0 | 3 => return Self::internal_ReadNewObject_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1194_cd80a(this, data, slot_accessor),
            SerializerDeserializer::kBackref => return Self::ReadBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kReadOnlyHeapRef => return Self::internal_ReadReadOnlyHeapRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1248_388dd(this, data, slot_accessor),
            SerializerDeserializer::kRootArray => return Self::internal_ReadRootArray_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1276_3a9b7(this, data, slot_accessor),
            SerializerDeserializer::kStartupObjectCache => return Self::internal_ReadStartupObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1298_2cfe7(this, data, slot_accessor),
            SerializerDeserializer::kSharedHeapObjectCache => return Self::internal_ReadSharedHeapObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1318_086e6(this, data, slot_accessor),
            SerializerDeserializer::kNewContextlessMetaMap | SerializerDeserializer::kNewContextfulMetaMap => return Self::internal_ReadNewMetaMap_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1334_8384d(this, data, slot_accessor),
            SerializerDeserializer::kExtendedMapBitFieldEx => return Self::ReadExtendedMapBitfieldEx_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedExternalReference | SerializerDeserializer::kExternalReference => return Self::internal_ReadExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1351_20001(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedRawExternalReference => return Self::internal_ReadRawExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1371_d312a(this, data, slot_accessor),
            SerializerDeserializer::kAttachedReference => return Self::ReadAttachedReference_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kNop => return 0,
            SerializerDeserializer::kRegisterPendingForwardRef => return Self::ReadRegisterPendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kResolvePendingForwardRef => return Self::ReadResolvePendingForwardRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kSynchronize => {
                //  If we get here then that indicates that you have a mismatch between
                //  the number of GC roots when serializing and deserializing.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            SerializerDeserializer::kVariableRawData => return Self::ReadVariableRawData_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kVariableRepeatRoot => return Self::internal_ReadVariableRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1470_204fe(this, data, slot_accessor),
            SerializerDeserializer::kOffHeapBackingStore | SerializerDeserializer::kOffHeapResizableBackingStore => return Self::internal_ReadOffHeapBackingStore_u8_T_1485_411b1::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kSandboxedApiReference | SerializerDeserializer::kApiReference => return Self::internal_ReadApiReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1519_ec583(this, data, slot_accessor),
            SerializerDeserializer::kExternalStringResource => return Self::ReadExternalStringResource::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kClearedWeakReference => return Self::ReadClearedWeakReference_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kWeakPrefix => return Self::ReadWeakPrefix::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedPointerPrefix => return Self::ReadTrustedPointerPrefix::<SlotAccessorForRootSlots>(this, data, slot_accessor),
            SerializerDeserializer::kInitializeSelfTrustedPointer => return Self::internal_ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1630_95923(this, data, slot_accessor),
            SerializerDeserializer::kAllocateJSDispatchEntry => return Self::internal_ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1653_5c810(this, data, slot_accessor),
            SerializerDeserializer::kJSDispatchEntry => return Self::ReadJSDispatchEntry_SlotAccessorForRootSlots::<{ deserializer_local_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kProtectedPointerPrefix => return Self::ReadProtectedPointerPrefix::<SlotAccessorForRootSlots, { deserializer_local_isolate_section::kTrusted }>(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExportRef => return Self::ReadTrustedExportRef_SlotAccessorForRootSlots(this, data, slot_accessor),
            SerializerDeserializer::kUntrustedRef => return Self::ReadUntrustedRef(this, data, slot_accessor),
            SerializerDeserializer::kTrustedExternalRef => return Self::internal_ReadTrustedExternalRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1749_0a442(this, data, slot_accessor),
            SerializerDeserializer::kRegisterFixedBackref => return Self::ReadRegisterFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            64 | 65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 91 | 92 | 93 | 94 | 95 => return Self::internal_ReadRootArrayConstants_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1813_2f74a(this, data, slot_accessor),
            96 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 123 | 124 | 125 | 126 | 127 => return Self::ReadFixedRawData_SlotAccessorForRootSlots(this, data, slot_accessor),
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63 => return Self::internal_ReadFixedRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1886_e3f82(this, data, slot_accessor),
            128 | 129 | 130 | 131 | 132 | 133 | 134 | 135 | 136 | 137 | 138 | 139 | 140 | 141 | 142 | 143 | 144 | 145 | 146 | 147 | 148 | 149 | 150 | 151 | 152 | 153 | 154 | 155 | 156 | 157 | 158 | 159 | 160 | 161 | 162 | 163 | 164 | 165 | 166 | 167 | 168 | 169 | 170 | 171 | 172 | 173 | 174 | 175 | 176 | 177 | 178 | 179 | 180 | 181 | 182 | 183 | 184 | 185 | 186 | 187 | 188 | 189 | 190 | 191 | 192 | 193 | 194 | 195 | 196 | 197 | 198 | 199 | 200 | 201 | 202 | 203 | 204 | 205 | 206 | 207 | 208 | 209 | 210 | 211 | 212 | 213 | 214 | 215 | 216 | 217 | 218 | 219 | 220 | 221 | 222 | 223 | 224 | 225 | 226 | 227 | 228 | 229 | 230 | 231 | 232 | 233 | 234 | 235 | 236 | 237 | 238 | 239 | 240 | 241 | 242 | 243 | 244 | 245 | 246 | 247 | 248 | 249 | 250 | 251 | 252 | 253 | 254 | 255 => return Self::ReadFixedBackref_SlotAccessorForRootSlots(this, data, slot_accessor),
            _ => {}
        }
        // The above switch, including UNUSED_SERIALIZER_BYTE_CODES, covers all
        // possible bytecodes; but, clang doesn't realize this, so we have an explicit
        // UNREACHABLE here too.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadNewObject_c19a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_196c7(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer(this, slot_accessor, heap_object, descr, UPDATE_WRITE_BARRIER)
    }

    pub unsafe fn internal_ReadNewObject_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1194_a4c40(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_196c7(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadNewObject_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1194_cd80a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space = SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::internal_Decode_u8_118ce(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewObject [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
            (*this).depth_ = (*this).depth_.wrapping_add(1);
        }
        // Save the descriptor before recursing down into reading the object.
        let descr = Self::GetAndResetNextReferenceDescriptor(this);
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadObject_SnapshotSpace_196c7(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            descr,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadReadOnlyHeapRef_b0b9(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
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

    pub unsafe fn internal_ReadReadOnlyHeapRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1248_820d0(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadReadOnlyHeapRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1248_388dd(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let encoded = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let chunk_index = encoded.wrapping_shr(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32);
        let chunk_offset = (encoded & ((1 << SerializerDeserializer::kReadOnlyHeapRefOffsetBits) - 1))
            .wrapping_shl(kObjectAlignmentBits as u32);
        let read_only_space = LocalHeap::read_only_space(LocalIsolate::heap(Self::isolate(this)));
        let page =
            *vector_ReadOnlyPage_ptr::op_index_const(ReadOnlySpace::pages(read_only_space), chunk_index as usize);
        let address = ReadOnlyPage::OffsetToAddress(page, chunk_offset as usize);
        let heap_object = HeapObject::FromAddress(address);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sReadOnlyHeapRef [%u, %u] : ".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), chunk_index, chunk_offset),
            );
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadRootArray_d048(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                LocalIsolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn internal_ReadRootArray_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1276_63136(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                LocalIsolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_DirectHandle_HeapObje(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn internal_ReadRootArray_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1276_3a9b7(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let _cmp = CmpLTImpl_u32_usize(id, RootsTable::kEntriesCount);
        rt::check!(_cmp, V8_Fatal, c"id < RootsTable::kEntriesCount");
        let root_index = id as RootIndex;
        let heap_object =
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                HeapObject,
            >(
                LocalIsolate::root_handle(Self::isolate(this), root_index),
                SourceLocation::CurrentIfDebug(),
            ));
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRootArray [%u] : %s\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), id, RootsTable::name(root_index)),
            );
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_DirectHandle_HeapObjec(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            if RootsTable::IsReadOnly(root_index) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER },
        )
    }

    pub unsafe fn ReadStartupObjectCache_3f8f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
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

    pub unsafe fn internal_ReadStartupObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1298_2b035(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadStartupObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1298_2cfe7(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the startup_object_cache
        // entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::startup_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sStartupObjectCache [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), cache_index));
            ShortPrint__IO_FILE_ptr::<1>(heap_object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadSharedHeapObjectCache_502f(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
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

    pub unsafe fn internal_ReadSharedHeapObjectCache_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1318_f0aa7(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForHeapObject_Tagged_HeapObject_Ref(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadSharedHeapObjectCache_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1318_086e6(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let cache_index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        // TODO(leszeks): Could we use the address of the
        // shared_heap_object_cache entry as a Handle backing?
        let heap_object = Cast_HeapObject_Object_Tagged(
            *vector_Tagged_Object::__Cr_at_usize_ca7ed(
                Isolate::shared_heap_object_cache(Self::internal_main_thread_isolate_const_ad958(this)),
                cache_index as usize,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::WriteHeapPointer_SlotAccessorForRootSlots_Tagged_HeapObject_Refe(
            this,
            slot_accessor,
            heap_object,
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadNewMetaMap_2e2e(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_d18b7(this, space),
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sNewMetaMap [%s]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), SnapshotSpaceName(space)),
            );
        }
        SlotAccessorForHandle::<LocalIsolate>::Write_DirectHandle_HeapObject(
            &raw mut slot_accessor,
            heap_object,
            heap_object_reference_type::STRONG,
            0,
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadNewMetaMap_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1334_bf7d3(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_d18b7(this, space),
        );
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

    pub unsafe fn internal_ReadNewMetaMap_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1334_8384d(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let space: SnapshotSpace = if data == SerializerDeserializer::kNewContextlessMetaMap {
            snapshot_space::kReadOnlyHeap
        } else {
            snapshot_space::kOld
        };
        let heap_object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(
            Self::internal_ReadMetaMap_SnapshotSpace_d18b7(this, space),
        );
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

    pub unsafe fn ReadExternalReference_0fce(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_700d4(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1351_edeba(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_700d4(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1351_20001(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_ReadExternalReferenceCase_700d4(this);
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadRawExternalReference_71d4(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadRawExternalReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1371_70c90(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadRawExternalReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1371_d312a(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let mut address: usize = 0;
        SnapshotByteSource::CopyRaw(
            &raw mut (*this).source_,
            &raw mut address as *mut rt::c_void,
            kSystemPointerSize as usize,
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedRawExternalReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sRawExternalReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadVariableRepeatRoot_969c(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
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

    pub unsafe fn internal_ReadVariableRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1470_de886(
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
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_036dd(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadVariableRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1470_204fe(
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
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_56ba8(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn ReadApiReference_b161(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_3a666(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadApiReference_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1519_c6d89(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_3a666(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn internal_ReadApiReference_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1519_ec583(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let address = Self::internal_GetApiReferenceAddress_u32_3a666(
            this,
            SnapshotByteSource::GetUint30(&raw mut (*this).source_),
        );
        let mut tag = kExternalPointerNullTag;
        if data == SerializerDeserializer::kSandboxedApiReference {
            tag = Self::ReadExternalPointerTag(this);
        }
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sApiReference [%lx, %i]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), address, tag as i32),
            );
        }
        Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
            this,
            slot_accessor.object().internal_op_deref_const_34859(),
            slot_accessor.external_pointer_slot(tag),
            address,
            tag,
        )
    }

    pub unsafe fn ReadInitializeSelfTrustedPointer_ee13(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn internal_ReadInitializeSelfTrustedPointer_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1630_9a4d5(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn internal_ReadInitializeSelfTrustedPointer_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1630_95923(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
            slot_accessor.object().internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        ExposedTrustedObject::InitDontPublish_LocalIsolate_ptr(host.op_arrow(), Self::isolate(this));
        DirectHandleVector::<ExposedTrustedObject>::push_back(
            &raw mut (*this).new_exposed_trusted_objects_,
            DirectHandle::<ExposedTrustedObject>::internal_new_T_674_f08ef(
                internal_TrustedCast_T_SourceLocation_390_77a4d::<HeapObject, ExposedTrustedObject>(
                    slot_accessor.object(),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        1
    }

    pub unsafe fn ReadAllocateJSDispatchEntry_6cc9(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_05fd5(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                parameter_count as u16,
                code,
                space,
            );
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn internal_ReadAllocateJSDispatchEntry_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1653_5aac8(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_05fd5(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                parameter_count as u16,
                code,
                space,
            );
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn internal_ReadAllocateJSDispatchEntry_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1653_5c810(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
        let parameter_count = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sAllocateJSDispatchEntry [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), parameter_count),
            );
        }
        let code = internal_TrustedCast_T_SourceLocation_390_5e17d::<HeapObject, Code>(
            Self::internal_ReadObject_05fd5(this),
            SourceLocation::CurrentIfDebug(),
        );
        let space = LocalIsolate::GetJSDispatchTableSpaceFor(
            Self::isolate(this),
            HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
        );
        let mut handle =
            FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                parameter_count as u16,
                code,
                space,
            );
        vector_JSDispatchHandle::__Cr_push_back_T_7444b(&raw mut (*this).js_dispatch_entries_, handle);
        HeapObject::Relaxed_WriteField_u32(
            host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
            slot_accessor.offset() as usize,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
        );
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
            host.internal_op_deref_const_e170f(),
            handle,
            UPDATE_WRITE_BARRIER,
        );
        1
    }

    pub unsafe fn ReadUntrustedRef_52e5(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sUntrustedRef [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index));
        }
        Self::WriteHeapPointer_2473(
            this,
            slot_accessor,
            (*vector_Handle_HeapObject::op_index(&raw mut (*this).untrusted_back_refs_, index as usize))
                .internal_op_deref_const_34859(),
            Self::GetAndResetNextReferenceDescriptor(this),
            UPDATE_WRITE_BARRIER,
        )
    }

    pub unsafe fn ReadTrustedExternalRef_c5e2(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_3a666(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_ad958(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource::<SlotAccessorForHandle<LocalIsolate>>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_T_LocalIsolate_ptr_145::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_ad958(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle =
                        FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                            parameter_count,
                            code,
                            LocalIsolate::GetJSDispatchTableSpaceFor(
                                Self::isolate(this),
                                HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadTrustedExternalRef_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1749_c2850(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_3a666(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_ad958(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource::<SlotAccessorForHeapObject>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_T_LocalIsolate_ptr_145::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_ad958(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle =
                        FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                            parameter_count,
                            code,
                            LocalIsolate::GetJSDispatchTableSpaceFor(
                                Self::isolate(this),
                                HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ReadTrustedExternalRef_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1749_0a442(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let index = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        let mut entry = *vector_1b58::op_index(&raw mut (*this).external_references_, index as usize);
        match entry.tag() {
            serializer_deserializer_external_reference_kind::kExternalPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedExternalPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedExternalPointer;
                let tag = (*pointer).tag().read_unaligned();
                let address: usize = if (*pointer).is_api_reference {
                    Self::internal_GetApiReferenceAddress_u32_3a666(this, (*pointer).index().read_unaligned())
                } else {
                    ExternalReferenceTable::address(
                        Isolate::external_reference_table(Self::internal_main_thread_isolate_const_ad958(this)),
                        (*pointer).index().read_unaligned(),
                    )
                };
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : %lx, %i\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, address, tag as i32),
                    );
                }
                return Self::internal_WriteExternalPointer_Tagged_HeapObject_ExternalPointerSlot_usize_Ext_d86c4(
                    this,
                    slot_accessor.object().internal_op_deref_const_34859(),
                    slot_accessor.external_pointer_slot(tag),
                    address,
                    tag,
                );
            }
            serializer_deserializer_external_reference_kind::kCppHeapPointer => {
                let pointer =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedCppHeapPointer>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedCppHeapPointer;
                // External string resources are the only CppHeap pointers allowed.
                if (*v8_flags.p()).trace_deserialization.to_bool() {
                    PrintF(
                        c"%*sTrustedExternalRef [%u] : ExternalStringResource [%u]\n".as_ptr(),
                        rt::va!((*this).depth_, rt::EMPTY.as_ptr(), index, (*pointer).index().read_unaligned()),
                    );
                }
                return Self::WriteExternalStringResource::<SlotAccessorForRootSlots>(
                    this,
                    slot_accessor,
                    (*pointer).index().read_unaligned(),
                );
            }
            serializer_deserializer_external_reference_kind::kJSDispatch => {
                let dispatch =
                    DiscriminatedUnion_f0d8::get::<SerializerDeserializer_EncodedJSDispatchEntry>(&raw mut entry)
                        as *const SerializerDeserializer_EncodedJSDispatchEntry;
                let host = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(slot_accessor.object());
                let builtin = (*dispatch).builtin().read_unaligned() as Builtin;
                let parameter_count = (*dispatch).parameter_count().read_unaligned();
                let handle =
                    vector_JSDispatchHandle::op_index(&raw mut (*this).trusted_dispatch_handles_, index as usize);
                if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(*handle, kNullJSDispatchHandle) {
                    let code = direct_handle_T_LocalIsolate_ptr_145::<Code>(
                        Builtins::code(
                            Isolate::builtins(Self::internal_main_thread_isolate_const_ad958(this)),
                            builtin,
                        ),
                        Self::isolate(this),
                    );
                    *handle =
                        FactoryBase::<LocalFactory>::internal_NewJSDispatchHandle_u16_DirectHandle_Code_Space_ptr_01c3b(
                            LocalIsolate::factory(Self::isolate(this)) as *mut FactoryBase<LocalFactory>,
                            parameter_count,
                            code,
                            LocalIsolate::GetJSDispatchTableSpaceFor(
                                Self::isolate(this),
                                HeapObject::address(host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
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
                    host.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(),
                    slot_accessor.offset() as usize,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(handle),
                );
                WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(
                    host.internal_op_deref_const_e170f(),
                    *handle,
                    UPDATE_WRITE_BARRIER,
                );
                return 1;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReadRootArrayConstants_19ff(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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
        SlotAccessorForHandle::<LocalIsolate>::internal_Write_Tagged_HeapObject_HeapObjectReferenceType_i32_W_d6ec3(
            &raw mut slot_accessor,
            heap_object,
            ref_type,
            0,
            SKIP_WRITE_BARRIER,
        )
    }

    pub unsafe fn internal_ReadRootArrayConstants_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1813_a668f(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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

    pub unsafe fn internal_ReadRootArrayConstants_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1813_2f74a(
        this: *mut Self,
        data: u8,
        mut slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        // First kRootArrayConstantsCount roots are guaranteed to be in
        // the old space.
        let root_index = SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::internal_Decode_u8_38e19(data);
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

    pub unsafe fn ReadFixedRepeatRoot_a75d(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHandle<LocalIsolate>,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::ReadRepeatedRoot_31e5(this, slot_accessor, repeats);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadFixedRepeatRoot_SlotAccessorForHeapObject_u8_SlotAccessorForHeapObject_1886_d6148(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForHeapObject,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForHeapObject_SlotAccessorForHeapObject_i32_990_036dd(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    pub unsafe fn internal_ReadFixedRepeatRoot_SlotAccessorForRootSlots_u8_SlotAccessorForRootSlots_1886_e3f82(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessorForRootSlots,
    ) -> i32 {
        let repeats = SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Decode_u8_a5d49::<48>(data);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sFixedRepeat [%u] : ".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), repeats));
        }
        let ret_ = Self::internal_ReadRepeatedRoot_SlotAccessorForRootSlots_SlotAccessorForRootSlots_i32_990_56ba8(
            this,
            slot_accessor,
            repeats,
        );
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        ret_
    }

    #[inline]
    pub unsafe fn internal_ReadExternalReferenceCase_700d4(this: *mut Self) -> usize {
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        ExternalReferenceTable::address(
            Isolate::external_reference_table(Self::internal_main_thread_isolate_const_ad958(this)),
            reference_id,
        )
    }

    pub unsafe fn internal_GetApiReferenceAddress_u32_3a666(this: *mut Self, reference_id: u32) -> usize {
        if !Isolate::api_external_references(Self::internal_main_thread_isolate_const_ad958(this)).is_null() {
            return *Isolate::api_external_references(Self::internal_main_thread_isolate_const_ad958(this))
                .offset(reference_id as isize) as usize;
        }
        rt::fn_address(NoExternalReferencesCallback as unsafe fn())
    }

    pub unsafe fn internal_Allocate_AllocationType_u32_AllocationAlignment_9c57f(
        this: *mut Self,
        allocation: AllocationType,
        size: u32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        // The untrusted section can only allocate inside the sandbox. Strings can be
        // allocated in the shared heap, see ReadObject.
        rt::check!(!Self::InUntrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this) || (allocation == allocation_type::kOld || allocation == allocation_type::kSharedOld), V8_Fatal, c"InUntrustedSection() implies allocation == AllocationType::kOld || allocation == AllocationType::kSharedOld");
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

    #[inline]
    pub unsafe fn internal_main_thread_isolate_const_ad958(this: *const Self) -> *mut Isolate {
        LocalIsolate::AsIsolate((*this).isolate_)
    }
}

pub const Deserializer_Synchronize_expected: u8 = SerializerDeserializer::kSynchronize;

pub unsafe fn ComputeRawHashField_Isolate(
    isolate: *mut Isolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) -> u32 {
    // Make sure raw_hash_field() is computed.
    Name::EnsureHash_SharedStringAccessGuardIfNeeded_ref(
        string.op_arrow() as *mut Name,
        &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
    );
    Name::raw_hash_field(string.op_arrow() as *const Name)
}

pub unsafe fn ComputeRawHashField_LocalIsolate(
    isolate: *mut LocalIsolate,
    string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
) -> u32 {
    // Make sure raw_hash_field() is computed.
    {
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        Name::EnsureHash_SharedStringAccessGuardIfNeeded_ref(string.op_arrow() as *mut Name, {
            SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_1.p(), isolate);
            t_1.live()
        });
    }
    Name::raw_hash_field(string.op_arrow() as *const Name)
}

impl StringTableInsertionKey {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            ComputeRawHashField_Isolate(
                isolate,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    string.internal_op_deref_const_6bcd5(),
                ),
            ),
            String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_),
        );
        (*this).base.vptr = &raw const StringTableInsertionKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
    }

    pub unsafe fn ctor_LocalIsolate_ptr(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        string: DirectHandle<InternalizedString>,
        deserializing_user_code: DeserializingUserCodeOption,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(
            ComputeRawHashField_LocalIsolate(
                isolate,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    string.internal_op_deref_const_6bcd5(),
                ),
            ),
            String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_),
        );
        (*this).base.vptr = &raw const StringTableInsertionKey_VTABLE.0.0.slots as *const rt::Table;
        (*this).string_ = string;
    }

    pub unsafe fn IsMatch_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        // We want to compare the content of two strings here.
        String_::SlowEquals_SharedStringAccessGuardIfNeeded_ref(
            (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_,
            string,
            &rt::scoped(SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate)).0,
        )
    }

    pub unsafe fn IsMatch_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) -> bool {
        // We want to compare the content of two strings here.
        rt::temp!(t_1, SharedStringAccessGuardIfNeeded);
        String_::SlowEquals_SharedStringAccessGuardIfNeeded_ref(
            (*this).string_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_,
            string,
            {
                SharedStringAccessGuardIfNeeded::ctor_LocalIsolate_ptr(t_1.p(), isolate);
                t_1.live()
            },
        )
    }
}

pub unsafe fn NoExternalReferencesCallback() {
    // The following check will trigger if a function or object template
    // with references to native functions have been deserialized from
    // snapshot, but no actual external references were provided when the
    // isolate was created.
    rt::fatal!(V8_Fatal, c"No external references provided via API")
}

pub unsafe fn PostProcessExternalString(
    string: internal_Tagged_c3d49<ExternalString, Tagged_HeapObject>,
    isolate: *mut Isolate,
) {
    ExternalString::InitResourceDataAfterDeserialization(string.op_arrow(), isolate);
    Heap::RegisterExternalString(
        Isolate::heap(isolate),
        internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<ExternalString>(string),
    );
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

impl Deserializer<Isolate> {
    pub unsafe fn internal_ReadOffHeapBackingStore_u8_T_1485_f6381<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_157();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data == SerializerDeserializer::kOffHeapBackingStore {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Deserializer::<Isolate>::internal_main_thread_isolate_const_2c7a2(this),
                    byte_length as usize,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Deserializer::<Isolate>::internal_main_thread_isolate_const_2c7a2(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq::<BackingStore, __Cr_default_delete_b7b17<BackingStore>>(
                backing_store,
                std::ptr::null_mut::<rt::c_void>()
            ),
            V8_Fatal,
            c"(backing_store) != nullptr"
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
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_T_8df2d(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(
                &raw mut backing_store,
            ))
            .0,
        );
        0
    }
}

impl Deserializer<LocalIsolate> {
    pub unsafe fn internal_ReadOffHeapBackingStore_u8_T_1485_411b1<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        let byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(c"%*sOffHeapBackingStore [%u]\n".as_ptr(), rt::va!((*this).depth_, rt::EMPTY.as_ptr(), byte_length));
        }
        let mut backing_store = __Cr_unique_ptr_BackingStore_43bf7::new_157();
        let _backing_store = rt::guard(&raw mut backing_store);
        if data == SerializerDeserializer::kOffHeapBackingStore {
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::Allocate(
                    Deserializer::<LocalIsolate>::internal_main_thread_isolate_const_ad958(this),
                    byte_length as usize,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<InitializedFlagTag, bool>::base_new_T_68e01(false),
                ))
                .0,
            );
        } else {
            let max_byte_length = SnapshotByteSource::GetUint32(&raw mut (*this).source_);
            let mut page_size: usize = 0;
            let mut initial_pages: usize = 0;
            let mut max_pages: usize = 0;
            JSArrayBuffer::GetResizableBackingStorePageConfiguration(
                std::ptr::null_mut::<Isolate>(),
                byte_length as usize,
                max_byte_length as usize,
                kDontThrow,
                &raw mut page_size,
                &raw mut initial_pages,
                &raw mut max_pages,
            );
            __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
                &raw mut backing_store,
                &mut rt::scoped(BackingStore::TryAllocateAndPartiallyCommitMemory(
                    Deserializer::<LocalIsolate>::internal_main_thread_isolate_const_ad958(this),
                    byte_length as usize,
                    max_byte_length as usize,
                    page_size,
                    initial_pages,
                    max_pages,
                    wasm_memory_flag::kNotWasm,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    StrongAlias::<HasGuardRegionsTag, bool>::base_new_T_68e01(false),
                ))
                .0,
            );
        }
        rt::check!(
            !op_eq::<BackingStore, __Cr_default_delete_b7b17<BackingStore>>(
                backing_store,
                std::ptr::null_mut::<rt::c_void>()
            ),
            V8_Fatal,
            c"(backing_store) != nullptr"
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
        __Cr_vector_shared_ptr_BackingStore_ac584::__Cr_push_back_T_8df2d(
            &raw mut (*this).backing_stores_,
            &mut rt::scoped(shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(
                &raw mut backing_store,
            ))
            .0,
        );
        0
    }

    pub unsafe fn ReadExternalStringResource<SlotAccessor: Copy>(
        this: *mut Self,
        data: u8,
        slot_accessor: SlotAccessor,
    ) -> i32 {
        rt::check!(
            Self::InTrustedSection::<{ deserializer_local_isolate_section::kTrusted }>(this),
            V8_Fatal,
            c"InTrustedSection()"
        );
        let reference_id = SnapshotByteSource::GetUint30(&raw mut (*this).source_);
        if (*v8_flags.p()).trace_deserialization.to_bool() {
            PrintF(
                c"%*sExternalStringResource [%u]\n".as_ptr(),
                rt::va!((*this).depth_, rt::EMPTY.as_ptr(), reference_id),
            );
        }
        Self::WriteExternalStringResource::<SlotAccessor>(this, slot_accessor, reference_id)
    }

    pub unsafe fn WriteExternalStringResource<SlotAccessor: Copy>(
        this: *mut Self,
        slot_accessor: SlotAccessor,
        reference_id: u32,
    ) -> i32 {
        // This is unsupported currently - the wrapper is a cppgc object, which
        // can't be allocated from a background thread.
        rt::fatal!(V8_Fatal, c"External strings are not supported in off-thread deserialization")
    }
}

/// A Deserializer reads a snapshot and reconstructs the Object graph it defines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer<IsolateT> {
    pub base: SerializerDeserializer,
    /// Cached current isolate.
    pub isolate_: *mut IsolateT,
    /// Objects from the attached object descriptions in the serialized user code.
    pub attached_objects_: DirectHandleVector<HeapObject>,
    pub source_: SnapshotByteSource,
    pub magic_number_: u32,
    pub new_maps_: DirectHandleVector<Map>,
    pub new_instruction_stream_objects_: DirectHandleVector<InstructionStream>,
    pub accessor_infos_: DirectHandleVector<AccessorInfo>,
    pub interceptor_infos_: DirectHandleVector<InterceptorInfo>,
    pub function_template_infos_: DirectHandleVector<FunctionTemplateInfo>,
    pub new_scripts_: DirectHandleVector<Script>,
    pub new_exposed_trusted_objects_: DirectHandleVector<ExposedTrustedObject>,
    pub backing_stores_: __Cr_vector_shared_ptr_BackingStore_ac584,
    /// Vector of allocated objects that can be accessed by a backref, by index.
    pub back_refs_: vector_Handle_HeapObject,
    pub fixed_back_refs_: [*mut usize; SerializerDeserializer::kFixedBackrefCount as usize],
    pub num_fixed_back_refs_: u32,
    /// Vector of already allocated JSDispatchTable entries.
    pub js_dispatch_entries_: vector_JSDispatchHandle,
    pub unresolved_forward_refs_: __Cr_vector_a38e9<
        Deserializer_UnresolvedForwardRef<IsolateT>,
        allocator<Deserializer_UnresolvedForwardRef<IsolateT>>,
    >,
    pub num_unresolved_forward_refs_: i32,
    pub trusted_payload_: base_Vector_d161b<u8>,
    pub external_references_: vector_1b58,
    pub trusted_dispatch_handles_: vector_JSDispatchHandle,
    pub untrusted_back_refs_: vector_Handle_HeapObject,
    pub trusted_export_refs_: __Cr_vector_a38e9<
        pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>,
        allocator<pair<u32, Deserializer_UnresolvedForwardRef<IsolateT>>>,
    >,
    pub section_: u8,
    pub deserializing_user_code_: bool,
    pub next_reference_is_weak_: bool,
    pub next_reference_is_trusted_pointer_: bool,
    pub next_reference_is_protected_pointer: bool,
    /// TODO(6593): generalize rehashing, and remove this flag.
    pub should_rehash_: bool,
    pub to_rehash_: DirectHandleVector<HeapObject>,
    pub no_gc_stats_: Deserializer_DisableGCStats<IsolateT>,
    pub depth_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_vtable<IsolateT> {
    pub destroy: unsafe fn(*mut Deserializer<IsolateT>),
    pub delete: unsafe fn(*mut Deserializer<IsolateT>),
    pub VisitRootPointers: unsafe fn(*mut Deserializer<IsolateT>, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut Deserializer<IsolateT>, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut Deserializer<IsolateT>, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut Deserializer<IsolateT>, usize, usize),
    pub Synchronize: unsafe fn(*mut Deserializer<IsolateT>, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const Deserializer<IsolateT>) -> GarbageCollector,
}

pub static Deserializer_Isolate_VTABLE: rt::Const<(rt::VTable<Deserializer_vtable<Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Deserializer_vtable::<Isolate> {
            destroy: Deserializer::<Isolate>::internal_dtor_3c613,
            delete: |p0| unsafe {
                Deserializer::<Isolate>::internal_dtor_3c613(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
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
            Synchronize: Deserializer::<Isolate>::internal_Synchronize_SyncTag_70fcf,
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

pub static Deserializer_LocalIsolate_VTABLE: rt::Const<(rt::VTable<Deserializer_vtable<LocalIsolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Deserializer_vtable::<LocalIsolate> {
            destroy: Deserializer::<LocalIsolate>::internal_dtor_f57b6,
            delete: |p0| unsafe {
                Deserializer::<LocalIsolate>::internal_dtor_f57b6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<LocalIsolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_06c2c(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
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
            Synchronize: Deserializer::<LocalIsolate>::internal_Synchronize_SyncTag_e8938,
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

pub type Deserializer_SnapshotTrustLevel = i32;
pub mod deserializer_snapshot_trust_level {
    /// Fully trusted (e.g., read-only snapshot).
    pub const kTrusted: i32 = 0;
    /// An untrusted section followed by a trusted section (e.g., code caches).
    pub const kUntrustedWithTrustedSection: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_ReferenceDescriptor<IsolateT> {
    pub type_: HeapObjectReferenceType,
    pub is_trusted_pointer: bool,
    pub is_protected_pointer: bool,
    pub _of: std::marker::PhantomData<IsolateT>,
}

/// Unresolved forward references (registered with kRegisterPendingForwardRef)
/// are collected in order as (object, field offset) pairs. The subsequent
/// forward ref resolution (with kResolvePendingForwardRef) accesses this
/// vector by index.
///
/// The vector is cleared when there are no more unresolved forward refs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_UnresolvedForwardRef<IsolateT> {
    pub object: Handle<HeapObject>,
    pub offset: i32,
    pub descr: Deserializer_ReferenceDescriptor<IsolateT>,
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> Deserializer_UnresolvedForwardRef<IsolateT> {
    #[inline]
    pub unsafe fn new(
        object: Handle<HeapObject>,
        offset: i32,
        descr: Deserializer_ReferenceDescriptor<IsolateT>,
    ) -> Self {
        Self { object, offset, descr, _of: std::marker::PhantomData }
    }
}

/// With the sandbox, the SnapshotTrustLevel decides which sections a snapshot
/// has. Without the sandbox, every snapshot has a single section that combines
/// both and is trusted as a whole.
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

/// Do not collect any gc stats during deserialization since objects might
/// be in an invalid state
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deserializer_DisableGCStats<IsolateT> {
    pub original_gc_stats_: u32,
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> Deserializer_DisableGCStats<IsolateT> {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            original_gc_stats_: __atomic_base_ForceState_0::to_u32(&raw const (*TracingFlags_gc_stats.p()).base.base),
            _of: std::marker::PhantomData,
        };
        __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::op_assign(TracingFlags_gc_stats.p(), 0);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::op_assign(
            TracingFlags_gc_stats.p(),
            (*this).original_gc_stats_,
        );
    }
}

pub type DeserializingUserCodeOption = i32;
pub mod deserializing_user_code_option {
    pub const kNotDeserializingUserCode: i32 = 0;
    pub const kIsDeserializingUserCode: i32 = 1;
}

/// Used to insert a deserialized internalized string into the string table.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKey {
    pub base: StringTableKey,
    pub string_: DirectHandle<InternalizedString>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableInsertionKey_vtable {
    pub destroy: unsafe fn(*mut StringTableInsertionKey),
    pub delete: unsafe fn(*mut StringTableInsertionKey),
    pub IsThinString: unsafe fn(*mut StringTableInsertionKey) -> bool,
    pub UnwrapThinString:
        unsafe fn(*mut StringTableInsertionKey) -> internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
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
    pub unsafe fn GetHandleForInsertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).string_
    }
}
