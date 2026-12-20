// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-inl.h, src/snapshot/serializer.cc, src/snapshot/serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kArrayBufferExtensionTag, kExternalStringResourceDataTag, kNullCppHeapPointer_,
    kNullExternalPointer_,
};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_primitive::{String__ExternalOneByteStringResource_vtable, String__ExternalStringResource_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::partial_sort::partial_sort___wrap_iter_u32_ptr_Lambda;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_CodeAddressMap;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_BackrefLocation, vector_BigO, vector_JsType, vector_ReadOnlyPage_ptr, vector_i16, vector_i32,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_JSDispatchHandle_u32};
use crate::opaque::{JSDispatchHandleAliasTag, ResizableFlagTag};
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5};
use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_9936,
    TemplateHashMapImpl_void_ptr_9936_Impl, kDefaultHashMapCapacity,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{
    CmpEQImpl_usize, CmpGTImpl_i32_i32, CmpLEImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_3247d, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_CheckOnFailure_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::external_reference_encoder::{ExternalReferenceEncoder, ExternalReferenceEncoder_Value};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, CODE_LO_SPACE, CODE_SPACE, DeoptimizeKind, GarbageCollector, HeapObjectReferenceType, LO_SPACE,
    NEW_LO_SPACE, NEW_SPACE, OLD_SPACE, PtrComprCageBase, RO_SPACE, SHARED_LO_SPACE, SHARED_SPACE,
    SHARED_TRUSTED_LO_SPACE, SHARED_TRUSTED_SPACE, TRUSTED_LO_SPACE, TRUSTED_SPACE, TrustedPointerMode,
    allocation_type, heap_object_reference_type, kCharSize, kCppHeapPointerSlotSize, kExternalPointerSlotSize,
    kJSDispatchHandleSize, kNullJSDispatchHandle, kObjectAlignmentBits, kPointerAlignment, kShortSize,
    kSystemPointerSize, kTaggedSize, kTaggedSizeLog2, kTrustedPointerSize,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLEImpl_usize_u32};
use crate::src::copies::base::macros::{IsAligned_i32_i32, IsAligned_usize_isize, RoundUp_i32};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_CodeAddressMap_0;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandleVector;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, handle_HeapObject, internal_handle_T_Isolate_ptr_72_3c72b,
    internal_handle_T_Isolate_ptr_72_f71df,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::visit_object::VisitObjectBody_Tagged_Map;
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag, Logger};
use crate::src::logging::log::{CodeEventLogger, V8FileLogger};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, Is_Code_HeapObject, TrustedCast_Tagged_HeapObject,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot, ProtectedMaybeObjectSlot,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::heap_object::{
    HeapObject, IsCode_Tagged_HeapObject, IsExposedTrustedObject, IsExternalOneByteString_Tagged_HeapObject,
    IsExternalString_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject, IsJSArrayBuffer_Tagged_HeapObject,
    IsJSTypedArray_Tagged_HeapObject, IsScopeInfo_Tagged_HeapObject, IsSeqString_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject, IsString, IsThinString_Tagged_HeapObject,
    IsUncompiledDataWithPreparseDataAndJob, IsUncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::instance_type::{
    IsAccessorInfo_InstanceType, IsExternalString_InstanceType, IsForeign_InstanceType,
    IsFunctionTemplateInfo_InstanceType, IsInterceptorInfo_InstanceType, IsJSArrayBuffer_InstanceType,
    IsJSExternalObject_InstanceType, IsJSTypedArray_InstanceType, IsNativeContext_InstanceType, IsScript_InstanceType,
    IsSlicedString_InstanceType,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::map::{ExtendedMap, IsExtendedMap_Tagged_HeapObject, IsMetaMap_Tagged_HeapObject, Map};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsHeapObject_Tagged_HeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, kVariableSizeSentinel};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsInaccessible;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SlotBase, SlotBase_FullObjectSlot_usize_8,
    TrustedPointerSlot, internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalTwoByteString, InternalizedString, SeqOneByteString, SeqString,
    SeqTwoByteString, String_, String__FlatContent, ThinString,
};
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_ArrayList_Undefined, Tagged_Union_Smi_FixedArray,
    internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::{ShortPrint__IO_FILE_ptr, TaggedImpl};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, root_index};
use crate::src::sandbox::cppheap_pointer_tag::kExternalStringResourceTag;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::snapshot::references::{
    SerializerReference, SerializerReferenceMap, SnapshotSpace, kNumberOfSnapshotSpaces, snapshot_space,
};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace,
    SerializerDeserializer_BytecodeValueEncoder_128_0_127, SerializerDeserializer_BytecodeValueEncoder_48_2_17,
    SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex, SerializerDeserializer_BytecodeValueEncoder_96_1_32,
    SerializerDeserializer_SlotType, SerializerDeserializer_VariableRepeatRootCount, serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::allocation::{NewArray, internal_DeleteArray_T_63_a7703};
use crate::src::utils::identity_map::{IdentityMap_IteratableScope, IdentityMap_Iterator_, internal_IdentityMap_03147};
use crate::src::utils::memcopy::CopyChars_u16_u8;
use crate::src::utils::utils::{ComputeAddressHash, PrintF};
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::offset_of;

impl Serializer {
    // Include the non-inl header before the rest of the headers.

    /// Compares obj with not_mapped_symbol root. When V8_EXTERNAL_CODE_SPACE is
    /// enabled it compares full pointers.
    #[inline(always)]
    pub unsafe fn IsNotMappedSymbol(this: *const Self, obj: Tagged_HeapObject) -> bool {
        let not_mapped_symbol = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).not_mapped_symbol().base.base.base,
        );
        // It's possible that an InstructionStream object might have the same
        // compressed value as the not_mapped_symbol, so we must compare full
        // pointers.
        // TODO(v8:11880): Avoid the need for this special case by never putting
        // InstructionStream references anywhere except the CodeDadaContainer
        // objects. In particular, the InstructionStream objects should not appear
        // in serializer's identity map. This should be possible once the
        // IsolateData::builtins table is migrated to contain Code
        // references.
        obj.base.ptr() == not_mapped_symbol.base.ptr()
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32>) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = &raw const Serializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).sink_ = SnapshotByteSink::new();
        (*this).isolate_ = isolate;
        (*this).reference_map_ = SerializerReferenceMap::new(isolate);
        ExternalReferenceEncoder::ctor(&raw mut (*this).external_reference_encoder_, isolate);
        RootIndexMap::ctor(&raw mut (*this).root_index_map_, isolate);
        (*this).code_address_map_ = unique_ptr_CodeAddressMap::new_157();
        (*this).code_buffer_ = vector_JsType::new();
        (*this).deferred_objects_ = GlobalHandleVector::<HeapObject>::new(Isolate::heap(isolate));
        (*this).num_back_refs_ = 0;
        (*this).backref_locations_ = vector_BackrefLocation::new();
        (*this).backref_counts_ = vector_BigO::new();
        (*this).dispatch_handle_map_ = unordered_map_JSDispatchHandle_u32::new();
        (*this).next_forward_ref_id_ = 0;
        (*this).unresolved_forward_refs_ = 0;
        (*this).forward_refs_per_pending_object_ = internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_new_Heap_ptr_DefaultAllocationPolicy_925b7(Isolate::heap(isolate), rt::zeroed!(DefaultAllocationPolicy));
        (*this).seen_backing_stores_index_ = 1;
        (*this).recursion_depth_ = 0;
        (*this).flags_ = flags;
        (*this).serializer_tracks_serialization_statistics_ = true;
        (*this).allocation_size_ = [0, 0, 0, 0];
    }

    pub unsafe fn CountAllocation(this: *mut Self, map: internal_Tagged_c3d49<Map>, size: i32, space: SnapshotSpace) {
        let space_number = space as i32;
        let p_1 = (&raw mut (*this).allocation_size_ as *mut usize).offset(space_number as isize);
        *p_1 = (*p_1).wrapping_add(size as usize);
    }

    pub unsafe fn TotalAllocationSize(this: *const Self) -> i32 {
        let mut sum: i32 = 0;
        for space in 0..kNumberOfSnapshotSpaces {
            sum =
                sum.wrapping_add(*(&raw const (*this).allocation_size_ as *const usize).offset(space as isize) as i32);
        }
        sum
    }
}

pub unsafe fn ToString(space: SnapshotSpace) -> *const i8 {
    match space {
        snapshot_space::kReadOnlyHeap => return c"ReadOnlyHeap".as_ptr(),
        snapshot_space::kOld => return c"Old".as_ptr(),
        snapshot_space::kCode => return c"Code".as_ptr(),
        snapshot_space::kTrusted => return c"Trusted".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl Serializer {
    pub unsafe fn OutputStatistics(this: *mut Self, name: *const i8) {
        if !(*v8_flags.p()).serialization_statistics.to_bool() {
            return;
        }
        PrintF(c"%s:\n".as_ptr(), rt::va!(name));
        if !Self::serializer_tracks_serialization_statistics(this) {
            PrintF(c"  <serialization statistics are not tracked>\n".as_ptr(), rt::va!());
            return;
        }
        PrintF(c"  Spaces (bytes):\n".as_ptr(), rt::va!());
        for space in rt::values_in(Serializer_OutputStatistics_kAllSnapshotSpaces.p()) {
            PrintF(c"%16s".as_ptr(), rt::va!(ToString(space)));
        }
        PrintF(c"\n".as_ptr(), rt::va!());
        for space in rt::values_in(Serializer_OutputStatistics_kAllSnapshotSpaces.p()) {
            PrintF(
                c"%16zu".as_ptr(),
                rt::va!(*(&raw mut (*this).allocation_size_ as *mut usize).offset(space as isize)),
            );
        }
        PrintF(c"\n".as_ptr(), rt::va!());
    }
}

pub static Serializer_OutputStatistics_kAllSnapshotSpaces: rt::Const<[SnapshotSpace; 3]> =
    rt::Const::new([snapshot_space::kReadOnlyHeap, snapshot_space::kOld, snapshot_space::kCode]);

impl Serializer {
    pub unsafe fn SerializeDeferredObjects(this: *mut Self) {
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c"Serializing deferred objects\n".as_ptr(), rt::va!());
        }
        let while_with_handle_isolate = Self::isolate(this);
        let mut should_exit = GlobalHandleVector::<HeapObject>::empty(&raw const (*this).deferred_objects_);
        let mut while_with_handle_it: i32 = 0;
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(while_with_handle_isolate));
                while !GlobalHandleVector::<HeapObject>::empty(&raw const (*this).deferred_objects_)
                    && (while_with_handle_it < 1024 || {
                        should_exit = false;
                        false
                    })
                {
                    'next: {
                        let obj = handle_HeapObject(
                            GlobalHandleVector::<HeapObject>::Pop(&raw mut (*this).deferred_objects_),
                            Self::isolate(this),
                        );
                        let back_reference = SerializerReferenceMap::LookupReference_DirectHandle_HeapObject(
                            Self::reference_map(this),
                            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(obj),
                        );
                        if !back_reference.is_null() {
                            if (*v8_flags.p()).trace_serializer.to_bool() {
                                PrintF(c" Deferred heap object ".as_ptr(), rt::va!());
                                ShortPrint__IO_FILE_ptr::<1>(obj.internal_op_deref_const_34859().base, *stdout.p());
                                PrintF(c" was already serialized\n".as_ptr(), rt::va!());
                            }
                            break 'next;
                        }
                        if (*v8_flags.p()).trace_serializer.to_bool() {
                            PrintF(c" Encoding deferred heap object\n".as_ptr(), rt::va!());
                        }
                        ((**(this as *const *const Serializer_vtable)).SerializeDeferredObject)(
                            this,
                            rt::same_bytes(obj),
                        );
                    }
                    while_with_handle_it = while_with_handle_it.wrapping_add(1);
                }
            }
            while_with_handle_it = 0;
        }
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kSynchronize,
            c"Finished with deferred objects".as_ptr(),
        );
    }

    pub unsafe fn SerializeDeferredObject(this: *mut Self, obj: Handle<HeapObject>) {
        let mut obj_serializer = Serializer_ObjectSerializer::new(this, obj, &raw mut (*this).sink_);
        let _obj_serializer = rt::guard(&raw mut obj_serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut obj_serializer, serializer_deserializer_slot_type::kAnySlot);
    }

    pub unsafe fn SerializeObject(
        this: *mut Self,
        mut obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        if IsInaccessible(obj.internal_op_deref_const_34859()) {
            // Only some roots are inaccessible.
            Self::SerializeRoot(this, obj.internal_op_deref_const_34859());
            return;
        }
        if IsThinString_Tagged_HeapObject(obj.internal_op_deref_const_34859()) {
            // ThinStrings are just an indirection to an internalized string, so elide
            // the indirection and serialize the actual string directly.
            obj = Handle::<HeapObject>::new_T_172::<InternalizedString>(internal_handle_T_Isolate_ptr_72_3c72b::<
                InternalizedString,
            >(
                ThinString::actual(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ThinString>(
                        obj.internal_op_deref_const_34859(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                Self::isolate(this),
            ));
        } else if Is_Code_HeapObject(obj.internal_op_deref_const_34859()) {
            let code = TrustedCast_Tagged_HeapObject::<Code>(
                obj.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            );
            // The only expected Code objects here are baseline code and builtins.
            if Code::kind(code.op_arrow()) == code_kind::BASELINE {
                // For now just serialize the BytecodeArray instead of baseline code.
                // TODO(v8:11429,pthier): Handle Baseline code in cases we want to
                // serialize it.
                rt::check!(OutsideSandbox(code.base.address()), V8_Fatal, c"OutsideSandbox(code.address())");
                obj = Handle::<HeapObject>::new_T_172::<internal_Union_e13b5<BytecodeArray, InterpreterData>>(
                    internal_handle_T_Isolate_ptr_72_f71df::<BytecodeArray, InterpreterData>(
                        Code::bytecode_or_interpreter_data(code.op_arrow()),
                        Self::isolate(this),
                    ),
                );
            } else {
                rt::check!(Code::is_builtin(code.op_arrow()), V8_Fatal, c"code->is_builtin()");
            }
        }
        ((**(this as *const *const Serializer_vtable)).SerializeObjectImpl)(this, rt::same_bytes(obj), slot_type);
    }

    pub unsafe fn MustBeDeferred(this: *mut Self, object: Tagged_HeapObject) -> bool { false }

    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.op_lt(end.base) {
            Self::SerializeRootObject(this, current);
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut current.base);
        }
    }

    pub unsafe fn SerializeRootObject(this: *mut Self, slot: FullObjectSlot) {
        let o = slot.op_deref();
        if IsSmi_Tagged_Object(o) {
            Self::PutSmiRoot(this, slot);
        } else {
            Self::SerializeObject(
                this,
                Handle::<HeapObject>::new_usize_ptr(slot.base.location()),
                serializer_deserializer_slot_type::kAnySlot,
            );
        }
    }

    /// Returns true if the object was successfully serialized as a root.
    pub unsafe fn SerializeRoot(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        let mut root_index: RootIndex = 0;
        // Derived serializers are responsible for determining if the root has
        // actually been serialized before calling this.
        if RootIndexMap::Lookup(Self::root_index_map(this), obj, &raw mut root_index) {
            Self::PutRoot(this, root_index);
            return true;
        }
        false
    }

    /// Returns true if the object was successfully serialized as back reference.
    pub unsafe fn SerializeBackReference(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        let reference = SerializerReferenceMap::LookupReference(&raw const (*this).reference_map_, obj);
        if reference.is_null() {
            return false;
        }
        // Encode the location of an already deserialized object in order to write
        // its location into a later object.  We can encode the location as an
        // offset from the start of the deserialized objects or as an offset
        // backwards from the current allocation pointer.
        if (*reference).is_attached_reference() {
            if (*v8_flags.p()).trace_serializer.to_bool() {
                PrintF(c" Encoding attached reference %d\n".as_ptr(), rt::va!((*reference).attached_reference_index()));
            }
            Self::PutAttachedReference(this, *reference);
        } else {
            if (*v8_flags.p()).trace_serializer.to_bool() {
                PrintF(c" Encoding back reference to: ".as_ptr(), rt::va!());
                ShortPrint__IO_FILE_ptr::<1>(obj.base, *stdout.p());
                PrintF(c"\n".as_ptr(), rt::va!());
            }
            Self::PutBackReference(this, obj, *reference);
        }
        true
    }

    /// Returns true if the object was successfully serialized as pending object.
    pub unsafe fn SerializePendingObject(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        let refs_to_object = internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::Find(
            &raw const (*this).forward_refs_per_pending_object_,
            Tagged_Object::new_TaggedImpl_1_usize(obj.base),
        );
        if refs_to_object.is_null() {
            return false;
        }
        Self::PutPendingForwardReference(this, refs_to_object);
        true
    }

    /// Returns true if the given heap object is a bytecode handler code object.
    pub unsafe fn ObjectIsBytecodeHandler(this: *const Self, obj: Tagged_HeapObject) -> bool {
        if !Is_Code_HeapObject(obj) {
            return false;
        }
        let code = TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug());
        Code::kind(code.op_arrow()) == code_kind::BYTECODE_HANDLER
    }

    pub unsafe fn PutRoot(this: *mut Self, root: RootIndex) {
        let root_index = root as i32;
        let object =
            Cast_HeapObject_Object_Tagged(Isolate::root(Self::isolate(this), root), SourceLocation::CurrentIfDebug());
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c" Encoding root %d:".as_ptr(), rt::va!(root_index));
            ShortPrint__IO_FILE_ptr::<1>(object.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        rt::check!(!RootsTable::IsInTrustedObjectMapList(root) || (RootsTable::IsInSerializableTrustedObjectMapList(root) || Self::allow_serializing_all_trusted_objects(this)), V8_Fatal, c"RootsTable::IsInTrustedObjectMapList(root) implies RootsTable::IsInSerializableTrustedObjectMapList(root) || allow_serializing_all_trusted_objects()");
        // Assert that the first 32 root array items are a conscious choice. They are
        // chosen so that the most common ones can be encoded more efficiently.
        const { assert!(root_index::kArgumentsMarker as i32 == SerializerDeserializer::kRootArrayConstantsCount) };
        // TODO(ulan): Check that it works with young large objects.
        if root_index < SerializerDeserializer::kRootArrayConstantsCount
            && !HeapLayout::InYoungGeneration_Tagged_HeapObject(object)
        {
            SnapshotByteSink::Put(
                &raw mut (*this).sink_,
                SerializerDeserializer_BytecodeValueEncoder_64_0_31_RootIndex::Encode_RootIndex(root),
                c"RootConstant".as_ptr(),
            );
        } else {
            SnapshotByteSink::Put(
                &raw mut (*this).sink_,
                SerializerDeserializer::kRootArray,
                c"RootSerialization".as_ptr(),
            );
            SnapshotByteSink::PutUint30(&raw mut (*this).sink_, root_index as u32, c"root_index".as_ptr());
        }
    }

    pub unsafe fn PutSmiRoot(this: *mut Self, slot: FullObjectSlot) {
        // Serializing a smi root in compressed pointer builds will serialize the
        // full object slot (of kSystemPointerSize) to avoid complications during
        // deserialization (endianness or smi sequences).
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Encode_i32_c2fe7::<96>(
                Serializer_PutSmiRoot_size_in_tagged,
            ),
            c"Smi".as_ptr(),
        );
        let mut raw_value = Cast_Smi_Object_Tagged(slot.op_deref(), SourceLocation::CurrentIfDebug()).base.ptr();
        let raw_value_as_bytes = &raw mut raw_value as *const u8;
        SnapshotByteSink::PutRaw(
            &raw mut (*this).sink_,
            raw_value_as_bytes,
            Serializer_PutSmiRoot_bytes_to_output as usize,
            c"Bytes".as_ptr(),
        );
    }
}

pub const Serializer_PutSmiRoot_bytes_to_output: i32 = internal_kSlotDataSize_e5c4a as i32;

pub const Serializer_PutSmiRoot_size_in_tagged: i32 = internal_kSlotDataSize_e5c4a as i32 >> kTaggedSizeLog2;

impl Serializer {
    pub unsafe fn PutBackReference(this: *mut Self, object: Tagged_HeapObject, reference: SerializerReference) {
        let index = reference.back_ref_index();
        let pos = SnapshotByteSink::Position(&raw const (*this).sink_);
        SnapshotByteSink::Put(&raw mut (*this).sink_, SerializerDeserializer::kBackref, c"Backref".as_ptr());
        SnapshotByteSink::PutUint30(&raw mut (*this).sink_, index, c"BackRefIndex".as_ptr());
        let len = checked_cast_u8_CheckOnFailure_usize(
            SnapshotByteSink::Position(&raw const (*this).sink_).wrapping_sub(pos),
        );
        vector_BackrefLocation::__Cr_push_back_T_780bf(
            &raw mut (*this).backref_locations_,
            Serializer_BackrefLocation { position: pos, index, length: len },
        );
        if index as usize >= vector_BigO::size(&raw const (*this).backref_counts_) {
            vector_BigO::resize_T(&raw mut (*this).backref_counts_, (*this).num_back_refs_ as usize, &0);
        }
        let p_1 = vector_BigO::op_index(&raw mut (*this).backref_counts_, index as usize);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn PutAttachedReference(this: *mut Self, reference: SerializerReference) {
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kAttachedReference,
            c"AttachedRef".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).sink_,
            reference.attached_reference_index(),
            c"AttachedRefIndex".as_ptr(),
        );
    }

    pub unsafe fn PutRepeatRoot(this: *mut Self, repeat_count: i32, root_index: RootIndex) {
        if repeat_count <= SerializerDeserializer::kLastEncodableFixedRepeatRootCount {
            SnapshotByteSink::Put(
                &raw mut (*this).sink_,
                SerializerDeserializer_BytecodeValueEncoder_48_2_17::internal_Encode_i32_c2fe7::<48>(repeat_count),
                c"FixedRepeatRoot".as_ptr(),
            );
        } else {
            SnapshotByteSink::Put(
                &raw mut (*this).sink_,
                SerializerDeserializer::kVariableRepeatRoot,
                c"VariableRepeatRoot".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).sink_,
                SerializerDeserializer_VariableRepeatRootCount::Encode(repeat_count) as u32,
                c"repeat count".as_ptr(),
            );
        }
        SnapshotByteSink::Put(&raw mut (*this).sink_, root_index as u8, c"root index".as_ptr());
    }

    /// Emit a marker noting that this slot is a forward reference to the an
    /// object which has not yet been serialized.
    pub unsafe fn PutPendingForwardReference(this: *mut Self, refs: *mut *mut vector_i32) {
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kRegisterPendingForwardRef,
            c"RegisterPendingForwardRef".as_ptr(),
        );
        (*this).unresolved_forward_refs_ = (*this).unresolved_forward_refs_.wrapping_add(1);
        // Register the current slot with the pending object.
        let forward_ref_id = (*this).next_forward_ref_id_;
        (*this).next_forward_ref_id_ = forward_ref_id.wrapping_add(1);
        if (*refs).is_null() {
            // The IdentityMap holding the pending object reference vectors does not
            // support non-trivial types; in particular it doesn't support destructors
            // on values. So, we manually allocate a vector with new, and delete it when
            // resolving the pending object.
            *refs = rt::new_at(rt::operator_new(size_of::<vector_i32>()) as *mut vector_i32, vector_i32::new());
        }
        vector_i32::__Cr_push_back_T_7444b(*refs, forward_ref_id);
    }

    /// Resolve the given previously registered forward reference to the current
    /// object.
    pub unsafe fn ResolvePendingForwardReference(this: *mut Self, forward_reference_id: i32) {
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kResolvePendingForwardRef,
            c"ResolvePendingForwardRef".as_ptr(),
        );
        SnapshotByteSink::PutUint30(&raw mut (*this).sink_, forward_reference_id as u32, c"with this index".as_ptr());
        (*this).unresolved_forward_refs_ = (*this).unresolved_forward_refs_.wrapping_sub(1);
        // If there are no more unresolved forward refs, reset the forward ref id to
        // zero so that future forward refs compress better.
        if (*this).unresolved_forward_refs_ == 0 {
            (*this).next_forward_ref_id_ = 0;
        }
    }

    pub unsafe fn EncodeExternalReference(this: *mut Self, addr: usize) -> ExternalReferenceEncoder_Value {
        let result = ExternalReferenceEncoder::TryEncode(&raw const (*this).external_reference_encoder_, addr);
        if result.v8_IsNothing_const_179c1() {
            let addr_ptr = addr as *mut rt::c_void;
            OS::PrintError(c"Unknown external reference %p.\n".as_ptr(), rt::va!(addr_ptr));
            OS::PrintError(c"%s\n".as_ptr(), rt::va!(ExternalReferenceTable::ResolveSymbol(addr_ptr)));
            OS::Abort();
        }
        Maybe::<ExternalReferenceEncoder_Value>::v8_FromJust_const_fc48b(&raw const result)
    }

    /// Returns true if the sandboxed external reference was serialized as a
    /// reference into the trusted section.
    /// The untrusted section must not contain external pointers or their tags, so
    /// it refers to them by index into a table in the trusted section.
    pub unsafe fn SerializeTrustedExternalReference(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
        tag: ExternalPointerTag,
    ) -> bool {
        let trusted: *mut TrustedSectionSerializer =
            ((**(this as *const *const Serializer_vtable)).trusted_serializer)(this);
        if trusted.is_null() {
            return false;
        }
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kTrustedExternalRef,
            c"TrustedExternalRef".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).sink_,
            TrustedSectionSerializer::AddExternalReference(trusted, reference, tag),
            c"TrustedExternalRefIndex".as_ptr(),
        );
        true
    }

    /// Returns true if the resource of an external string was serialized as a
    /// reference into the trusted section, see kExternalStringResource.
    pub unsafe fn SerializeTrustedExternalStringResource(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
    ) -> bool {
        let trusted: *mut TrustedSectionSerializer =
            ((**(this as *const *const Serializer_vtable)).trusted_serializer)(this);
        if trusted.is_null() {
            return false;
        }
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kTrustedExternalRef,
            c"TrustedExternalRef".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).sink_,
            TrustedSectionSerializer::AddCppHeapPointer(trusted, reference, kExternalStringResourceTag),
            c"TrustedExternalRefIndex".as_ptr(),
        );
        true
    }

    /// Returns true if |obj| was serialized as a reference to an export of the
    /// trusted section.
    /// The untrusted section can only reach exposed trusted objects, and exports
    /// all of them. Which trusted objects a code cache may contain is decided by
    /// SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOT_LIST (see Serializer::PutRoot).
    pub unsafe fn SerializeTrustedExport(this: *mut Self, obj: Tagged_HeapObject) -> bool {
        let trusted: *mut TrustedSectionSerializer =
            ((**(this as *const *const Serializer_vtable)).trusted_serializer)(this);
        if trusted.is_null() || !IsExposedTrustedObject(obj) {
            return false;
        }
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c" Encoding trusted export reference to: ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>(obj.base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kTrustedExportRef,
            c"TrustedExportRef".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).sink_,
            TrustedSectionSerializer::Export(trusted, obj),
            c"TrustedExportIndex".as_ptr(),
        );
        true
    }

    /// Register that the given object shouldn't be immediately serialized, but
    /// will be serialized later and any references to it should be pending forward
    /// references.
    pub unsafe fn RegisterObjectIsPending(this: *mut Self, obj: Tagged_HeapObject) {
        if Self::IsNotMappedSymbol(this, obj) {
            return;
        }
        // Add the given object to the pending objects -> forward refs map.
        internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::FindOrInsert(
            &raw mut (*this).forward_refs_per_pending_object_,
            Tagged_Object::new_TaggedImpl_1_usize(obj.base),
        );
        // If the above emplace didn't actually add the object, then the object must
        // already have been registered pending by deferring. It might not be in the
        // deferred objects queue though, since it may be the very object we just
        // popped off that queue, so just check that it can be deferred.
    }

    /// Resolve the given pending object reference with the current object.
    pub unsafe fn ResolvePendingObject(this: *mut Self, obj: Tagged_HeapObject) {
        if Self::IsNotMappedSymbol(this, obj) {
            return;
        }
        let mut refs = std::ptr::null_mut::<vector_i32>();
        rt::check!(
            internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::Delete(
                &raw mut (*this).forward_refs_per_pending_object_,
                Tagged_Object::new_TaggedImpl_1_usize(obj.base),
                &raw mut refs
            ),
            V8_Fatal,
            c"forward_refs_per_pending_object_.Delete(obj, &refs)"
        );
        if !refs.is_null() {
            for index in rt::values(vector_i32::begin(refs).__i_, vector_i32::end(refs).__i_) {
                Self::ResolvePendingForwardReference(this, index);
            }
            // See PutPendingForwardReference -- we have to manually manage the memory
            // of non-trivial IdentityMap values.
            if !refs.is_null() {
                vector_i32::__Cr_dtor_6810b(refs);
                rt::operator_delete(refs as *mut rt::c_void);
            }
        }
    }

    pub unsafe fn OptimizeBackReferences(this: *mut Self) {
        let mut candidates = vector_BigO::new();
        let _candidates = rt::guard(&raw mut candidates);
        let mut i: u32 = 0;
        while (i as usize) < vector_BigO::size(&raw const (*this).backref_counts_) {
            if *vector_BigO::op_index(&raw mut (*this).backref_counts_, i as usize) >= 2 {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut candidates, i);
            }
            i = i.wrapping_add(1);
        }
        if vector_BigO::empty(&raw const candidates) {
            vector_BackrefLocation::__Cr_clear_b473f(&raw mut (*this).backref_locations_);
            vector_BigO::__Cr_clear_b473f(&raw mut (*this).backref_counts_);
            return;
        }
        if vector_BigO::size(&raw const candidates) > SerializerDeserializer::kFixedBackrefCount as usize {
            partial_sort___wrap_iter_u32_ptr_Lambda(
                vector_BigO::begin(&raw mut candidates),
                vector_BigO::begin(&raw mut candidates)
                    .__Cr_op_add_isize_const_972f5(SerializerDeserializer::kFixedBackrefCount as isize),
                vector_BigO::end(&raw mut candidates),
                Serializer_OptimizeBackReferences_Lambda { this_: this },
            );
            vector_BigO::__Cr_resize_usize_4583c(
                &raw mut candidates,
                SerializerDeserializer::kFixedBackrefCount as usize,
            );
        }
        // -1: not selected; -2: selected, awaiting 1st occurrence; >= 0: fixed slot.
        rt::local!(fixed_slot, vector_i16);
        vector_i16::__Cr_ctor_usize_T_653eb(fixed_slot, vector_BigO::size(&raw const (*this).backref_counts_), &-1);
        let _fixed_slot = rt::guard(fixed_slot);
        for index in
            rt::values(vector_BigO::begin(&raw mut candidates).__i_, vector_BigO::end(&raw mut candidates).__i_)
        {
            *vector_i16::op_index(fixed_slot, index as usize) = -2;
        }
        let data = SnapshotByteSink::MutableData(&raw mut (*this).sink_);
        let mut read_pos: usize = 0;
        let mut write_pos: usize = 0;
        let mut next_slot: i16 = 0;
        for loc in rt::each(
            vector_BackrefLocation::begin(&raw mut (*this).backref_locations_).__i_,
            vector_BackrefLocation::end(&raw mut (*this).backref_locations_).__i_,
        ) {
            let slot = *vector_i16::op_index(fixed_slot, (*loc).index as usize);
            if slot == -1 {
                continue;
            }
            if slot == -2 {
                *data.add((*loc).position) = SerializerDeserializer::kRegisterFixedBackref;
                *vector_i16::op_index(fixed_slot, (*loc).index as usize) = next_slot;
                next_slot = next_slot.wrapping_add(1);
                continue;
            }
            let span = (*loc).position.wrapping_sub(read_pos);
            if write_pos != read_pos && span > 0 {
                rt::memmove(data.add(write_pos) as *mut rt::c_void, data.add(read_pos) as *const rt::c_void, span);
            }
            write_pos = write_pos.wrapping_add(span);
            let v_1 = write_pos;
            write_pos = v_1.wrapping_add(1);
            *data.add(v_1) =
                SerializerDeserializer_BytecodeValueEncoder_128_0_127::internal_Encode_i32_132ca(slot as i32);
            read_pos = (*loc).position.wrapping_add((*loc).length as usize);
        }
        if write_pos != read_pos {
            let tail = SnapshotByteSink::Position(&raw const (*this).sink_).wrapping_sub(read_pos);
            if tail > 0 {
                rt::memmove(data.add(write_pos) as *mut rt::c_void, data.add(read_pos) as *const rt::c_void, tail);
            }
            write_pos = write_pos.wrapping_add(tail);
            SnapshotByteSink::Resize(&raw mut (*this).sink_, write_pos);
        }
        vector_BackrefLocation::__Cr_clear_b473f(&raw mut (*this).backref_locations_);
        vector_BigO::__Cr_clear_b473f(&raw mut (*this).backref_counts_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_OptimizeBackReferences_Lambda {
    pub this_: *mut Serializer,
}

impl Serializer_OptimizeBackReferences_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: u32, b: u32) -> bool {
        if *vector_BigO::op_index(&raw mut (*(*this).this_).backref_counts_, a as usize)
            != *vector_BigO::op_index(&raw mut (*(*this).this_).backref_counts_, b as usize)
        {
            return *vector_BigO::op_index(&raw mut (*(*this).this_).backref_counts_, a as usize)
                > *vector_BigO::op_index(&raw mut (*(*this).this_).backref_counts_, b as usize);
        }
        a > b
    }
}

impl Serializer {
    /// GetInt reads 4 bytes at once, requiring padding at the end.
    /// Use padding_offset to specify the space you want to use after padding.
    pub unsafe fn Pad(this: *mut Self, padding_offset: i32) {
        // The non-branching GetInt will read up to 3 bytes too far, so we need
        // to pad the snapshot to make sure we don't read over the end.
        for _ in 0..(size_of::<i32>() - 1) as u32 {
            SnapshotByteSink::Put(&raw mut (*this).sink_, SerializerDeserializer::kNop, c"Padding".as_ptr());
        }
        // Pad up to pointer size for checksum.
        while !IsAligned_usize_isize(
            SnapshotByteSink::Position(&raw const (*this).sink_).wrapping_add(padding_offset as usize),
            kPointerAlignment,
        ) {
            SnapshotByteSink::Put(&raw mut (*this).sink_, SerializerDeserializer::kNop, c"Padding".as_ptr());
        }
    }

    pub unsafe fn FinishUntrustedSection(this: *mut Self) {
        SnapshotByteSink::Put(
            &raw mut (*this).sink_,
            SerializerDeserializer::kSynchronize,
            c"EndOfUntrustedSection".as_ptr(),
        );
        Self::OptimizeBackReferences(this);
        Self::Pad(this, 0);
    }

    /// We may not need the code address map for logging for every instance
    /// of the serializer.  Initialize it on demand.
    pub unsafe fn InitializeCodeAddressMap(this: *mut Self) {
        Isolate::InitializeLoggingAndCounters((*this).isolate_);
        unique_ptr_CodeAddressMap::op_assign_unique_ptr_CodeAddressMap_ref(
            &raw mut (*this).code_address_map_,
            &mut rt::scoped(make_unique_CodeAddressMap_0((*this).isolate_)).0,
        );
    }

    pub unsafe fn CopyCode(
        this: *mut Self,
        istream: internal_Tagged_c3d49<InstructionStream>,
    ) -> internal_Tagged_c3d49<InstructionStream> {
        vector_JsType::__Cr_clear_b473f(&raw mut (*this).code_buffer_); // Clear buffer without deleting backing store.
        // Add InstructionStream padding which is usually added by the allocator.
        // While this doesn't guarantee the exact same alignment, it's enough to
        // fulfill the alignment requirements of writes during relocation.
        vector_JsType::__Cr_resize_usize_cfbe3(
            &raw mut (*this).code_buffer_,
            InstructionStream::kCodeAlignmentMinusCodeHeader as usize,
        );
        let size = InstructionStream::Size(istream.op_arrow());
        vector_JsType::__Cr_insert_T_T_T_542_8b3f7(
            &raw mut (*this).code_buffer_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut (*this).code_buffer_)),
            istream.base.address() as *mut u8,
            istream.base.address().wrapping_add(size as usize) as *mut u8,
        );
        // When pointer compression is enabled the checked cast will try to
        // decompress map field of off-heap InstructionStream object.
        internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(HeapObject::FromAddress(
            vector_JsType::op_index(
                &raw mut (*this).code_buffer_,
                InstructionStream::kCodeAlignmentMinusCodeHeader as usize,
            ) as usize,
        ))
    }
}

impl Serializer_ObjectSerializer {
    pub unsafe fn SerializePrologue(this: *mut Self, space: SnapshotSpace, size: i32, map: internal_Tagged_c3d49<Map>) {
        if (*(*this).serializer_).code_address_map_.to_bool() {
            let code_name = CodeAddressMap::Lookup(
                (*(*this).serializer_).code_address_map_.op_arrow(),
                HeapObject::address((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()),
            );
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::CodeNameEvent(
                    Isolate::v8_file_logger((*(*this).serializer_).isolate_),
                    HeapObject::address((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()),
                    SnapshotByteSink::Position((*this).sink_) as i32,
                    code_name,
                );
            }
        }
        let _cmp = CmpGTImpl_i32_i32(size, kTaggedSize);
        rt::check!(_cmp, V8_Fatal, c"size > kTaggedSize");
        rt::check!(IsAligned_i32_i32(size, kTaggedSize), V8_Fatal, c"IsAligned(size, kTaggedSize)");
        if IsMetaMap_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
            if map.base.base.op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).meta_map().base.base.base) {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kNewContextlessMetaMap,
                    c"NewContextlessMetaMap".as_ptr(),
                );
                SnapshotByteSink::PutUint30(
                    (*this).sink_,
                    Map::instance_type(map.op_arrow()) as u32,
                    c"MetaMapInstanceType".as_ptr(),
                );
            } else {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kNewContextfulMetaMap,
                    c"NewContextfulMetaMap".as_ptr(),
                );
                SnapshotByteSink::PutUint30(
                    (*this).sink_,
                    Map::instance_type(map.op_arrow()) as u32,
                    c"MetaMapInstanceType".as_ptr(),
                );
                // Defer serialization of the native context in order to break
                // a potential cycle through the map slot:
                //   MAP -> meta map -> NativeContext -> ... -> MAP
                // Otherwise it'll be a "forward ref to a map" problem: deserializer
                // will not be able to create {obj} because {MAP} is not deserialized yet.
                let native_context = Map::native_context(map.op_arrow());
                // Sanity check - the native context must not be serialized yet since
                // it has a contextful map and thus the respective meta map must be
                // serialized first. So we don't have to search the native context
                // among the back refs before adding it to the deferred queue.
                if internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::Find(
                    &raw const (*(*this).serializer_).forward_refs_per_pending_object_,
                    Tagged_Object::new_TaggedImpl_1_usize(native_context.base.base),
                )
                .is_null()
                {
                    Serializer::RegisterObjectIsPending((*this).serializer_, native_context.base);
                    Serializer::QueueDeferredObject((*this).serializer_, native_context.base);
                }
            }
        } else {
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(space),
                c"NewObject".as_ptr(),
            );
            // Until the space for the object is allocated, it is considered "pending".
            Serializer::RegisterObjectIsPending((*this).serializer_, (*this).object_.internal_op_deref_const_34859());
            // Serialize map (first word of the object) before anything else, so that
            // the deserializer can access it when allocating. Make sure that the map
            // is known to be being serialized for the map slot, so that it is not
            // deferred.
            Serializer::SerializeObject(
                (*this).serializer_,
                Handle::<HeapObject>::new_T_172::<Map>(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
                    map,
                    Self::isolate(this),
                )),
                serializer_deserializer_slot_type::kMapSlot,
            );
            // The deserializer reads the size of fixed-size objects from their map.
            if Map::instance_size_in_words(map.op_arrow()) == kVariableSizeSentinel {
                SnapshotByteSink::PutUint30(
                    (*this).sink_,
                    size.wrapping_shr(kObjectAlignmentBits as u32) as u32,
                    c"ObjectSizeInWords".as_ptr(),
                );
            }
            if IsExtendedMap_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // Extended maps store their actual size in bit_field_ex_, write it
                // upfront to make sure the ExtendedMap size can be fully initialized,
                // before deserializing tagged fields which might cause GC.
                // It must be serialized right after the map field.
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kExtendedMapBitFieldEx,
                    c"NewExtendedMap".as_ptr(),
                );
                SnapshotByteSink::Put(
                    (*this).sink_,
                    ExtendedMap::bit_field_ex(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExtendedMap>(
                            (*this).object_.internal_op_deref_const_34859(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .base
                    .to_u8(),
                    c"ExtendedMap::bit_field_ex".as_ptr(),
                );
            }
            // Make sure the map serialization didn't accidentally recursively serialize
            // this object.
            // To support deserializing pending objects referenced through indirect
            // pointers, we need to make sure that the 'self' indirect pointer is
            // initialized before the pending reference is resolved. Otherwise, the
            // object cannot be referenced.
            if IsExposedTrustedObject((*this).object_.internal_op_deref_const_34859()) {
                let _cmp = base_CmpEQImpl_T_T_424_3247d(space, snapshot_space::kTrusted);
                rt::check!(_cmp, V8_Fatal, c"space == SnapshotSpace::kTrusted");
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kInitializeSelfTrustedPointer,
                    c"InitializeSelfTrustedPointer".as_ptr(),
                );
            }
            // Now that the object is allocated, we can resolve pending references to
            // it.
            Serializer::ResolvePendingObject((*this).serializer_, (*this).object_.internal_op_deref_const_34859());
        }
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            Serializer::CountAllocation(
                (*this).serializer_,
                HeapObject::map((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()),
                size,
                space,
            );
        }
        // The snapshot should only contain internalized strings (since these end up
        // in RO space). If this DCHECK fails, allocate the object_ String through
        // Factory::InternalizeString instead.
        // TODO(jgruber,v8:13789): Try to enable this DCHECK once custom snapshots
        // can extend RO space. We may have to do a pass over the heap prior to
        // serialization that in-place converts all strings to internalized strings.
        // DCHECK_IMPLIES(object_->IsString(), object_->IsInternalizedString());

        // Mark this object as already serialized, and add it to the reference map so
        // that it can be accessed by backreference by future objects.
        (*(*this).serializer_).num_back_refs_ = (*(*this).serializer_).num_back_refs_.wrapping_add(1);
        if !Serializer::IsNotMappedSymbol((*this).serializer_, (*this).object_.internal_op_deref_const_34859()) {
            // Only add the object to the map if it's not not_mapped_symbol, else
            // the reference IdentityMap has issues. We don't expect to have back
            // references to the not_mapped_symbol anyway, so it's fine.
            let back_reference =
                SerializerReference::BackReference((*(*this).serializer_).num_back_refs_.wrapping_sub(1) as u32);
            SerializerReferenceMap::Add(
                Serializer::reference_map((*this).serializer_),
                (*this).object_.internal_op_deref_const_34859(),
                back_reference,
            );
        }
    }

    pub unsafe fn SerializeBackingStore(
        this: *mut Self,
        backing_store: *mut rt::c_void,
        byte_length: u32,
        max_byte_length: Maybe<u32>,
    ) -> u32 {
        let reference_ptr =
            SerializerReferenceMap::LookupBackingStore(Serializer::reference_map((*this).serializer_), backing_store);
        // Serialize the off-heap backing store.
        if !reference_ptr.is_null() {
            return (*reference_ptr).off_heap_backing_store_index();
        }
        if max_byte_length.v8_IsJust_const_90e4f() {
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer::kOffHeapResizableBackingStore,
                c"Off-heap resizable backing store".as_ptr(),
            );
        } else {
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer::kOffHeapBackingStore,
                c"Off-heap backing store".as_ptr(),
            );
        }
        SnapshotByteSink::PutUint32((*this).sink_, byte_length, c"length".as_ptr());
        if max_byte_length.v8_IsJust_const_90e4f() {
            SnapshotByteSink::PutUint32(
                (*this).sink_,
                Maybe::<u32>::v8_FromJust_const_fc48b(&raw const max_byte_length),
                c"max length".as_ptr(),
            );
        }
        SnapshotByteSink::PutRaw(
            (*this).sink_,
            backing_store as *const u8,
            byte_length as usize,
            c"BackingStore".as_ptr(),
        );
        let v_1 = (*(*this).serializer_).seen_backing_stores_index_;
        (*(*this).serializer_).seen_backing_stores_index_ = v_1.wrapping_add(1);
        let reference = SerializerReference::OffHeapBackingStoreReference(v_1);
        // Mark this backing store as already serialized.
        SerializerReferenceMap::AddBackingStore(
            Serializer::reference_map((*this).serializer_),
            backing_store,
            reference,
        );
        reference.off_heap_backing_store_index()
    }

    pub unsafe fn SerializeJSTypedArray(this: *mut Self) {
        let mut ref_ = SerializerDeserializer::kEmptyBackingStoreRefSentinel;
        let typed_array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSTypedArray>(
            (*this).object_.internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        if !JSTypedArray::is_on_heap(typed_array.op_arrow())
            && !JSArrayBufferView::IsDetachedOrOutOfBounds(typed_array.op_arrow() as *const JSArrayBufferView)
        {
            // Explicitly serialize the backing store now.
            let buffer = internal_Cast_T_SourceLocation_520_d1ea1::<JSArrayBuffer, JSArrayBuffer>(
                JSArrayBufferView::buffer(typed_array.op_arrow() as *const JSArrayBufferView),
                SourceLocation::CurrentIfDebug(),
            );
            // We cannot store byte_length or max_byte_length larger than uint32
            // range in the snapshot.
            let byte_length_size = JSArrayBuffer::GetByteLength(buffer.op_arrow());
            let _cmp = CmpLEImpl_usize_usize(byte_length_size, u32::MAX as usize);
            rt::check!(_cmp, V8_Fatal, c"byte_length_size <= size_t{std::numeric_limits<uint32_t>::max()}");
            let byte_length = byte_length_size as u32;
            let mut max_byte_length = v8_Nothing_135_f3b17();
            if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                buffer.op_arrow(),
            )) {
                let _cmp = CmpLEImpl_usize_u32(JSArrayBuffer::max_byte_length(buffer.op_arrow()), u32::MAX);
                rt::check!(_cmp, V8_Fatal, c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()");
                max_byte_length = v8_Just_T_148_b0ff5::<u32>(JSArrayBuffer::max_byte_length(buffer.op_arrow()) as u32);
            }
            let byte_offset = JSArrayBufferView::byte_offset(typed_array.op_arrow() as *const JSArrayBufferView);
            // We need to calculate the backing store from the data pointer
            // because the ArrayBuffer may already have been serialized.
            let backing_store =
                (JSTypedArray::DataPtr(typed_array.op_arrow()) as usize).wrapping_sub(byte_offset) as *mut rt::c_void;
            ref_ = Self::SerializeBackingStore(this, backing_store, byte_length, max_byte_length);
        }
        Self::SerializeObject(this);
        SnapshotByteSink::PutUint30((*this).sink_, ref_, c"BackingStoreRef".as_ptr());
    }

    pub unsafe fn SerializeJSArrayBuffer(this: *mut Self) {
        let mut ref_ = SerializerDeserializer::kEmptyBackingStoreRefSentinel;
        let buffer = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSArrayBuffer>(
            (*this).object_.internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        // We cannot store byte_length or max_byte_length larger than uint32 range
        // in the snapshot.
        let byte_length_size = JSArrayBuffer::GetByteLength(buffer.op_arrow());
        let _cmp = CmpLEImpl_usize_u32(byte_length_size, u32::MAX);
        rt::check!(_cmp, V8_Fatal, c"byte_length_size <= std::numeric_limits<uint32_t>::max()");
        let byte_length = byte_length_size as u32;
        let mut max_byte_length = v8_Nothing_135_f3b17();
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(buffer.op_arrow())) {
            let _cmp = CmpLEImpl_usize_u32(JSArrayBuffer::max_byte_length(buffer.op_arrow()), u32::MAX);
            rt::check!(_cmp, V8_Fatal, c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()");
            max_byte_length = v8_Just_T_148_b0ff5::<u32>(JSArrayBuffer::max_byte_length(buffer.op_arrow()) as u32);
        }
        // Only serialize non-empty backing stores.
        if !JSArrayBuffer::IsEmpty(buffer.op_arrow()) {
            ref_ = Self::SerializeBackingStore(
                this,
                JSArrayBuffer::backing_store(buffer.op_arrow()),
                byte_length,
                max_byte_length,
            );
        }
        Self::SerializeObject(this);
        SnapshotByteSink::PutUint30((*this).sink_, ref_, c"BackingStoreRef".as_ptr());
    }

    pub unsafe fn SerializeNativeContext(this: *mut Self) {
        let context = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Context>(
            (*this).object_.internal_op_deref_const_34859(),
            SourceLocation::CurrentIfDebug(),
        );
        let saved_next_context_link = Context::next_context_link(context.op_arrow());
        Context::set_next_context_link(
            context.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value().base.base.base,
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::SerializeObject(this);
        Context::set_next_context_link(context.op_arrow(), saved_next_context_link, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn SerializeExternalString(this: *mut Self) {
        // For external strings with known resources, their resource slots are
        // serialized via VisitCppHeapPointer. For the rest we serialize them to
        // look like ordinary sequential strings.
        let string = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, ExternalString>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        );
        let resource =
            ExternalString::resource(string.internal_op_arrow_const_e867b().op_arrow(), Self::isolate(this)) as usize;
        rt::check!(resource != 0, V8_Fatal, c"resource");
        let mut reference = ExternalReferenceEncoder_Value::new();
        if Maybe::<ExternalReferenceEncoder_Value>::v8_To_T_const_78c1d(
            &ExternalReferenceEncoder::TryEncode(
                &raw const (*(*this).serializer_).external_reference_encoder_,
                resource,
            ),
            &raw mut reference,
        ) {
            Self::SerializeObject(this);
        } else {
            Self::SerializeExternalStringAsSequentialString(this);
        }
    }

    pub unsafe fn SerializeExternalStringAsSequentialString(this: *mut Self) {
        // Instead of serializing this as an external string, we serialize
        // an imaginary sequential string with the same content.
        let string =
            DirectHandle::<ExternalString>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                HeapObject,
                ExternalString,
            >(
                (*this).object_,
                SourceLocation::CurrentIfDebug(),
            ));
        let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_);
        let one_byte = IsExternalOneByteString_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859());
        let content: *const u8 = if one_byte {
            let ext_resource = ExternalOneByteString::resource(
                internal_Cast_T_SourceLocation_520_cef79::<ExternalString, ExternalOneByteString>(
                    string,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            );
            let _cmp = CmpEQImpl_usize(
                length,
                ((**(ext_resource as *const *const String__ExternalOneByteStringResource_vtable)).length)(ext_resource),
            );
            rt::check!(_cmp, V8_Fatal, c"length == ext_resource->length()");
            ((**(ext_resource as *const *const String__ExternalOneByteStringResource_vtable)).data)(ext_resource)
                as *const u8
        } else {
            let ext_resource = ExternalTwoByteString::resource(
                internal_Cast_T_SourceLocation_520_cef79::<ExternalString, ExternalTwoByteString>(
                    string,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            );
            let _cmp = CmpEQImpl_usize(
                length,
                ((**(ext_resource as *const *const String__ExternalStringResource_vtable)).length)(ext_resource),
            );
            rt::check!(_cmp, V8_Fatal, c"length == ext_resource->length()");
            ((**(ext_resource as *const *const String__ExternalStringResource_vtable)).data)(ext_resource) as *const u8
        };
        Self::SerializeStringAsSequentialString(this, one_byte, length, content);
    }

    pub unsafe fn SerializeSlicedStringAsSequentialString(this: *mut Self) {
        // Instead of serializing this as a sliced string, we serialize an imaginary
        // sequential string with the same content, so that it does not depend on its
        // parent.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut flat = rt::room!(String__FlatContent);
        String_::GetFlatContent(
            &raw mut flat,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<String_>(
                (*this).object_.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            &raw const no_gc,
        );
        let length = String__FlatContent::length(&raw const flat);
        if String__FlatContent::IsOneByte(&raw const flat) {
            Self::SerializeStringAsSequentialString(
                this,
                true,
                length,
                String__FlatContent::ToOneByteVector(&raw const flat).begin(),
            );
            return;
        }
        let chars = String__FlatContent::ToUC16Vector(&raw const flat);
        if String_::IsOneByte(chars.begin(), length) {
            // The parent of the slice is two-byte, but its contents are one-byte, so
            // serialize a one-byte string (which is also what copying them would
            // create).
            let mut one_byte = rt::room!(UniqueArray<u8>);
            <UniqueArray<u8>>::base_NewForOverwrite_usize_e4919(&raw mut one_byte, length as usize);
            let _one_byte = rt::guard(&raw mut one_byte);
            CopyChars_u16_u8(<UniqueArray<u8>>::begin(&raw const one_byte), chars.begin(), length as usize);
            Self::SerializeStringAsSequentialString(this, true, length, <UniqueArray<u8>>::begin(&raw const one_byte));
            return;
        }
        Self::SerializeStringAsSequentialString(this, false, length, chars.begin() as *const u8);
    }

    pub unsafe fn SerializeStringAsSequentialString(this: *mut Self, one_byte: bool, length: u32, content: *const u8) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this));
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            HeapObject,
            String_,
        >(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        ));
        let mut map = <internal_Tagged_c3d49<Map>>::new();
        // Find the map and size for the imaginary sequential string.
        let internalized = IsInternalizedString_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859());
        let content_size: i32;
        let allocation_size: i32;
        if one_byte {
            <internal_Tagged_c3d49<Map>>::internal_op_assign_T_758_6858d::<Map>(
                &raw mut map,
                if internalized { roots.internalized_one_byte_string_map() } else { roots.seq_one_byte_string_map() },
            );
            allocation_size = SeqOneByteString::SizeFor(length as i32);
            content_size = (length as i32).wrapping_mul(kCharSize);
        } else {
            <internal_Tagged_c3d49<Map>>::internal_op_assign_T_758_6858d::<Map>(
                &raw mut map,
                if internalized { roots.internalized_two_byte_string_map() } else { roots.seq_two_byte_string_map() },
            );
            allocation_size = SeqTwoByteString::SizeFor(length as i32);
            content_size = (length as i32).wrapping_mul(kShortSize);
        }
        let space = snapshot_space::kOld;
        Self::SerializePrologue(this, space, allocation_size, map);
        // Output the rest of the imaginary string.
        let bytes_to_output = allocation_size.wrapping_sub(size_of::<HeapObject>() as i32);
        let slots_to_output = bytes_to_output.wrapping_shr(kTaggedSizeLog2 as u32);
        // Output raw data header. Do not bother with common raw length cases here.
        SnapshotByteSink::Put((*this).sink_, SerializerDeserializer::kVariableRawData, c"RawDataForString".as_ptr());
        SnapshotByteSink::PutUint30((*this).sink_, slots_to_output as u32, c"length".as_ptr());
        // Serialize string header (except for map).
        const { assert!(offset_of!(SeqString, base.base.raw_hash_field_) == size_of::<HeapObject>()) };
        const {
            assert!(
                offset_of!(SeqString, base.length_)
                    == offset_of!(SeqString, base.base.raw_hash_field_) + size_of::<u32>()
            )
        };
        const { assert!(size_of::<SeqString>() == size_of::<HeapObject>() + size_of::<u32>() + size_of::<u32>()) };
        SnapshotByteSink::PutUint32(
            (*this).sink_,
            Name::raw_hash_field(string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            c"StringHash".as_ptr(),
        );
        SnapshotByteSink::PutUint32((*this).sink_, length, c"StringLength".as_ptr());
        // Serialize string content.
        SnapshotByteSink::PutRaw((*this).sink_, content, content_size as usize, c"StringContent".as_ptr());
        // Since the allocation size is rounded up to object alignment, there
        // maybe left-over bytes that need to be padded.
        let padding_size =
            (allocation_size as usize).wrapping_sub(size_of::<SeqString>()).wrapping_sub(content_size as usize);
        for _ in 0..padding_size {
            SnapshotByteSink::Put((*this).sink_, 0, c"StringPadding".as_ptr());
        }
    }

    pub unsafe fn Serialize(this: *mut Self, slot_type: SerializerDeserializer_SlotType) {
        let mut recursion = Serializer_RecursionScope::new((*this).serializer_);
        let _recursion = rt::guard(&raw mut recursion);
        let raw = (*this).object_.internal_op_deref_const_34859();
        // Defer objects as "pending" if they cannot be serialized now, or if we
        // exceed a certain recursion depth. Some objects cannot be deferred.
        let should_defer = Serializer_RecursionScope::ExceedsMaximum(&raw const recursion)
            || Serializer::MustBeDeferred((*this).serializer_, raw);
        if should_defer && SerializerDeserializer::CanBeDeferred(raw, slot_type) {
            if (*v8_flags.p()).trace_serializer.to_bool() {
                PrintF(c" Deferring heap object: ".as_ptr(), rt::va!());
                ShortPrint__IO_FILE_ptr::<1>((*this).object_.internal_op_deref_const_34859().base, *stdout.p());
                PrintF(c"\n".as_ptr(), rt::va!());
            }
            // Deferred objects are considered "pending".
            Serializer::RegisterObjectIsPending((*this).serializer_, raw);
            Serializer::PutPendingForwardReference(
                (*this).serializer_,
                internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::Find(
                    &raw const (*(*this).serializer_).forward_refs_per_pending_object_,
                    Tagged_Object::new_TaggedImpl_1_usize(raw.base),
                ),
            );
            Serializer::QueueDeferredObject((*this).serializer_, raw);
            return;
        } else if (*v8_flags.p()).trace_serializer.to_bool()
            && Serializer_RecursionScope::ExceedsMaximum(&raw const recursion)
        {
            PrintF(
                c" Exceeding max recursion depth by %d for: ".as_ptr(),
                rt::va!(Serializer_RecursionScope::ExceedsMaximumBy(&raw const recursion)),
            );
            ShortPrint__IO_FILE_ptr::<1>((*this).object_.internal_op_deref_const_34859().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c" Encoding heap object: ".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr::<1>((*this).object_.internal_op_deref_const_34859().base, *stdout.p());
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        let instance_type =
            Map::instance_type(HeapObject::map((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow());
        if IsExternalString_InstanceType(instance_type) {
            Self::SerializeExternalString(this);
            return;
        }
        if IsSlicedString_InstanceType(instance_type)
            && ((**((*this).serializer_ as *const *const Serializer_vtable)).SerializeSlicedStringsAsSequentialStrings)(
                (*this).serializer_,
            )
        {
            Self::SerializeSlicedStringAsSequentialString(this);
            return;
        }
        if IsJSTypedArray_InstanceType(instance_type) {
            Self::SerializeJSTypedArray(this);
            return;
        }
        if IsJSArrayBuffer_InstanceType(instance_type) {
            Self::SerializeJSArrayBuffer(this);
            return;
        }
        if IsNativeContext_InstanceType(instance_type) {
            Self::SerializeNativeContext(this);
            return;
        }
        if IsScript_InstanceType(instance_type) {
            // Clear cached line ends & compiled lazy function positions.
            Script::set_line_ends(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Script>(
                    (*this).object_,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                Tagged_Union_Smi_FixedArray::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
                UPDATE_WRITE_BARRIER,
            );
            Script::set_compiled_lazy_function_positions(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, Script>(
                    (*this).object_,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                Tagged_Union_ArrayList_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(Self::isolate(this)).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::SerializeObject(this);
    }
}

pub unsafe fn GetSnapshotSpace(isolate: *mut Isolate, object: Tagged_HeapObject) -> SnapshotSpace {
    if ReadOnlyHeap::Contains_Tagged_HeapObject(object) {
        snapshot_space::kReadOnlyHeap
    } else {
        let heap_space = BasePage::owner_identity(MutablePage::FromHeapObject(isolate, object) as *const BasePage);
        // Large code objects are not supported and cannot be expressed by
        // SnapshotSpace.
        match heap_space {
            // Young generation objects are tenured, as objects that have survived
            // until snapshot building probably deserve to be considered 'old'.
            // Large objects (young and old) are encoded as simply 'old' snapshot
            // objects, as "normal" objects vs large objects is a heap implementation
            // detail and isn't relevant to the snapshot.
            // Shared objects are currently encoded as 'old' snapshot objects. This
            // basically duplicates shared heap objects for each isolate again.
            OLD_SPACE | NEW_SPACE | NEW_LO_SPACE | LO_SPACE | SHARED_SPACE | SHARED_LO_SPACE => {
                return snapshot_space::kOld;
            }
            CODE_SPACE => return snapshot_space::kCode,
            TRUSTED_SPACE | TRUSTED_LO_SPACE => return snapshot_space::kTrusted,
            // Shared objects are currently encoded as 'trusteds' snapshot objects.
            // This basically duplicates shared trusted heap objects for each isolate
            // again.
            SHARED_TRUSTED_SPACE | SHARED_TRUSTED_LO_SPACE => return snapshot_space::kTrusted,
            CODE_LO_SPACE | RO_SPACE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Serializer_ObjectSerializer {
    pub unsafe fn SerializeObject(this: *mut Self) {
        let map = HeapObject::map((*this).object_.internal_op_arrow_const_3ce6b().op_arrow());
        let size = HeapObject::SizeFromMap((*this).object_.internal_op_arrow_const_3ce6b().op_arrow(), map);
        let space = GetSnapshotSpace(Self::isolate(this), (*this).object_.internal_op_deref_const_34859());
        Self::SerializePrologue(this, space, size, map);
        // Serialize the rest of the object.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*this).bytes_processed_so_far_);
        rt::check!(_cmp, V8_Fatal, c"0 == bytes_processed_so_far_");
        (*this).bytes_processed_so_far_ = kTaggedSize;
        Self::SerializeContent(this, map, size);
    }

    /// This function outputs or skips the raw data between the last pointer and
    /// up to the current position.
    pub unsafe fn SerializeContent(this: *mut Self, map: internal_Tagged_c3d49<Map>, size: i32) {
        let raw = (*this).object_.internal_op_deref_const_34859();
        // Iterate references first.
        VisitObjectBody_Tagged_Map(Self::isolate(this), map, raw, this as *mut ObjectVisitor);
        // Then output data payload, if any.
        Self::OutputRawData(this, raw.address().wrapping_add(size as usize));
    }

    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            host,
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(end.base),
        );
    }

    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let cage_base = PtrComprCageBase::new_Isolate_ptr(Self::isolate(this));
        let mut current = start;
        while current.base.op_lt(end.base) {
            while current.base.op_lt(end.base)
                && current.load_PtrComprCageBase(cage_base).base.internal_IsSmi_const_be119()
            {
                <SlotBase<CompressedMaybeObjectSlot, u32>>::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                    &raw mut current.base,
                );
            }
            if current.base.op_lt(end.base) {
                Self::OutputRawData(this, current.base.address());
            }
            // TODO(ishell): Revisit this change once we stick to 32-bit compressed
            // tagged values.
            while current.base.op_lt(end.base)
                && current
                    .load_PtrComprCageBase(cage_base)
                    .base
                    .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kClearedWeakReference,
                    c"ClearedWeakReference".as_ptr(),
                );
                (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTaggedSize);
                <SlotBase<CompressedMaybeObjectSlot, u32>>::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                    &raw mut current.base,
                );
            }
            let mut current_contents = Tagged_HeapObject::new();
            let mut reference_type: HeapObjectReferenceType = 0;
            while current.base.op_lt(end.base)
                && TaggedImpl::<0, usize>::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p::<
                    { TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 },
                >(
                    &current.load_PtrComprCageBase(cage_base).base, &raw mut current_contents, &raw mut reference_type
                )
            {
                // Write a weak prefix if we need it. This has to be done before the
                // potential pending object serialization.
                if reference_type == heap_object_reference_type::WEAK {
                    SnapshotByteSink::Put(
                        (*this).sink_,
                        SerializerDeserializer::kWeakPrefix,
                        c"WeakReference".as_ptr(),
                    );
                }
                let obj = handle_HeapObject(current_contents, Self::isolate(this));
                if Serializer::SerializePendingObject((*this).serializer_, obj.internal_op_deref_const_34859()) {
                    (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTaggedSize);
                    <SlotBase<CompressedMaybeObjectSlot, u32>>::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                        &raw mut current.base,
                    );
                    continue;
                }
                let mut root_index: RootIndex = 0;
                // Compute repeat count and write repeat prefix if applicable.
                // Repeats are not subject to the write barrier so we can only use
                // immortal immovable root members. In practice we're most likely to only
                // repeat smaller root indices, so we limit the root index to 256 to keep
                // decoding simple.
                const { assert!(255 <= root_index::kLastImmortalImmovableRoot as i32) };
                let mut repeat_end = current.base.internal_op_add_u32_const_28566(1);
                if repeat_end.base.op_lt(end.base)
                    && RootIndexMap::Lookup(
                        Serializer::root_index_map((*this).serializer_),
                        obj.internal_op_deref_const_34859(),
                        &raw mut root_index,
                    )
                    && root_index <= 255
                    && current
                        .load_PtrComprCageBase(cage_base)
                        .base
                        .op_eq::<0>(repeat_end.load_PtrComprCageBase(cage_base).base)
                    && reference_type == heap_object_reference_type::STRONG
                {
                    while repeat_end.base.op_lt(end.base)
                        && repeat_end
                            .load_PtrComprCageBase(cage_base)
                            .base
                            .op_eq::<0>(current.load_PtrComprCageBase(cage_base).base)
                    {
                        <SlotBase<CompressedMaybeObjectSlot, u32>>::op_post_inc::<{ internal_kSlotDataSize_4d82c }>(
                            &raw mut repeat_end.base,
                            0,
                        );
                    }
                    let repeat_count =
                        repeat_end.base.op_sub_T::<{ internal_kSlotDataSize_4d82c }>(current.base) as i32;
                    current = repeat_end;
                    (*this).bytes_processed_so_far_ =
                        (*this).bytes_processed_so_far_.wrapping_add(repeat_count.wrapping_mul(kTaggedSize));
                    Serializer::PutRepeatRoot((*this).serializer_, repeat_count, root_index);
                } else {
                    (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTaggedSize);
                    <SlotBase<CompressedMaybeObjectSlot, u32>>::op_inc::<{ internal_kSlotDataSize_4d82c }>(
                        &raw mut current.base,
                    );
                    Serializer::SerializeObject((*this).serializer_, obj, serializer_deserializer_slot_type::kAnySlot);
                }
            }
        }
    }

    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    /// All of these visitor functions are unreachable since we don't serialize
    /// InstructionStream objects anymore.
    pub unsafe fn VisitEmbeddedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitExternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitInternalReference(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitOffHeapTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCodeTarget(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream>,
        rinfo: *mut RelocInfo,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn OutputExternalReference(
        this: *mut Self,
        mut target: usize,
        target_size: i32,
        sandboxify: bool,
        tag: ExternalPointerTag,
    ) {
        let mut encoded_reference = ExternalReferenceEncoder_Value::new();
        let encoded_successfully: bool =
            if Serializer::allow_unknown_external_references_for_testing((*this).serializer_) {
                Maybe::<ExternalReferenceEncoder_Value>::v8_To_T_const_78c1d(
                    &Serializer::TryEncodeExternalReference((*this).serializer_, target),
                    &raw mut encoded_reference,
                )
            } else {
                encoded_reference = Serializer::EncodeExternalReference((*this).serializer_, target);
                true
            };
        if !encoded_successfully {
            // In this case the serialized snapshot will not be used in a different
            // Isolate and thus the target address will not change between
            // serialization and deserialization. We can serialize seen external
            // references verbatim.
            rt::check!(
                Serializer::allow_unknown_external_references_for_testing((*this).serializer_),
                V8_Fatal,
                c"serializer_->allow_unknown_external_references_for_testing()"
            );
            rt::check!(IsAligned_i32_i32(target_size, kTaggedSize), V8_Fatal, c"IsAligned(target_size, kTaggedSize)");
            let _cmp = CmpLEImpl_i32_i32(target_size, SerializerDeserializer::kFixedRawDataCount * kTaggedSize);
            rt::check!(_cmp, V8_Fatal, c"target_size <= kFixedRawDataCount * kTaggedSize");
            if sandboxify {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(target_size, kSystemPointerSize);
                rt::check!(_cmp, V8_Fatal, c"target_size == kSystemPointerSize");
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kSandboxedRawExternalReference,
                    c"SandboxedRawReference".as_ptr(),
                );
                SnapshotByteSink::PutRaw(
                    (*this).sink_,
                    &raw mut target as *const u8,
                    target_size as usize,
                    c"raw pointer".as_ptr(),
                );
            } else {
                // Encode as FixedRawData instead of RawExternalReference as the target
                // may be less than kSystemPointerSize large.
                let size_in_tagged = target_size.wrapping_shr(kTaggedSizeLog2 as u32);
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Encode_i32_c2fe7::<96>(
                        size_in_tagged,
                    ),
                    c"FixedRawData".as_ptr(),
                );
                SnapshotByteSink::PutRaw(
                    (*this).sink_,
                    &raw mut target as *const u8,
                    target_size as usize,
                    c"raw pointer".as_ptr(),
                );
            }
        } else if sandboxify
            && ((**((*this).serializer_ as *const *const Serializer_vtable)).SerializeTrustedExternalReference)(
                (*this).serializer_,
                rt::same_bytes(encoded_reference),
                tag,
            )
        {
            return;
        } else if encoded_reference.is_from_api() {
            if sandboxify {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kSandboxedApiReference,
                    c"SandboxedApiRef".as_ptr(),
                );
            } else {
                SnapshotByteSink::Put((*this).sink_, SerializerDeserializer::kApiReference, c"ApiRef".as_ptr());
            }
            SnapshotByteSink::PutUint30((*this).sink_, encoded_reference.index(), c"reference index".as_ptr());
        } else {
            if sandboxify {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kSandboxedExternalReference,
                    c"SandboxedExternalRef".as_ptr(),
                );
            } else {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kExternalReference,
                    c"ExternalRef".as_ptr(),
                );
            }
            SnapshotByteSink::PutUint30((*this).sink_, encoded_reference.index(), c"reference index".as_ptr());
        }
        if sandboxify {
            SnapshotByteSink::PutUint30((*this).sink_, tag as u32, c"external pointer tag".as_ptr());
        }
    }

    pub unsafe fn VisitCppHeapPointer(this: *mut Self, host: Tagged_HeapObject, slot: CppHeapPointerSlot) {
        // If necessary, output any raw data preceding this slot.
        Self::OutputRawData(this, slot.base.address());
        if IsExternalString_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
            // API-registered resource (other external strings are serialized as
            // sequential strings, see SerializeExternalString()); emit its index.
            let resource = ExternalString::resource(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ExternalString>(
                    (*this).object_.internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                Self::isolate(this),
            ) as usize;
            rt::check!(resource != 0, V8_Fatal, c"resource");
            let reference = Serializer::EncodeExternalReference((*this).serializer_, resource);
            // Untrusted sections refer to it through the trusted section instead, like
            // for external pointers.
            if !Serializer::SerializeTrustedExternalStringResource((*this).serializer_, reference) {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kExternalStringResource,
                    c"ExternalStringResource".as_ptr(),
                );
                SnapshotByteSink::PutUint30(
                    (*this).sink_,
                    reference.index(),
                    c"external string resource index".as_ptr(),
                );
            }
            (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kCppHeapPointerSlotSize);
            return;
        }
        // Currently there's only very limited support for CppHeapPointerSlot
        // serialization.
        //
        // We serialize the slot as initialized-but-unused slot.  The actual API
        // wrapper serialization is implemented in
        // `ContextSerializer::SerializeApiWrapperFields()`.
        const { assert!(kCppHeapPointerSlotSize % kTaggedSize == 0) };
        SnapshotByteSink::Put(
            (*this).sink_,
            SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Encode_i32_c2fe7::<96>(
                kCppHeapPointerSlotSize >> kTaggedSizeLog2,
            ),
            c"FixedRawData".as_ptr(),
        );
        SnapshotByteSink::PutRaw(
            (*this).sink_,
            kNullCppHeapPointer_.p() as *const u8,
            kCppHeapPointerSlotSize as usize,
            c"empty cpp heap pointer handle".as_ptr(),
        );
        (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kCppHeapPointerSlotSize);
    }

    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, slot: ExternalPointerSlot) {
        let instance_type =
            Map::instance_type(HeapObject::map((*this).object_.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow());
        if IsForeign_InstanceType(instance_type)
            || IsJSExternalObject_InstanceType(instance_type)
            || IsAccessorInfo_InstanceType(instance_type)
            || IsInterceptorInfo_InstanceType(instance_type)
            || IsFunctionTemplateInfo_InstanceType(instance_type)
            || IsJSArrayBuffer_InstanceType(instance_type)
            || IsExternalString_InstanceType(instance_type)
        {
            // If necessary, output any raw data preceding this slot.
            Self::OutputRawData(this, slot.base.address());
            let handle = slot.Relaxed_LoadHandle();
            let table = IsolateForSandbox::GetExternalPointerTableFor(
                &mut IsolateForSandbox::new_Isolate(Self::isolate(this)),
                slot.tag_range(),
            ) as *const ExternalPointerTable;
            let value = ExternalPointerTable::Get(table, handle, slot.tag_range());
            // We need to load the actual tag from the table here since the slot may
            // use a generic tag (e.g. kAnyExternalPointerTag) if the concrete tag is
            // unknown by the visitor (for example the case for Foreigns).
            let tag = ExternalPointerTable::GetTag(table, handle);
            if slot.tag_range().op_eq(TagRange::new(kExternalStringResourceDataTag))
                || slot.tag_range().op_eq(TagRange::new(kArrayBufferExtensionTag))
            {
                // resource_data_ is initialized in PostProcessExternalString, and
                // extension_ in PostProcessNewJSReceiver. Serializing them as null also
                // keeps the snapshot deterministic, as both hold values that are only
                // meaningful within the serializing isolate. They are written as raw
                // data, so that they need no external reference.
                const { assert!(kExternalPointerSlotSize % kTaggedSize == 0) };
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Encode_i32_c2fe7::<96>(
                        kExternalPointerSlotSize >> kTaggedSizeLog2,
                    ),
                    c"FixedRawData".as_ptr(),
                );
                SnapshotByteSink::PutRaw(
                    (*this).sink_,
                    kNullExternalPointer_.p() as *const u8,
                    kExternalPointerSlotSize as usize,
                    c"null external pointer".as_ptr(),
                );
            } else {
                let sandboxify = true;
                Self::OutputExternalReference(this, value, kSystemPointerSize, sandboxify, tag);
            }
            (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kExternalPointerSlotSize);
        } else {
            // Serialization of external references in other objects is handled
            // elsewhere or not supported.
            // See ContextSerializer::SerializeObjectWithEmbedderFields().
        }
    }

    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        // If the slot is empty (i.e. contains a null handle), then we can just skip
        // it since in that case the correct action is to encode the null handle as
        // raw data, which will automatically happen if the slot is skipped here.
        if slot.IsEmpty() {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::OutputRawData(this, slot.base.address());
        // The slot must be properly initialized at this point, so will always contain
        // a reference to a HeapObject.
        let slot_value = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            Cast_HeapObject_Object_Tagged(
                TrustedPointerSlot::load(&raw const slot, IsolateForSandbox::new_Isolate(Self::isolate(this))),
                SourceLocation::CurrentIfDebug(),
            ),
            Self::isolate(this),
        );
        rt::check!(
            IsHeapObject_Tagged_HeapObject(slot_value.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsHeapObject(*slot_value)"
        );
        (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTrustedPointerSize);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        rt::check!(
            !Serializer::SerializePendingObject((*this).serializer_, slot_value.internal_op_deref_const_34859()),
            V8_Fatal,
            c"!serializer_->SerializePendingObject(*slot_value)"
        );
        SnapshotByteSink::Put((*this).sink_, SerializerDeserializer::kTrustedPointerPrefix, c"TrustedPointer".as_ptr());
        Serializer::SerializeObject((*this).serializer_, slot_value, serializer_deserializer_slot_type::kAnySlot);
    }

    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        // These fields only exist on the ExposedTrustedObject class, and they are
        // located directly after the Map word.
        // Nothing to do here. We already emitted the kInitializeSelfTrustedPointer
        // after processing the Map word in SerializePrologue.
        (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTrustedPointerSize);
    }

    pub unsafe fn VisitProtectedPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject>,
        slot: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<TrustedCage>>,
    ) {
        rt::check!(OutsideSandbox(host.base.address()), V8_Fatal, c"OutsideSandbox(host.address())");
        let content = slot
            .base
            .internal_load_PtrComprCageBase_const_fc9b1(PtrComprCageBase::new_Isolate_ptr(Self::isolate(this)));
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if IsSmi_Tagged_Object(content) {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::OutputRawData(this, slot.base.base.address());
        let object = Handle::<HeapObject>::new_Tagged_HeapObject_Isolate_ptr(
            Cast_HeapObject_Object_Tagged(content, SourceLocation::CurrentIfDebug()),
            Self::isolate(this),
        );
        (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTaggedSize);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        rt::check!(
            !Serializer::SerializePendingObject((*this).serializer_, object.internal_op_deref_const_34859()),
            V8_Fatal,
            c"!serializer_->SerializePendingObject(*object)"
        );
        SnapshotByteSink::Put(
            (*this).sink_,
            SerializerDeserializer::kProtectedPointerPrefix,
            c"ProtectedPointer".as_ptr(),
        );
        Serializer::SerializeObject((*this).serializer_, object, serializer_deserializer_slot_type::kAnySlot);
    }

    pub unsafe fn VisitProtectedPointer_ProtectedMaybeObjectSlot(
        this: *mut Self,
        host: internal_Tagged_c3d49<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        rt::check!(OutsideSandbox(host.base.address()), V8_Fatal, c"OutsideSandbox(host.address())");
        let maybe_content = slot.base.internal_load_const_fedb2();
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if maybe_content.base.internal_IsSmi_const_be119() {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::OutputRawData(this, slot.base.base.address());
        if maybe_content.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer::kClearedWeakReference,
                c"ClearedWeakReference".as_ptr(),
            );
            (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(kTaggedSize);
            return;
        }
        let mut content = Tagged_HeapObject::new();
        let mut reference_type: HeapObjectReferenceType = 0;
        if TaggedImpl::<0, usize>::GetHeapObject_Tagged_HeapObject_ptr_HeapObjectReferenceType_p::<
            { TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 },
        >(&raw const maybe_content.base, &raw mut content, &raw mut reference_type)
        {
            if reference_type == heap_object_reference_type::WEAK {
                SnapshotByteSink::Put((*this).sink_, SerializerDeserializer::kWeakPrefix, c"WeakReference".as_ptr());
            }
            let object = handle_HeapObject(content, Self::isolate(this));
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            rt::check!(
                !Serializer::SerializePendingObject((*this).serializer_, object.internal_op_deref_const_34859()),
                V8_Fatal,
                c"!serializer_->SerializePendingObject(*object)"
            );
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer::kProtectedPointerPrefix,
                c"ProtectedPointer".as_ptr(),
            );
            Serializer::SerializeObject((*this).serializer_, object, serializer_deserializer_slot_type::kAnySlot);
        }
    }

    pub unsafe fn VisitJSDispatchTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) {
        let jdt = Isolate::js_dispatch_table(Self::isolate(this));
        // If the slot is empty, we will skip it here and then just serialize the
        // null handle as raw data.
        if base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle) {
            return;
        }
        (*this).bytes_processed_so_far_ =
            (*this).bytes_processed_so_far_.wrapping_add(RoundUp_i32(kJSDispatchHandleSize, kTaggedSize as isize));
        let it = unordered_map_JSDispatchHandle_u32::find_JSDispatchHandle_ref(
            &raw mut (*(*this).serializer_).dispatch_handle_map_,
            &raw const handle,
        );
        if __Cr_op_eq_T_T_95895::<StrongAlias<JSDispatchHandleAliasTag, u32>, u32>(
            it,
            unordered_map_JSDispatchHandle_u32::end(&raw mut (*(*this).serializer_).dispatch_handle_map_),
        ) {
            let id =
                unordered_map_JSDispatchHandle_u32::size(&raw const (*(*this).serializer_).dispatch_handle_map_) as u32;
            *unordered_map_JSDispatchHandle_u32::op_index_JSDispatchHandle_ref(
                &raw mut (*(*this).serializer_).dispatch_handle_map_,
                &raw const handle,
            ) = id;
            SnapshotByteSink::Put(
                (*this).sink_,
                SerializerDeserializer::kAllocateJSDispatchEntry,
                c"AllocateJSDispatchEntry".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                (*this).sink_,
                JSDispatchTable::GetParameterCount(jdt, handle) as u32,
                c"ParameterCount".as_ptr(),
            );
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            let code = Handle::<Code>::internal_new_T_Isolate_ptr_8d6f3(
                JSDispatchTable::GetCode(jdt, handle),
                Self::isolate(this),
            );
            rt::check!(
                Code::is_builtin(code.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"code->is_builtin()"
            );
            rt::check!(
                !Serializer::SerializePendingObject((*this).serializer_, code.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!serializer_->SerializePendingObject(*code)"
            );
            Serializer::SerializeObject(
                (*this).serializer_,
                Handle::<HeapObject>::new_T_172::<Code>(code),
                serializer_deserializer_slot_type::kAnySlot,
            );
        } else {
            SnapshotByteSink::Put((*this).sink_, SerializerDeserializer::kJSDispatchEntry, c"JSDispatchEntry".as_ptr());
            SnapshotByteSink::PutUint30((*this).sink_, (*it.op_arrow()).second, c"EntryID".as_ptr());
        }
    }
}

/// Similar to OutputRawData, but substitutes the given field with the given
/// value instead of reading it from the object.
pub unsafe fn OutputRawWithCustomField(
    sink: *mut SnapshotByteSink,
    object_start: usize,
    mut written_so_far: i32,
    mut bytes_to_write: i32,
    field_offset: i32,
    field_size: i32,
    field_value: *const u8,
) {
    let offset = field_offset.wrapping_sub(written_so_far);
    if 0 <= offset && offset < bytes_to_write {
        let _cmp = CmpGEImpl_i32_i32(bytes_to_write, offset.wrapping_add(field_size));
        rt::check!(_cmp, V8_Fatal, c"bytes_to_write >= offset + field_size");
        SnapshotByteSink::PutRaw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            offset as usize,
            c"Bytes".as_ptr(),
        );
        SnapshotByteSink::PutRaw(sink, field_value, field_size as usize, c"Bytes".as_ptr());
        written_so_far = written_so_far.wrapping_add(offset.wrapping_add(field_size));
        bytes_to_write = bytes_to_write.wrapping_sub(offset.wrapping_add(field_size));
        SnapshotByteSink::PutRaw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            bytes_to_write as usize,
            c"Bytes".as_ptr(),
        );
    } else {
        SnapshotByteSink::PutRaw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            bytes_to_write as usize,
            c"Bytes".as_ptr(),
        );
    }
}

impl Serializer_ObjectSerializer {
    pub unsafe fn OutputRawData(this: *mut Self, up_to: usize) {
        let object_start = HeapObject::address((*this).object_.internal_op_arrow_const_3ce6b().op_arrow());
        let base = (*this).bytes_processed_so_far_;
        let up_to_offset = up_to.wrapping_sub(object_start) as i32;
        let to_skip = up_to_offset.wrapping_sub((*this).bytes_processed_so_far_);
        let bytes_to_output = to_skip;
        rt::check!(
            IsAligned_i32_i32(bytes_to_output, kTaggedSize),
            V8_Fatal,
            c"IsAligned(bytes_to_output, kTaggedSize)"
        );
        let tagged_to_output = bytes_to_output / kTaggedSize;
        (*this).bytes_processed_so_far_ = (*this).bytes_processed_so_far_.wrapping_add(to_skip);
        {
            let _cmp = CmpGEImpl_i32_i32(to_skip, 0);
            rt::check!(_cmp, V8_Fatal, c"to_skip >= 0");
        }
        if bytes_to_output != 0 {
            if tagged_to_output <= SerializerDeserializer::kFixedRawDataCount {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer_BytecodeValueEncoder_96_1_32::internal_Encode_i32_c2fe7::<96>(
                        tagged_to_output,
                    ),
                    c"FixedRawData".as_ptr(),
                );
            } else {
                SnapshotByteSink::Put(
                    (*this).sink_,
                    SerializerDeserializer::kVariableRawData,
                    c"VariableRawData".as_ptr(),
                );
                SnapshotByteSink::PutUint30((*this).sink_, tagged_to_output as u32, c"length".as_ptr());
            }
            if IsSharedFunctionInfo_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // The bytecode age field can be changed by GC concurrently.
                let mut field_value: u16 = 0;
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(SharedFunctionInfo, age_) as i32,
                    size_of::<u16>() as i32,
                    &raw mut field_value as *const u8,
                );
            } else if IsCode_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // The instruction_start field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    Code::kInstructionStartOffset as i32,
                    size_of::<[u8; kSystemPointerSize as usize]>() as i32,
                    Serializer_ObjectSerializer_OutputRawData_field_value_1547.p() as *const u8,
                );
            } else if IsJSTypedArray_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // The external_pointer field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSTypedArray, external_pointer_) as i32,
                    size_of::<[u8; kSystemPointerSize as usize]>() as i32,
                    Serializer_ObjectSerializer_OutputRawData_field_value_1555.p() as *const u8,
                );
            } else if IsJSArrayBuffer_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // The backing_store field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSArrayBuffer, backing_store_) as i32,
                    size_of::<[u8; kSystemPointerSize as usize]>() as i32,
                    Serializer_ObjectSerializer_OutputRawData_field_value_1563.p() as *const u8,
                );
            } else if IsUncompiledDataWithoutPreparseDataWithJob((*this).object_.internal_op_deref_const_34859()) {
                // The job field contains a raw pointer that is not valid after
                // deserialization, so write zeros instead.
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    20,
                    size_of::<[u8; kSystemPointerSize as usize]>() as i32,
                    Serializer_ObjectSerializer_OutputRawData_field_value_1570.p() as *const u8,
                );
            } else if IsUncompiledDataWithPreparseDataAndJob((*this).object_.internal_op_deref_const_34859()) {
                OutputRawWithCustomField(
                    (*this).sink_,
                    object_start,
                    base,
                    bytes_to_output,
                    24,
                    size_of::<[u8; kSystemPointerSize as usize]>() as i32,
                    Serializer_ObjectSerializer_OutputRawData_field_value_1576.p() as *const u8,
                );
            } else if IsSeqString_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859()) {
                // SeqStrings may contain padding. Serialize the padding bytes as 0s to
                // make the snapshot content deterministic.
                let sizes = SeqString::GetDataAndPaddingSizes(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SeqString>(
                        (*this).object_.internal_op_deref_const_34859(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                );
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    bytes_to_output,
                    sizes.data_size.wrapping_sub(base).wrapping_add(sizes.padding_size),
                );
                rt::check!(_cmp, V8_Fatal, c"bytes_to_output == sizes.data_size - base + sizes.padding_size");
                let data_bytes_to_output = sizes.data_size.wrapping_sub(base);
                let _cmp = CmpGEImpl_i32_i32(data_bytes_to_output, 0);
                rt::check!(_cmp, V8_Fatal, c"data_bytes_to_output >= 0");
                let _cmp = CmpGEImpl_i32_i32(sizes.padding_size, 0);
                rt::check!(_cmp, V8_Fatal, c"sizes.padding_size >= 0");
                SnapshotByteSink::PutRaw(
                    (*this).sink_,
                    object_start.wrapping_add(base as usize) as *mut u8,
                    data_bytes_to_output as usize,
                    c"SeqStringData".as_ptr(),
                );
                SnapshotByteSink::PutN((*this).sink_, sizes.padding_size as usize, 0, c"SeqStringPadding".as_ptr());
            } else {
                if IsScopeInfo_Tagged_HeapObject((*this).object_.internal_op_deref_const_34859())
                    && ScopeInfo::HasInferredFunctionName(
                        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                            (*this).object_.internal_op_deref_const_34859(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                {
                    let scope_info = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                        (*this).object_.internal_op_deref_const_34859(),
                        SourceLocation::CurrentIfDebug(),
                    );
                    let inferred_name = Tagged_Object::new_TaggedImpl_1_usize(
                        ScopeInfo::inferred_function_name(scope_info.op_arrow()).base.base,
                    );
                    if IsString(inferred_name)
                        && String_::length(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                inferred_name,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ) > 0
                        && up_to_offset >= ScopeInfo::InferredFunctionNameOffset(scope_info.op_arrow())
                    {
                        SynchronizationPointSupport::BlockIfRequested(
                            SynchronizationPointSupport::Get(),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"SerializerOutputRawDataScopeInfo".as_ptr(),
                                __size_: 32,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                }
                SnapshotByteSink::PutRaw(
                    (*this).sink_,
                    object_start.wrapping_add(base as usize) as *mut u8,
                    bytes_to_output as usize,
                    c"Bytes".as_ptr(),
                );
            }
        }
    }
}

/// The instruction_start field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static Serializer_ObjectSerializer_OutputRawData_field_value_1547: rt::Global<[u8; kSystemPointerSize as usize]> =
    rt::Global::zeroed();

/// The external_pointer field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static Serializer_ObjectSerializer_OutputRawData_field_value_1555: rt::Global<[u8; kSystemPointerSize as usize]> =
    rt::Global::zeroed();

/// The backing_store field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static Serializer_ObjectSerializer_OutputRawData_field_value_1563: rt::Global<[u8; kSystemPointerSize as usize]> =
    rt::Global::zeroed();

/// The job field contains a raw pointer that is not valid after
/// deserialization, so write zeros instead.
pub static Serializer_ObjectSerializer_OutputRawData_field_value_1570: rt::Global<[u8; kSystemPointerSize as usize]> =
    rt::Global::zeroed();

pub static Serializer_ObjectSerializer_OutputRawData_field_value_1576: rt::Global<[u8; kSystemPointerSize as usize]> =
    rt::Global::zeroed();

impl ObjectCacheIndexMap {
    pub unsafe fn Values(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<FixedArray> {
        if Self::size(this) == 0 {
            return DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let externals = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::size(this) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let raw = externals.internal_op_deref_const_6bcd5();
        let mut it_scope = <IdentityMap_IteratableScope<i32, DefaultAllocationPolicy>>::new(&raw mut (*this).map_);
        let _it_scope = rt::guard(&raw mut it_scope);
        let mut it = <IdentityMap_IteratableScope<i32, DefaultAllocationPolicy>>::begin(&raw mut it_scope);
        while it.op_ne(<IdentityMap_IteratableScope<i32, DefaultAllocationPolicy>>::end(&raw mut it_scope)) {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                raw.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                *it.entry() as u32,
                it.key(),
                kDefaultMode,
            );
            <IdentityMap_Iterator_<i32, DefaultAllocationPolicy>>::op_inc(&raw mut it);
        }
        externals
    }
}

impl Serializer {
    pub unsafe fn SerializeReadOnlyObjectReference(
        this: *mut Self,
        obj: Tagged_HeapObject,
        sink: *mut SnapshotByteSink,
    ) -> bool {
        if !HeapLayout::InReadOnlySpace(obj) {
            return false;
        }
        // For objects on the read-only heap, never serialize the object, but instead
        // create a back reference that encodes the page number as the chunk_index and
        // the aligned offset within the page.
        let address = obj.address();
        let chunk = BasePage::FromAddress_Isolate_ptr(Self::isolate(this), address);
        let mut chunk_index: u32 = 0;
        let read_only_space = Heap::read_only_space(Isolate::heap(Self::isolate(this)));
        let range_1 = ReadOnlySpace::pages(read_only_space);
        for page in rt::values(
            vector_ReadOnlyPage_ptr::begin_const(range_1).__i_,
            vector_ReadOnlyPage_ptr::end_const(range_1).__i_,
        ) {
            if chunk == page as *mut BasePage {
                break;
            }
            chunk_index = chunk_index.wrapping_add(1);
        }
        let chunk_offset = BasePage::Offset(chunk, address) as u32;
        let encoded = chunk_index.wrapping_shl(SerializerDeserializer::kReadOnlyHeapRefOffsetBits as u32)
            | chunk_offset.wrapping_shr(kObjectAlignmentBits as u32);
        SnapshotByteSink::Put(sink, SerializerDeserializer::kReadOnlyHeapRef, c"ReadOnlyHeapRef".as_ptr());
        SnapshotByteSink::PutUint30(sink, encoded, c"ReadOnlyHeapRef".as_ptr());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMap {
    pub base: CodeEventLogger,
    pub address_to_name_map_: CodeAddressMap_NameMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMap_vtable {
    pub destroy: unsafe fn(*mut CodeAddressMap),
    pub delete: unsafe fn(*mut CodeAddressMap),
    pub CodeCreateEvent: unsafe fn(*mut CodeAddressMap, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut CodeAddressMap, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut CodeAddressMap, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut CodeAddressMap, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut CodeAddressMap,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut CodeAddressMap, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut CodeAddressMap),
    pub CodeDisableOptEvent: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut CodeAddressMap, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut CodeAddressMap, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut CodeAddressMap),
    pub is_listening_to_code_events: unsafe fn(*mut CodeAddressMap) -> bool,
    pub allows_code_compaction: unsafe fn(*mut CodeAddressMap) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut CodeAddressMap, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut CodeAddressMap, *const WasmCode, *const i8, usize),
}

pub static CodeAddressMap_VTABLE: rt::Const<(rt::VTable<CodeAddressMap_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAddressMap_vtable {
        destroy: CodeAddressMap::dtor,
        delete: |p0| unsafe {
            CodeAddressMap::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
        },
        CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                p0 as *mut CodeEventLogger,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
        },
        CallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        GetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        SetterCallbackEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::RegExpCodeCreateEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        CodeMoveEvent: |p0, p1, p2| unsafe {
            CodeAddressMap::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        BytecodeMoveEvent: |p0, p1, p2| unsafe {
            CodeAddressMap::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        NativeContextMoveEvent: |p0, p1, p2| unsafe {
            CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
        },
        CodeMovingGCEvent: |p0| unsafe { CodeEventLogger::CodeMovingGCEvent(p0 as *mut CodeEventLogger) },
        CodeDisableOptEvent: |p0, p1, p2| unsafe {
            CodeAddressMap::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
        },
        CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::CodeDependencyChangeEvent(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
            CodeAddressMap::LogRecordedBuffer_Tagged_AbstractCode(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        LogRecordedBuffer_2: CodeAddressMap::LogRecordedBuffer,
    },
},));

impl CodeAddressMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const CodeAddressMap_VTABLE.0.0.slots as *const rt::Table;
        CodeAddressMap_NameMap::ctor(&raw mut (*this).address_to_name_map_);
        rt::check!(
            Logger::AddListener(Isolate::logger(isolate), &raw mut (*this).base.base),
            V8_Fatal,
            c"isolate->logger()->AddListener(this)"
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CodeAddressMap_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(
            Logger::RemoveListener(Isolate::logger((*this).base.isolate_), &raw mut (*this).base.base),
            V8_Fatal,
            c"isolate_->logger()->RemoveListener(this)"
        );
        CodeAddressMap_NameMap::dtor(&raw mut (*this).address_to_name_map_);
        CodeEventLogger::dtor(this as *mut CodeEventLogger);
    }

    #[inline]
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream>,
        to: internal_Tagged_c3d49<InstructionStream>,
    ) {
        CodeAddressMap_NameMap::Move(&raw mut (*this).address_to_name_map_, from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray>,
        to: internal_Tagged_c3d49<BytecodeArray>,
    ) {
        CodeAddressMap_NameMap::Move(&raw mut (*this).address_to_name_map_, from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn Lookup(this: *mut Self, address: usize) -> *const i8 {
        CodeAddressMap_NameMap::Lookup(&raw mut (*this).address_to_name_map_, address)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMap_NameMap {
    pub impl_: PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>,
}

impl CodeAddressMap_NameMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::ctor_DefaultAllocationPolicy(&raw mut (*this).impl_, kDefaultHashMapCapacity, rt::zeroed!(DefaultAllocationPolicy));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut p = TemplateHashMapImpl_void_ptr_9936::base_Start_const_b3ace(&raw const (*this).impl_.base);
        while !p.is_null() {
            internal_DeleteArray_T_63_a7703::<i8>((*p).value as *const i8);
            p = TemplateHashMapImpl_void_ptr_9936::base_Next_TemplateHashMapEntry_void_ptr_void_ptr_ptr_cons_90af1(
                &raw const (*this).impl_.base,
                p,
            );
        }
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::dtor(
            &raw mut (*this).impl_,
        );
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, code_address: usize, name: *const i8, name_size: usize) {
        let entry = Self::FindOrCreateEntry(this, code_address);
        if (*entry).value.is_null() {
            (*entry).value = Self::CopyName(name, name_size) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn Lookup(this: *mut Self, code_address: usize) -> *const i8 {
        let entry = Self::FindEntry(this, code_address);
        if !entry.is_null() { (*entry).value as *const i8 } else { std::ptr::null::<i8>() }
    }

    #[inline]
    pub unsafe fn Move(this: *mut Self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let from_entry = Self::FindEntry(this, from);
        let value = (*from_entry).value;
        Self::RemoveEntry(this, from_entry);
        let to_entry = Self::FindOrCreateEntry(this, to);
        (*to_entry).value = value;
    }

    #[inline]
    pub unsafe fn CopyName(name: *const i8, name_size: usize) -> *mut i8 {
        let result = NewArray::<i8>(name_size.wrapping_add(1));
        for i in 0..name_size {
            let mut c = *name.add(i);
            if c == 0 {
                c = b' ' as i8;
            }
            *result.add(i) = c;
        }
        *result.add(name_size) = 0;
        result
    }

    #[inline]
    pub unsafe fn FindOrCreateEntry(
        this: *mut Self,
        code_address: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImpl_void_ptr_9936::base_LookupOrInsert_void_ptr_ref_u32_3edc1(
            &raw mut (*this).impl_.base,
            &(code_address as *mut rt::c_void),
            ComputeAddressHash(code_address),
        )
    }

    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        code_address: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImpl_void_ptr_9936::base_Lookup_void_ptr_ref_u32_const_acfcf(
            &raw const (*this).impl_.base,
            &(code_address as *mut rt::c_void),
            ComputeAddressHash(code_address),
        )
    }

    #[inline]
    pub unsafe fn RemoveEntry(this: *mut Self, entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) {
        TemplateHashMapImpl_void_ptr_9936::base_Remove_void_ptr_ref_u32_2c23e(
            &raw mut (*this).impl_.base,
            &raw const (*entry).key,
            TemplateHashMapEntry::<*mut rt::c_void, *mut rt::c_void>::base_hash_const_fe6b5(entry),
        );
    }
}

impl CodeAddressMap {
    #[inline]
    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: internal_Tagged_c3d49<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        CodeAddressMap_NameMap::Insert(&raw mut (*this).address_to_name_map_, code.base.address(), name, length);
    }

    #[inline]
    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCacheIndexMap {
    pub map_: internal_IdentityMap_03147<i32, DefaultAllocationPolicy>,
    pub next_index_: i32,
}

impl ObjectCacheIndexMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_dtor_bdd96(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self { map_: internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::internal_new_Heap_ptr_DefaultAllocationPolicy_7fdc8(heap, rt::zeroed!(DefaultAllocationPolicy)), next_index_: 0 }
    }

    /// If |obj| is in the map, immediately return true.  Otherwise add it to the
    /// map and return false. In either case set |*index_out| to the index
    /// associated with the map.
    #[inline]
    pub unsafe fn LookupOrInsert(this: *mut Self, obj: Tagged_HeapObject, index_out: *mut i32) -> bool {
        let find_result = internal_IdentityMap_03147::<i32, DefaultAllocationPolicy>::FindOrInsert(
            &raw mut (*this).map_,
            Tagged_Object::new_TaggedImpl_1_usize(obj.base),
        );
        if !find_result.already_exists {
            let v_1 = (*this).next_index_;
            (*this).next_index_ = v_1.wrapping_add(1);
            *find_result.entry = v_1;
        }
        *index_out = *find_result.entry;
        find_result.already_exists
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).next_index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: SerializerDeserializer,
    /// Used directly by subclasses.
    pub sink_: SnapshotByteSink,
    pub isolate_: *mut Isolate,
    pub reference_map_: SerializerReferenceMap,
    pub external_reference_encoder_: ExternalReferenceEncoder,
    pub root_index_map_: RootIndexMap,
    pub code_address_map_: unique_ptr_CodeAddressMap,
    pub code_buffer_: vector_JsType,
    /// To handle stack overflow.
    pub deferred_objects_: GlobalHandleVector<HeapObject>,
    pub num_back_refs_: i32,
    pub backref_locations_: vector_BackrefLocation,
    pub backref_counts_: vector_BigO,
    /// Used to provide deterministic IDs to the serialized dispatch handles.
    pub dispatch_handle_map_: unordered_map_JSDispatchHandle_u32,
    /// Objects which have started being serialized, but haven't yet been allocated
    /// with the allocator, are considered "pending". References to them don't have
    /// an allocation to backref to, so instead they are registered as pending
    /// forward references, which are resolved once the object is allocated.
    ///
    /// Forward references are registered in a deterministic order, and can
    /// therefore be identified by an incrementing integer index, which is
    /// effectively an index into a vector of the currently registered forward
    /// refs. The references in this vector might not be resolved in order, so we
    /// can only clear it (and reset the indices) when there are no unresolved
    /// forward refs remaining.
    pub next_forward_ref_id_: i32,
    pub unresolved_forward_refs_: i32,
    pub forward_refs_per_pending_object_: internal_IdentityMap_03147<*mut vector_i32, DefaultAllocationPolicy>,
    /// Used to keep track of the off-heap backing stores used by TypedArrays/
    /// ArrayBuffers. Note that the index begins at 1 and not 0, because when a
    /// TypedArray has an on-heap backing store, the backing_store pointer in the
    /// corresponding ArrayBuffer will be null, which makes it indistinguishable
    /// from index 0.
    pub seen_backing_stores_index_: u32,
    pub recursion_depth_: i32,
    pub flags_: Flags<u32>,
    pub serializer_tracks_serialization_statistics_: bool,
    pub allocation_size_: [usize; kNumberOfSnapshotSpaces as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_vtable {
    pub destroy: unsafe fn(*mut Serializer),
    pub delete: unsafe fn(*mut Serializer),
    pub VisitRootPointers: unsafe fn(*mut Serializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut Serializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut Serializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut Serializer, usize, usize),
    pub Synchronize: unsafe fn(*mut Serializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const Serializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut Serializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut Serializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut Serializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const Serializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut Serializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut Serializer, u32, ExternalPointerTag) -> bool,
}

pub static Serializer_VTABLE: rt::Const<(rt::VTable<Serializer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Serializer_vtable {
        destroy: Serializer::dtor,
        delete: |p0| unsafe {
            Serializer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            Serializer::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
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
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        SerializeDeferredObject: |p0, p1| unsafe { Serializer::SerializeDeferredObject(p0, rt::same_bytes(p1)) },
        SerializeObjectImpl: |p0, p1, p2| rt::pure_virtual(),
        MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0, rt::same_bytes(p1)) },
        SerializeSlicedStringsAsSequentialStrings: Serializer::SerializeSlicedStringsAsSequentialStrings,
        trusted_serializer: Serializer::trusted_serializer,
        SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
            Serializer::SerializeTrustedExternalReference(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl Serializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const Serializer_VTABLE.0.0.slots as *const rt::Table;
        internal_IdentityMap_03147::<*mut vector_i32, DefaultAllocationPolicy>::internal_dtor_fed32(
            &raw mut (*this).forward_refs_per_pending_object_,
        );
        unordered_map_JSDispatchHandle_u32::__Cr_dtor_0fbf7(&raw mut (*this).dispatch_handle_map_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).backref_counts_);
        vector_BackrefLocation::__Cr_dtor_6810b(&raw mut (*this).backref_locations_);
        GlobalHandleVector::<HeapObject>::dtor(&raw mut (*this).deferred_objects_);
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).code_buffer_);
        unique_ptr_CodeAddressMap::__Cr_dtor_afa60(&raw mut (*this).code_address_map_);
        SerializerReferenceMap::dtor(&raw mut (*this).reference_map_);
        SnapshotByteSink::dtor(&raw mut (*this).sink_);
        SerializerDeserializer::dtor(this as *mut SerializerDeserializer);
    }

    #[inline]
    pub unsafe fn Payload(this: *const Self) -> *const vector_JsType {
        SnapshotByteSink::data(&raw const (*this).sink_)
    }

    #[inline]
    pub unsafe fn ReferenceMapContains(this: *mut Self, o: DirectHandle<HeapObject>) -> bool {
        !SerializerReferenceMap::LookupReference_DirectHandle_HeapObject(Self::reference_map(this), o).is_null()
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_RecursionScope {
    pub serializer_: *mut Serializer,
}

impl rt::Destroy for Serializer_RecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Serializer_RecursionScope) { Serializer_RecursionScope::dtor(this) }
}

impl Serializer_RecursionScope {
    #[inline]
    pub unsafe fn new(serializer: *mut Serializer) -> Self {
        let this = Self { serializer_: serializer };
        (*this.serializer_).recursion_depth_ = (*this.serializer_).recursion_depth_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).serializer_).recursion_depth_ = (*(*this).serializer_).recursion_depth_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn ExceedsMaximum(this: *const Self) -> bool {
        (*(*this).serializer_).recursion_depth_ > Self::kMaxRecursionDepth
    }

    #[inline]
    pub unsafe fn ExceedsMaximumBy(this: *const Self) -> i32 {
        (*(*this).serializer_).recursion_depth_.wrapping_sub(Self::kMaxRecursionDepth)
    }

    pub const kMaxRecursionDepth: i32 = 32;
}

impl Serializer {
    /// Whether sliced strings are serialized as sequential strings, so that the
    /// deserialized strings do not depend on their parents.
    #[inline]
    pub unsafe fn SerializeSlicedStringsAsSequentialStrings(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn TryEncodeExternalReference(this: *mut Self, addr: usize) -> Maybe<ExternalReferenceEncoder_Value> {
        ExternalReferenceEncoder::TryEncode(&raw const (*this).external_reference_encoder_, addr)
    }

    #[inline]
    pub unsafe fn trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        std::ptr::null_mut::<TrustedSectionSerializer>()
    }

    #[inline]
    pub unsafe fn trusted_serializer_const(this: *const Self) -> *const TrustedSectionSerializer {
        ((**(this as *const *const Serializer_vtable)).trusted_serializer)(this as *mut Self)
    }

    #[inline]
    pub unsafe fn QueueDeferredObject(this: *mut Self, obj: Tagged_HeapObject) {
        GlobalHandleVector::<HeapObject>::Push_Tagged_HeapObject(&raw mut (*this).deferred_objects_, obj);
    }

    #[inline]
    pub unsafe fn reference_map(this: *mut Self) -> *mut SerializerReferenceMap { &raw mut (*this).reference_map_ }

    #[inline]
    pub unsafe fn root_index_map(this: *const Self) -> *const RootIndexMap { &raw const (*this).root_index_map_ }

    #[inline]
    pub unsafe fn allow_unknown_external_references_for_testing(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).flags_, Snapshot::kAllowUnknownExternalReferencesForTesting).to_u32() != 0
    }

    #[inline]
    pub unsafe fn allow_active_isolate_for_testing(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).flags_, Snapshot::kAllowActiveIsolateForTesting).to_u32() != 0
    }

    #[inline]
    pub unsafe fn reconstruct_read_only_and_shared_object_caches_for_testing(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).flags_, Snapshot::kReconstructReadOnlyAndSharedObjectCachesForTesting).to_u32()
            != 0
    }

    #[inline]
    pub unsafe fn allow_serializing_all_trusted_objects(this: *const Self) -> bool {
        base_op_and_T_T_26ac5((*this).flags_, Snapshot::kAllowSerializingAllTrustedObjects).to_u32() != 0
    }

    #[inline]
    pub unsafe fn serializer_tracks_serialization_statistics(this: *const Self) -> bool {
        (*this).serializer_tracks_serialization_statistics_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_BackrefLocation {
    pub position: usize,
    pub index: u32,
    pub length: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_ObjectSerializer {
    pub base: ObjectVisitor,
    pub isolate_: *mut Isolate,
    pub serializer_: *mut Serializer,
    pub object_: Handle<HeapObject>,
    pub sink_: *mut SnapshotByteSink,
    pub bytes_processed_so_far_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer_ObjectSerializer_vtable {
    pub destroy: unsafe fn(*mut Serializer_ObjectSerializer),
    pub delete: unsafe fn(*mut Serializer_ObjectSerializer),
    pub VisitPointers: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut Serializer_ObjectSerializer, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut Serializer_ObjectSerializer, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut Serializer_ObjectSerializer, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut Serializer_ObjectSerializer, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut Serializer_ObjectSerializer, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut Serializer_ObjectSerializer, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut Serializer_ObjectSerializer, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut Serializer_ObjectSerializer, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut Serializer_ObjectSerializer, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut Serializer_ObjectSerializer, usize),
}

impl rt::Destroy for Serializer_ObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Serializer_ObjectSerializer) { Serializer_ObjectSerializer::dtor(this) }
}

pub static Serializer_ObjectSerializer_VTABLE: rt::Const<(rt::VTable<Serializer_ObjectSerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Serializer_ObjectSerializer_vtable {
            destroy: Serializer_ObjectSerializer::dtor,
            delete: |p0| unsafe {
                Serializer_ObjectSerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                Serializer_ObjectSerializer::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                Serializer_ObjectSerializer::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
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
                Serializer_ObjectSerializer::VisitCodeTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitEmbeddedPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitExternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitInternalReference(p0, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitOffHeapTarget(p0, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitCppHeapPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                Serializer_ObjectSerializer::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitProtectedPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                Serializer_ObjectSerializer::VisitJSDispatchTableEntry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                ObjectVisitor::VisitMapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
        },
    },));

impl Serializer_ObjectSerializer {
    #[inline]
    pub unsafe fn new(serializer: *mut Serializer, obj: Handle<HeapObject>, sink: *mut SnapshotByteSink) -> Self {
        let mut this = Self {
            base: ObjectVisitor::new(),
            isolate_: Serializer::isolate(serializer),
            serializer_: serializer,
            object_: obj,
            sink_: sink,
            bytes_processed_so_far_: 0,
        };
        this.base.vptr = &raw const Serializer_ObjectSerializer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitor::dtor(this as *mut ObjectVisitor); }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }
}
