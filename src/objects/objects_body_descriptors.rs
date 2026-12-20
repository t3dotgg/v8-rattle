// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-body-descriptors-inl.h, src/objects/objects-body-descriptors.h

use crate::include::v8_internal::{
    TagRange, kAccessorInfoGetterTag, kAccessorInfoSetterTag, kAnyForeignExternalPointerTagRange,
    kAnySharedManagedExternalPointerTagRange, kApiIndexedPropertyDefinerCallbackTag,
    kApiIndexedPropertyDeleterCallbackTag, kApiIndexedPropertyDescriptorCallbackTag,
    kApiIndexedPropertyEnumeratorCallbackTag, kApiIndexedPropertyGetterCallbackTag,
    kApiIndexedPropertyIndexOfCallbackTag, kApiIndexedPropertyIterableToListCallbackTag,
    kApiIndexedPropertyQueryCallbackTag, kApiIndexedPropertySetterCallbackTag, kApiNamedPropertyDefinerCallbackTag,
    kApiNamedPropertyDeleterCallbackTag, kApiNamedPropertyDescriptorCallbackTag,
    kApiNamedPropertyEnumeratorCallbackTag, kApiNamedPropertyGetterCallbackTag, kApiNamedPropertyQueryCallbackTag,
    kApiNamedPropertySetterCallbackTag, kArrayBufferExtensionTag, kFunctionTemplateInfoCallbackTag,
    kWasmStackMemoryTag,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::array::__Cr_array_b7f31;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocIterator;
use crate::src::common::globals::{
    TrustedPointerMode, kAcquireLoad, kEmbedderDataSlotSize, kTaggedSize, trusted_pointer_mode,
};
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::heap::ExternalPointerSlotInvalidator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::NewSpaceVisitor;
use crate::src::heap::mark_compact::{
    MainMarkingVisitor, MarkCompactCollector_SharedHeapObjectVisitor, RecordMigratedSlotVisitor,
};
use crate::src::heap::marking_visitor::MarkingVisitorBase;
use crate::src::heap::scavenger::{
    ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase, ScavengerPromotedObjectVisitor,
};
use crate::src::heap::sweeper::PromotedPageRecordMigratedSlotVisitor;
use crate::src::heap::visit_object::ObjectVisitorForwarder;
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    TrustedCast_Tagged_HeapObject, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::cpp_heap_external_object::CppHeapExternalObject;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfo};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackMetadata, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_0a70, TaggedArrayBase_442b,
    TaggedArrayBase_56cf, TaggedArrayBase_6b0d, TaggedArrayBase_ArrayList_Object_HeapObject,
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_RegExpMatchInfo_Smi, TaggedArrayBase_WeakFixedArray_MaybeObject,
    TaggedArrayBase_a8fc, TaggedArrayBase_bb52, TaggedArrayBase_bc34, TaggedArrayBase_bd90, TaggedArrayBase_ebc1,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, PrimitiveArrayBase_ByteArray_u8, PrimitiveArrayBase_FixedDoubleArray_f64,
    PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray,
};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase, kElementsStartIndex,
    kEntrySize,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{kUncachedExternalStringMask, kUncachedExternalStringTag};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{
    JSAPIObjectWithEmbedderSlots, JSDate, JSExternalObject, JSObject, JSReceiver, JSSpecialObject,
    kExternalObjectValueTagRange,
};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{ExtendedMap, IsExtendedMap, Map};
use crate::src::objects::number_string_cache::{DoubleStringCache, DoubleStringCache_Entry};
use crate::src::objects::ordered_hash_table::{
    SmallOrderedHashMap, SmallOrderedHashSet, SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{
    InterpreterData, PreparseData, SharedFunctionInfo, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::string::{ExternalString, UncachedExternalString};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{TurbofanBitsetType, TurbofanOtherNumberConstantType, TurbofanRangeType};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftWord32RangeType, TurboshaftWord32SetType,
    TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitor_vtable};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::{
    TrustedPointerTag, kBytecodeArrayTrustedPointerTag, kCodeTrustedPointerTag, kDebugInfoTrustedPointerTag,
    kInterpreterDataTrustedPointerTag, kRegExpDataTrustedPointerTag, kSharedWasmDispatchTableTrustedPointerTag,
    kSharedWasmTrustedInstanceDataTrustedPointerTag, kUncompiledDataTrustedPointerTag,
    kWasmDispatchTableTrustedPointerTag, kWasmFunctionDataTrustedPointerTagRange,
    kWasmInternalFunctionTrustedPointerTag, kWasmSuspenderTrustedPointerTag, kWasmTrustedInstanceDataTrustedPointerTag,
};
use crate::src::wasm::struct_types::{CanonicalStructType, StructTypeBase};
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCapiFunctionData, WasmCustomMap, WasmDispatchTable, WasmDispatchTableForImports,
    WasmExportedFunctionData, WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmNull, WasmResumeData, WasmStackObject, WasmStruct, WasmSuspenderObject,
    WasmSuspendingObject, WasmTableObject, WasmTagObject, WasmTrustedInstanceData,
    WasmTrustedInstanceData_kProtectedFieldOffsets, WasmTrustedInstanceData_kTaggedFieldOffsets, WasmTypeInfo,
};
use rt::offset_of;

impl<const START_OFFSET: i32> FlexibleBodyDescriptor<START_OFFSET> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(object.op_arrow(), map)
    }
}

impl BodyDescriptorBase {
    /// Treats all header and in-object fields in the range as tagged. Figures out
    /// dynamically whether the object has embedder fields and visits them
    /// accordingly (as tagged fields and as external pointers).
    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ExternalPointerSlotInvalidator>(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ExternalPointerSlotInvalidator::VisitCppHeapPointer(
                    v,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ee14(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_ed6d(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_d4f5(obj, offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset), v);
                ObjectVisitor::VisitCppHeapPointer(
                    v as *mut ObjectVisitor,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_ConcurrentMarkingVisitor(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
                    v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_MainMarkingVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_MainMarkingVisitor(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
                    v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_SharedHeapObjectVisitor(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ObjectVisitor::VisitCppHeapPointer(
                    v as *mut ObjectVisitor,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_ObjectVisitorForwarder(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_ObjectVisitorForwarder(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ObjectVisitorForwarder::VisitCppHeapPointer(
                    v,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::IteratePointer_RecordMigratedSlotVisitor(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ObjectVisitor::VisitCppHeapPointer(
                    v as *mut ObjectVisitor,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerCopiedObjectVisitor>(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ObjectVisitor::VisitCppHeapPointer(
                    v as *mut ObjectVisitor,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerPromotedObjectVisitor>(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                ObjectVisitor::VisitCppHeapPointer(
                    v as *mut ObjectVisitor,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyImpl<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let header_end_offset = JSObject::GetHeaderSize(map);
        let inobject_fields_start_offset = Map::GetInObjectPropertyOffset(map.op_arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::IteratePointers::<N>(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
                    obj,
                    offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                    v,
                );
                YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
                    v,
                    obj,
                    HeapObject::RawCppHeapPointerField(
                        obj.op_arrow(),
                        offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                    ),
                );
                offset = offset.wrapping_add(kEmbedderDataSlotSize);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }

    /// Treats all header and in-object fields in the range as tagged.
    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IteratePointers<const N: i32>(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            NewSpaceVisitor::<YoungGenerationMarkingVisitor<N>>::VisitMapPointer(
                v as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<N>>,
                obj,
            );
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        YoungGenerationMarkingVisitor::<N>::VisitPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3<const N: i32>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        YoungGenerationMarkingVisitor::<N>::VisitPointer(v, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers<const N: i32>(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        YoungGenerationMarkingVisitor::<N>::VisitPointers_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset),
            HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_4f8cf<const N: i32>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        YoungGenerationMarkingVisitor::<N>::VisitPointer_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointers<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitCustomWeakPointers(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateEphemeron<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitEphemeron(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            index,
            HeapObject::RawField(obj.op_arrow(), key_offset),
            HeapObject::RawField(obj.op_arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointer<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitCustomWeakPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
        tag_range: TagRange,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitTrustedPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawTrustedPointerField(obj.op_arrow(), offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
        tag_range: TagRange,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitTrustedPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            HeapObject::RawTrustedPointerField(obj.op_arrow(), offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d<
        T: Copy,
        ObjectVisitor: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitTrustedPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            TrustedPointerSlot::internal_new_T_464_b9111::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_9b5cf<
        T: Copy,
        ObjectVisitor: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitTrustedPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            TrustedPointerSlot::internal_new_T_464_5ede1::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f<
        T: Copy,
        ObjectVisitor: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitTrustedPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            TrustedPointerSlot::internal_new_T_464_b9111::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_c58ef<
        T: Copy,
        ObjectVisitor: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitTrustedPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            TrustedPointerSlot::internal_new_T_464_5ede1::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9<
        T: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitorForwarder::VisitTrustedPointer(
            v,
            obj,
            TrustedPointerSlot::internal_new_T_464_b9111::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__2dbd9<
        T: Copy,
        const N: u16,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitorForwarder::VisitTrustedPointer(
            v,
            obj,
            TrustedPointerSlot::internal_new_T_464_5ede1::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        Self::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_9b5cf::<
            Code,
            ObjectVisitor,
            13,
        >(obj, member, v, mode);
    }

    #[inline]
    pub unsafe fn internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        Self::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_c58ef::<
            Code,
            ObjectVisitor,
            13,
        >(obj, member, v, mode);
    }

    #[inline]
    pub unsafe fn internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        tag_range: TagRange,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitTrustedPointerTableEntry(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawTrustedPointerField(
                obj.op_arrow(),
                offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
                tag_range,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f<
        ObjectVisitor: Copy,
    >(
        obj: Tagged_HeapObject,
        tag_range: TagRange,
        v: *mut ObjectVisitor,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitTrustedPointerTableEntry(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            HeapObject::RawTrustedPointerField(
                obj.op_arrow(),
                offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
                tag_range,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        crate::src::objects::visitors::ObjectVisitor::VisitProtectedPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            host,
            TrustedObject::RawProtectedPointerField(host.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(HeapObject::Relaxed_ReadField_u32(
            obj.op_arrow(),
            offset as usize,
        ));
        crate::src::objects::visitors::ObjectVisitor::VisitJSDispatchTableEntry(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            handle,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17<ObjectVisitor: Copy>(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(HeapObject::Relaxed_ReadField_u32(
            obj.op_arrow(),
            offset as usize,
        ));
        MarkingVisitorBase::<ObjectVisitor>::VisitJSDispatchTableEntry(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            handle,
        );
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_eae8(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateJSObjectBodyWithoutEmbedderFieldsImpl_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // This body iteration assumes that there's no embedder fields.
        Self::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }
}

/// This is a BodyDescriptor helper for usage within JSAPIObjectWithEmbedderSlots
/// and JSSpecialObject. The class hierarchies are separate but
/// `kCppHeapWrappableOffset` is the same for both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor {
    pub _empty: u8,
}

impl JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor {
    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Visit JSObject header.
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ExternalPointerSlotInvalidator::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_38ae(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitorForwarder::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsHeader<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSObject, base.properties_or_hash_) as i32,
            JSObject::kEndOfStrongFieldsOffset,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, Self::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_PromotedPageRecordMigratedSlotVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_eae8(map, obj, N, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_ConcurrentMarkingVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_MainMarkingVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_MainMarkingVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_SharedHeapObjectVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_SharedHeapObjectVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_ObjectVisitorForwarder_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_ObjectVisitorForwarder(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_RecordMigratedSlotVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerCopiedObjectVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerPromotedObjectVisitor_ptr<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithoutEmbedderSlotsTail<const N: i32, const M: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyWithoutEmbedderFieldsImpl::<N>(map, obj, M, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_d376(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_2888(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, Self::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_0e8e(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_de1b(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(map, obj, Self::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_9b79(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_8286(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(map, obj, Self::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_580d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_2c22(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateJSAPIObjectWithEmbedderSlotsTail_c7c9(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            Self::kHeaderSize,
            object_size,
            v,
        );
    }

    pub const kHeaderSize: i32 = JSSpecialObject::kHeaderSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlots_BodyDescriptor {
    pub _empty: u8,
}

impl JSAPIObjectWithEmbedderSlots_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_d376(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_0ede(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_38ae(
            map,
            obj,
            object_size,
            v,
        );
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_2888(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ConcurrentMarkingVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_0e8e(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_MainMarkingVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_de1b(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_SharedHeapObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_9b79(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ObjectVisitorForwarder(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_8286(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_RecordMigratedSlotVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_580d(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_2c22(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_c7c9(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader::<N>(
            map,
            obj,
            object_size,
            v,
        );
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail::<N>(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxy_BodyDescriptor {
    pub _empty: u8,
}

impl JSGlobalProxy_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_d376(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_9f7e(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_38ae(
            map,
            obj,
            object_size,
            v,
        );
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_2888(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ConcurrentMarkingVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_0e8e(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_MainMarkingVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_de1b(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_SharedHeapObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_9b79(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ObjectVisitorForwarder(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_8286(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_RecordMigratedSlotVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_580d(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_2c22(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail_c7c9(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader::<N>(
            map,
            obj,
            object_size,
            v,
        );
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsTail::<N>(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapExternalObject_BodyDescriptor {
    pub _empty: u8,
}

impl CppHeapExternalObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_206_85e21<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        crate::src::objects::visitors::ObjectVisitor::VisitCppHeapPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_206_454af<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_206_e9b2f<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(
                obj.op_arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable_) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        CppHeapExternalObject::kHeaderSize
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn IteratePointers_ed6d(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            PromotedPageRecordMigratedSlotVisitor::VisitMapPointer(v, obj);
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        PromotedPageRecordMigratedSlotVisitor::VisitPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointers_ConcurrentMarkingVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_18680(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
            );
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_daca6(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, obj, HeapObject::RawField(obj.op_arrow(), start_offset), HeapObject::RawField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IteratePointers_MainMarkingVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitMapPointer_Tagged_HeapObject_9cb1f(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
            );
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_50f61(v as *mut MarkingVisitorBase<MainMarkingVisitor>, obj, HeapObject::RawField(obj.op_arrow(), start_offset), HeapObject::RawField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IteratePointers_SharedHeapObjectVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            MarkCompactCollector_SharedHeapObjectVisitor::VisitMapPointer(v, obj);
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        MarkCompactCollector_SharedHeapObjectVisitor::VisitPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointers_ObjectVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            ((**(v as *const *const ObjectVisitor_vtable)).VisitMapPointer)(v, rt::same_bytes(obj));
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        ((**(v as *const *const ObjectVisitor_vtable)).VisitPointers)(
            v,
            rt::same_bytes(obj),
            rt::same_bytes(HeapObject::RawField(obj.op_arrow(), start_offset)),
            rt::same_bytes(HeapObject::RawField(obj.op_arrow(), end_offset)),
        );
    }

    #[inline]
    pub unsafe fn IteratePointers_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            ObjectVisitorForwarder::VisitMapPointer(v, obj);
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        ObjectVisitorForwarder::VisitPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointers_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            RecordMigratedSlotVisitor::VisitMapPointer(v, obj);
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        RecordMigratedSlotVisitor::VisitPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointers_ScavengerCopiedObjectVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitMapPointer(
                v as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
                obj,
            );
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_0b759(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawField(obj.op_arrow(), start_offset), HeapObject::RawField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IteratePointers_ScavengerPromotedObjectVisitor(
        obj: Tagged_HeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map_) {
            NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitMapPointer(
                v as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
                obj,
            );
            start_offset = start_offset.wrapping_add(kTaggedSize);
        }
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedObjectSlot_Compress_35cfa(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawField(obj.op_arrow(), start_offset), HeapObject::RawField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IteratePointer_d4f5(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        PromotedPageRecordMigratedSlotVisitor::VisitPointer(v, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IteratePointer_ConcurrentMarkingVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IteratePointer_MainMarkingVisitor(obj: Tagged_HeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointer_SharedHeapObjectVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IteratePointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitPointer(v, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IteratePointer_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        RecordMigratedSlotVisitor::VisitPointer(v, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_35ff(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        PromotedPageRecordMigratedSlotVisitor::VisitPointers_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset),
            HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_ConcurrentMarkingVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_19464(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset), HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_MainMarkingVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_4b202(v as *mut MarkingVisitorBase<MainMarkingVisitor>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset), HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_SharedHeapObjectVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        MarkCompactCollector_SharedHeapObjectVisitor::VisitPointers_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset),
            HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitPointers_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset),
            HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        RecordMigratedSlotVisitor::VisitPointers_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset),
            HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_05ece(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset), HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitPointers_Tagged_HeapObject_CompressedMaybeObjectSlot_Com_50539(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), start_offset), HeapObject::RawMaybeWeakField(obj.op_arrow(), end_offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_104b(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        PromotedPageRecordMigratedSlotVisitor::VisitPointer_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_ConcurrentMarkingVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_4a481(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_MainMarkingVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedMaybeObjectSlot_e919d(v as *mut MarkingVisitorBase<MainMarkingVisitor>, obj, HeapObject::RawMaybeWeakField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_SharedHeapObjectVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_ObjectVisitor(obj: Tagged_HeapObject, offset: i32, v: *mut ObjectVisitor) {
        ((**(v as *const *const ObjectVisitor_vtable)).VisitPointer_2)(
            v,
            rt::same_bytes(obj),
            rt::same_bytes(HeapObject::RawMaybeWeakField(obj.op_arrow(), offset)),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitPointer_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateMaybeWeakPointer_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        RecordMigratedSlotVisitor::VisitPointer_CompressedMaybeObjectSlot(
            v,
            obj,
            HeapObject::RawMaybeWeakField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointers_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitCustomWeakPointers(
            v,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointers_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::VisitCustomWeakPointers(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawField(obj.op_arrow(), start_offset),
            HeapObject::RawField(obj.op_arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateEphemeron_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitEphemeron(
            v,
            obj,
            index,
            HeapObject::RawField(obj.op_arrow(), key_offset),
            HeapObject::RawField(obj.op_arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateEphemeron_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        RecordMigratedSlotVisitor::VisitEphemeron(
            v,
            obj,
            index,
            HeapObject::RawField(obj.op_arrow(), key_offset),
            HeapObject::RawField(obj.op_arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateEphemeron_ScavengerPromotedObjectVisitor(
        obj: Tagged_HeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        ScavengerPromotedObjectVisitor::VisitEphemeron(
            v,
            obj,
            index,
            HeapObject::RawField(obj.op_arrow(), key_offset),
            HeapObject::RawField(obj.op_arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitCustomWeakPointer(v, obj, HeapObject::RawField(obj.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateCustomWeakPointer_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::VisitCustomWeakPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawField(obj.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateTrustedPointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
        tag_range: TagRange,
    ) {
        ObjectVisitorForwarder::VisitTrustedPointer(
            v,
            obj,
            HeapObject::RawTrustedPointerField(obj.op_arrow(), offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn IterateCodePointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        Self::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__2dbd9::<Code, 13>(
            obj, member, v, mode,
        );
    }

    #[inline]
    pub unsafe fn IterateSelfTrustedPointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        tag_range: TagRange,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitTrustedPointerTableEntry(
            v,
            obj,
            HeapObject::RawTrustedPointerField(
                obj.op_arrow(),
                offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
                tag_range,
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer_ConcurrentMarkingVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_57fc5(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, host, TrustedObject::RawProtectedPointerField(host.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer_MainMarkingVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedPointerSlot_77a5f(v as *mut MarkingVisitorBase<MainMarkingVisitor>, host, TrustedObject::RawProtectedPointerField(host.op_arrow(), offset));
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer_ObjectVisitor(obj: Tagged_HeapObject, offset: i32, v: *mut ObjectVisitor) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        ((**(v as *const *const ObjectVisitor_vtable)).VisitProtectedPointer)(
            v,
            rt::same_bytes(host),
            rt::same_bytes(TrustedObject::RawProtectedPointerField(host.op_arrow(), offset)),
        );
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        ObjectVisitorForwarder::VisitProtectedPointer(
            v,
            host,
            TrustedObject::RawProtectedPointerField(host.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateProtectedPointer_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        RecordMigratedSlotVisitor::VisitProtectedPointer(
            v,
            host,
            TrustedObject::RawProtectedPointerField(host.op_arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn IterateJSDispatchEntry_ObjectVisitorForwarder(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(HeapObject::Relaxed_ReadField_u32(
            obj.op_arrow(),
            offset as usize,
        ));
        ObjectVisitorForwarder::VisitJSDispatchTableEntry(v, obj, handle);
    }

    #[inline]
    pub unsafe fn IterateJSDispatchEntry_RecordMigratedSlotVisitor(
        obj: Tagged_HeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(HeapObject::Relaxed_ReadField_u32(
            obj.op_arrow(),
            offset as usize,
        ));
        ObjectVisitor::VisitJSDispatchTableEntry(v as *mut ObjectVisitor, obj, handle);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumber_BodyDescriptor {
    pub _empty: u8,
}

impl HeapNumber_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<HeapNumber>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumber_BodyDescriptor {
    pub _empty: u8,
}

impl UninitializedHeapNumber_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<UninitializedHeapNumber>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedWrapper_BodyDescriptor {
    pub _empty: u8,
}

impl HashSeedWrapper_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<HashSeedWrapper>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord32RangeType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurboshaftWord32RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64RangeType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord64RangeType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurboshaftWord64RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64RangeType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftFloat64RangeType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurboshaftFloat64RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32SetType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord32SetType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        TurboshaftWord32SetType::SizeFor(TurboshaftWord32SetType::set_size(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TurboshaftWord32SetType>(obj).op_arrow(),
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64SetType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord64SetType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        TurboshaftWord64SetType::SizeFor(TurboshaftWord64SetType::set_size(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TurboshaftWord64SetType>(obj).op_arrow(),
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64SetType_BodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftFloat64SetType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        TurboshaftFloat64SetType::SizeFor(TurboshaftFloat64SetType::set_size(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TurboshaftFloat64SetType>(obj).op_arrow(),
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetType_BodyDescriptor {
    pub _empty: u8,
}

impl TurbofanBitsetType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurbofanBitsetType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeType_BodyDescriptor {
    pub _empty: u8,
}

impl TurbofanRangeType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurbofanRangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanOtherNumberConstantType_BodyDescriptor {
    pub _empty: u8,
}

impl TurbofanOtherNumberConstantType_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(p1: internal_Tagged_c3d49<Map, Tagged_HeapObject>, p2: Tagged_HeapObject) -> i32 {
        size_of::<TurbofanOtherNumberConstantType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject_BodyDescriptor {
    pub _empty: u8,
}

impl JSObject_BodyDescriptor {
    pub const kStartOffset: i32 = offset_of!(JSReceiver, properties_or_hash_) as i32;

    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_7226(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(map, obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            Self::kStartOffset,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObject_FastBodyDescriptor {
    pub _empty: u8,
}

impl JSObject_FastBodyDescriptor {
    pub const kStartOffset: i32 = offset_of!(JSReceiver, properties_or_hash_) as i32;

    #[inline]
    pub unsafe fn IterateBody_f2af(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(obj, Self::kStartOffset, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDate_BodyDescriptor {
    pub _empty: u8,
}

impl JSDate_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_499c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, offset_of!(JSDate, year_) as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            offset_of!(JSDate, year_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash_) as i32,
            offset_of!(JSDate, value_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, offset_of!(JSDate, year_) as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExp_BodyDescriptor {
    pub _empty: u8,
}

impl JSRegExp_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            ExternalPointerSlotInvalidator,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(JSRegExp, flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_2f3d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            PromotedPageRecordMigratedSlotVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, JSRegExp::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            RegExpData,
            ConcurrentMarkingVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            RegExpData,
            MainMarkingVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(map, obj, JSRegExp::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            RegExpData,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(obj, offset_of!(JSRegExp, flags_) as i32, v);
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            ScavengerCopiedObjectVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(JSRegExp, flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            ScavengerPromotedObjectVisitor,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(JSRegExp, flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            JSRegExp::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let regexp = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSRegExp>(obj);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            YoungGenerationMarkingVisitor<N>,
            { kRegExpDataTrustedPointerTag },
        >(obj, &raw mut (*regexp.op_arrow()).data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(JSRegExp, flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, JSRegExp::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpData_BodyDescriptor {
    pub _empty: u8,
}

impl RegExpData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_560_f0ff9<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(RegExpData, wrapper_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_560_02773<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(RegExpData, wrapper_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_cb35(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(RegExpData, original_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(RegExpData, escaped_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(RegExpData, original_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(RegExpData, escaped_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kRegExpDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(RegExpData, original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(RegExpData, escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(obj, offset_of!(RegExpData, wrapper_) as i32, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<RegExpData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpData_BodyDescriptor {
    pub _empty: u8,
}

impl AtomRegExpData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_582_8a831<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(AtomRegExpData, pattern_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_582_133d1<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(AtomRegExpData, pattern_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_8749(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(AtomRegExpData, base.original_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(AtomRegExpData, base.escaped_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(AtomRegExpData, base.wrapper_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(AtomRegExpData, pattern_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, pattern_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(AtomRegExpData, base.wrapper_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(AtomRegExpData, pattern_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset_of!(AtomRegExpData, pattern_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kRegExpDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(AtomRegExpData, pattern_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(AtomRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(AtomRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(AtomRegExpData, pattern_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<AtomRegExpData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData_BodyDescriptor {
    pub _empty: u8,
}

impl IrRegExpData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_601_dd6e3<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            ObjectVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            ObjectVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_601_bbe0d<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            YoungGenerationMarkingVisitor<N>,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            YoungGenerationMarkingVisitor<N>,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_25da(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(IrRegExpData, base.original_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(IrRegExpData, base.escaped_source_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(IrRegExpData, base.wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            PromotedPageRecordMigratedSlotVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            PromotedPageRecordMigratedSlotVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            ConcurrentMarkingVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            ConcurrentMarkingVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(IrRegExpData, base.wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            MainMarkingVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            MainMarkingVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kRegExpDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kRegExpDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCodePointer_ObjectVisitorForwarder(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .latin1_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
        BodyDescriptorBase::IterateCodePointer_ObjectVisitorForwarder(
            obj,
            &raw mut (*TrustedCast_Tagged_HeapObject::<IrRegExpData>(obj, SourceLocation::CurrentIfDebug()).op_arrow())
                .uc16_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, base.original_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, base.escaped_source_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, base.wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(IrRegExpData, capture_name_map_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<IrRegExpData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpDataWrapper_BodyDescriptor {
    pub _empty: u8,
}

impl RegExpDataWrapper_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_626_20c57<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            RegExpData,
            ObjectVisitor,
            { kRegExpDataTrustedPointerTag },
        >(
            obj,
            &raw mut (*internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<RegExpDataWrapper>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow())
            .data_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_626_cb5fb<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            RegExpData,
            ObjectVisitor,
            { kRegExpDataTrustedPointerTag },
        >(
            obj,
            &raw mut (*internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<RegExpDataWrapper>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow())
            .data_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            RegExpData,
            { kRegExpDataTrustedPointerTag },
        >(
            obj,
            &raw mut (*internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<RegExpDataWrapper>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow())
            .data_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<RegExpDataWrapper>() as i32
    }
}

/// ScopeInfo's GC-visible tagged region starts at kFirstTaggedSlotOffset
/// (after the non-tagged flags + optional padding header) and runs to
/// the end of the variable-length tail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfo_BodyDescriptor {
    pub _empty: u8,
}

impl ScopeInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        ScopeInfo::AllocatedSize(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ScopeInfo>(raw_object).op_arrow())
    }
}

/// FeedbackVector has three strong header slots (shared_function_info_,
/// closure_feedback_cell_array_, parent_feedback_cell_) followed by a
/// variable-length maybe-weak tail of feedback slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVector_BodyDescriptor {
    pub _empty: u8,
}

impl FeedbackVector_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_6639(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_35ff(obj, FeedbackVector::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ConcurrentMarkingVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_MainMarkingVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_SharedHeapObjectVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ObjectVisitorForwarder(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_RecordMigratedSlotVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(
            obj,
            FeedbackVector::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(FeedbackVector, shared_function_info_) as i32,
            FeedbackVector::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers::<N>(obj, FeedbackVector::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        FeedbackVector::SizeFor(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FeedbackVector>(obj).op_arrow(),
        )) as i32)
    }
}

/// DescriptorArray has a strong enum_cache_ header slot followed by a
/// variable-length tail of (key, details, value) triples. Within each entry
/// key and details are always strong; only the value slot may hold a weak
/// reference to a Map.
/// Note: the marking visitor (see MarkingVisitorBase::VisitDescriptorArray)
/// bypasses this BodyDescriptor's IterateBody for incremental marking; this
/// descriptor is still used by other paths (size queries, non-incremental
/// visitors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray_BodyDescriptor {
    pub _empty: u8,
}

impl DescriptorArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
                ExternalPointerSlotInvalidator,
            >(obj, entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset), v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ff16(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(DescriptorArray, enum_cache_) as i32, v);
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_ed6d(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::IterateMaybeWeakPointer_104b(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::IterateMaybeWeakPointer_SharedHeapObjectVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::IterateMaybeWeakPointer_ObjectVisitorForwarder(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::IterateMaybeWeakPointer_RecordMigratedSlotVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
                ScavengerCopiedObjectVisitor,
            >(obj, entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset), v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
                ScavengerPromotedObjectVisitor,
            >(obj, entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset), v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(DescriptorArray, enum_cache_) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::OffsetOfDescriptorAt(i);
            BodyDescriptorBase::IteratePointers::<N>(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryKeyOffset),
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
            BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_4f8cf::<N>(
                obj,
                entry_offset.wrapping_add(DescriptorArray::kEntryValueOffset),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        DescriptorArray::SizeFor(DescriptorArray::number_of_all_descriptors(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DescriptorArray>(obj).op_arrow(),
        ) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCell_BodyDescriptor {
    pub _empty: u8,
}

impl WeakCell_BodyDescriptor {
    pub const kTargetOffset: i32 = offset_of!(WeakCell, target_) as i32;

    pub const kUnregisterTokenOffset: i32 = offset_of!(WeakCell, unregister_token_) as i32;

    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateCustomWeakPointer::<ExternalPointerSlotInvalidator>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<ExternalPointerSlotInvalidator>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_235c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(obj, size_of::<HeapObject>() as i32, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
        BodyDescriptorBase::IteratePointers_ed6d(obj, Self::kUnregisterTokenOffset + kTaggedSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ConcurrentMarkingVisitor>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<ConcurrentMarkingVisitor>(obj, Self::kUnregisterTokenOffset, v);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MainMarkingVisitor>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<MainMarkingVisitor>(obj, Self::kUnregisterTokenOffset, v);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_ObjectVisitorForwarder(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer_ObjectVisitorForwarder(obj, Self::kUnregisterTokenOffset, v);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_RecordMigratedSlotVisitor(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer_RecordMigratedSlotVisitor(obj, Self::kUnregisterTokenOffset, v);
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerCopiedObjectVisitor>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            Self::kTargetOffset,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerPromotedObjectVisitor>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            Self::kUnregisterTokenOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(obj, size_of::<HeapObject>() as i32, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<YoungGenerationMarkingVisitor<N>>(obj, Self::kTargetOffset, v);
        BodyDescriptorBase::IterateCustomWeakPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            Self::kUnregisterTokenOffset,
            v,
        );
        BodyDescriptorBase::IteratePointers::<N>(obj, Self::kUnregisterTokenOffset + kTaggedSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRef_BodyDescriptor {
    pub _empty: u8,
}

impl JSWeakRef_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateCustomWeakPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_e286(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ConcurrentMarkingVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MainMarkingVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash_) as i32,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(JSWeakRef, target_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(
            map,
            obj,
            (offset_of!(JSWeakRef, target_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxy_BodyDescriptor {
    pub _empty: u8,
}

impl JSProxy_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_17a4(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // Iterate properties_or_hash_, target_, handler_; skip non-tagged flags_.
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            offset_of!(JSProxy, flags_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<JSProxy>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistry_BodyDescriptor {
    pub _empty: u8,
}

impl JSFinalizationRegistry_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateCustomWeakPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_b414(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ConcurrentMarkingVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MainMarkingVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash_) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty_) + kTaggedSize as usize) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSite_BodyDescriptor {
    pub _empty: u8,
}

impl AllocationSite_BodyDescriptor {
    pub const kStartOffset: i32 = size_of::<HeapObject>() as i32;

    pub const kEndOffset: i32 = (offset_of!(AllocationSite, dependent_code_) + kTaggedSize as usize) as i32;

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, Self::kStartOffset, Self::kEndOffset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, Self::kStartOffset, Self::kEndOffset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, Self::kStartOffset, Self::kEndOffset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, Self::kStartOffset, Self::kEndOffset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, Self::kStartOffset, Self::kEndOffset, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<AllocationSite>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunction_BodyDescriptor {
    pub _empty: u8,
}

impl JSFunction_BodyDescriptor {
    pub const kStartOffset: i32 = JSObject_BodyDescriptor::kStartOffset;

    pub const kDispatchHandleOffset: i32 = offset_of!(JSFunction, dispatch_handle_) as i32;

    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ExternalPointerSlotInvalidator,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ca22(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_ed6d(obj, Self::kStartOffset, Self::kDispatchHandleOffset, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<ConcurrentMarkingVisitor>(
            obj,
            Self::kDispatchHandleOffset,
            v,
        );
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, Self::kStartOffset, Self::kDispatchHandleOffset, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<MainMarkingVisitor>(
            obj,
            Self::kDispatchHandleOffset,
            v,
        );
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::IterateJSDispatchEntry_ObjectVisitorForwarder(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::IterateJSDispatchEntry_RecordMigratedSlotVisitor(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ScavengerCopiedObjectVisitor,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            Self::kStartOffset,
            Self::kDispatchHandleOffset,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ScavengerPromotedObjectVisitor,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::IteratePointers::<N>(obj, Self::kStartOffset, Self::kDispatchHandleOffset, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, Self::kDispatchHandleOffset, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(
            map,
            obj,
            Self::kDispatchHandleOffset + kTaggedSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBuffer_BodyDescriptor {
    pub _empty: u8,
}

impl JSArrayBuffer_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn IterateBody_9899(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_38ae(
            map,
            obj,
            object_size,
            v,
        );
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_35ff(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_PromotedPageRecordMigratedSlotVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ConcurrentMarkingVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ConcurrentMarkingVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_MainMarkingVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_MainMarkingVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_MainMarkingVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_SharedHeapObjectVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_SharedHeapObjectVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ObjectVisitorForwarder(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ObjectVisitorForwarder_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_RecordMigratedSlotVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_RecordMigratedSlotVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(JSArrayBuffer, extension_) as i32, TagRange::new(kArrayBufferExtensionTag)));
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerCopiedObjectVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(JSArrayBuffer, extension_) as i32, TagRange::new(kArrayBufferExtensionTag)));
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerPromotedObjectVisitor_ptr::<{ JSArrayBuffer::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader::<N>(
            map,
            obj,
            object_size,
            v,
        );
        // Only weak field is views_or_detach_key_.
        BodyDescriptorBase::IterateMaybeWeakPointers::<N>(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key_) + kTaggedSize as usize) as i32,
            v,
        );
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(JSArrayBuffer, extension_) as i32,
                TagRange::new(kArrayBufferExtensionTag),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail::<
            N,
            { JSArrayBuffer::kHeaderSize },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferView_BodyDescriptor {
    pub _empty: u8,
}

impl JSArrayBufferView_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
    }

    #[inline]
    pub unsafe fn IterateBody_6699(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_38ae(
            map,
            obj,
            object_size,
            v,
        );
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ConcurrentMarkingVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_MainMarkingVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_SharedHeapObjectVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ObjectVisitorForwarder(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_RecordMigratedSlotVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithEmbedderSlotsHeader::<N>(
            map,
            obj,
            object_size,
            v,
        );
        // buffer_ is the single strong tagged field.
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSArrayBufferView, buffer_) as i32,
            (offset_of!(JSArrayBufferView, buffer_) + kTaggedSize as usize) as i32,
            v,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArray_BodyDescriptor {
    pub _empty: u8,
}

impl JSTypedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn IterateBody_1d66(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_6699(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_PromotedPageRecordMigratedSlotVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ConcurrentMarkingVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ConcurrentMarkingVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_MainMarkingVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_MainMarkingVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_SharedHeapObjectVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_SharedHeapObjectVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ObjectVisitorForwarder(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ObjectVisitorForwarder_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_RecordMigratedSlotVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_RecordMigratedSlotVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerCopiedObjectVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerPromotedObjectVisitor_ptr::<{ JSTypedArray::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody::<N>(map, obj, object_size, v);
        // JSTypedArray: base_pointer_ is the only tagged field (raw_length_ and
        // external_pointer_ are raw).
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSTypedArray, base_pointer_) as i32,
            (offset_of!(JSTypedArray, base_pointer_) + kTaggedSize as usize) as i32,
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail::<
            N,
            { JSTypedArray::kHeaderSize },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewOrRabGsabDataView_BodyDescriptor {
    pub _empty: u8,
}

impl JSDataViewOrRabGsabDataView_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ExternalPointerSlotInvalidator(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn IterateBody_66c1(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_6699(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_PromotedPageRecordMigratedSlotVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ConcurrentMarkingVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ConcurrentMarkingVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_MainMarkingVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_MainMarkingVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_SharedHeapObjectVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_SharedHeapObjectVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ObjectVisitorForwarder(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ObjectVisitorForwarder_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_RecordMigratedSlotVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_RecordMigratedSlotVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ScavengerCopiedObjectVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerCopiedObjectVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody_ScavengerPromotedObjectVisitor(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail_ScavengerPromotedObjectVisitor_ptr::<{ JSDataViewOrRabGsabDataView::kHeaderSize }>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferView_BodyDescriptor::IterateBody::<N>(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer_ is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::IterateJSAPIObjectWithoutEmbedderSlotsTail::<
            N,
            { JSDataViewOrRabGsabDataView::kHeaderSize },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObject_BodyDescriptor {
    pub _empty: u8,
}

impl JSExternalObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_b32a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange));
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            JSObject::kHeaderSize,
            v,
        );
        let external = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<JSExternalObject>(obj);
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*external.op_arrow()).value_, kExternalObjectValueTagRange),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foreign_BodyDescriptor {
    pub _empty: u8,
}

impl Foreign_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_941_bd173<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        MarkingVisitorBase::<ObjectVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_941_51d73<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let foreign = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Foreign>(obj);
        let tag_range: TagRange = if HeapLayout::InWritableSharedSpace(obj) {
            kAnySharedManagedExternalPointerTagRange
        } else {
            kAnyForeignExternalPointerTagRange
        };
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, ExternalPointerSlot::new_T(&raw mut (*foreign.op_arrow()).foreign_address_, tag_range));
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<Foreign>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBase_BodyDescriptor {
    pub _empty: u8,
}

impl CppGCManagedBase_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        ExternalPointerSlotInvalidator::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_960_a4965<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        crate::src::objects::visitors::ObjectVisitor::VisitCppHeapPointer(
            v as *mut crate::src::objects::visitors::ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_960_80465<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        MarkingVisitorBase::<ObjectVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_960_3d863<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        ObjectVisitorForwarder::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let managed = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CppGCManagedBase>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*managed.op_arrow()).cpp_gc_wrapper_),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        CppGCManagedBase::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl_BodyDescriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl SmallOrderedHashTableImpl_BodyDescriptor<SmallOrderedHashMap> {
    #[inline]
    pub unsafe fn IterateBody_5b3a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ConcurrentMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark_22add(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_MainMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis_e1554(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_SharedHeapObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje_342e3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ObjectVisitorForwarder_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF_e41d4(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_RecordMigratedSlotVisitor_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated_110f3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerCopiedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie_ae1e9(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerPromotedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo_331f0(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_SizeOf_Tagged_Map_Tagged_HeapObject_5c609(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
    ) -> i32 {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::SizeFor::<
            { SmallOrderedHashMap::kPrefixSize },
            { SmallOrderedHashMap::kEntrySize },
        >(SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_Capacity_const_62cd9(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
        ))
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_976_712b5<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashMap>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::DataTableStartOffset::<
            { SmallOrderedHashMap::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetBucketsStartOffset_const_7b342(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        BodyDescriptorBase::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }
}

impl SmallOrderedHashTableImpl_BodyDescriptor<SmallOrderedHashSet> {
    #[inline]
    pub unsafe fn IterateBody_1834(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ConcurrentMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark_db60a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_MainMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis_6d90a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_SharedHeapObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje_a1aea(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ObjectVisitorForwarder_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF_65c24(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_RecordMigratedSlotVisitor_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated_96f6d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerCopiedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie_c31b3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerPromotedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo_7ebd3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_SizeOf_Tagged_Map_Tagged_HeapObject_dbe87(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
    ) -> i32 {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::SizeFor::<
            { SmallOrderedHashSet::kPrefixSize },
            { SmallOrderedHashSet::kEntrySize },
        >(SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_Capacity_const_5a193(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
        ))
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_976_6a227<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedHashSet>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::DataTableStartOffset::<
            { SmallOrderedHashSet::kPrefixSize },
        >();
        let end_offset = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_GetBucketsStartOffset_const_0dc3c(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        BodyDescriptorBase::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }
}

impl SmallOrderedHashTableImpl_BodyDescriptor<SmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn IterateBody_07d6(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ConcurrentMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark_a1dcf(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_MainMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis_d1cbb(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_SharedHeapObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje_1c639(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ObjectVisitorForwarder_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF_fc78c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_RecordMigratedSlotVisitor_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated_09814(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerCopiedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie_bef29(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerPromotedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo_d1c73(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn internal_SizeOf_Tagged_Map_Tagged_HeapObject_4225b(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
    ) -> i32 {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::SizeFor::<
            { SmallOrderedNameDictionary::kPrefixSize },
            { SmallOrderedNameDictionary::kEntrySize },
        >(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_Capacity_const_55fd3(
            table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
        ))
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_976_137d1<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let table = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let start_offset = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::DataTableStartOffset::<
            { SmallOrderedNameDictionary::kPrefixSize },
        >();
        let end_offset =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_GetBucketsStartOffset_const_f2121(
                table.op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        BodyDescriptorBase::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_BodyDescriptor {
    pub _empty: u8,
}

impl SwissNameDictionary_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_a40b(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        let start_offset = SwissNameDictionary::MetaTablePointerOffset() as i32;
        let end_offset =
            SwissNameDictionary::DataTableEndOffset(SwissNameDictionary::Capacity(table.op_arrow())) as i32;
        BodyDescriptorBase::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SwissNameDictionary>(obj);
        SwissNameDictionary::SizeFor(SwissNameDictionary::Capacity(table.op_arrow())) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArray_BodyDescriptor {
    pub _empty: u8,
}

impl ByteArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        PrimitiveArrayBase_ByteArray_u8::internal_AllocatedSize_const_5c2e7(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ByteArray>(obj).op_arrow()
                as *const PrimitiveArrayBase_ByteArray_u8,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArray_BodyDescriptor {
    pub _empty: u8,
}

impl TrustedByteArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        PrimitiveArrayBase_TrustedByteArray_4388::internal_AllocatedSize_const_ccfa3(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedByteArray>(obj).op_arrow()
                as *const PrimitiveArrayBase_TrustedByteArray_4388,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArray_BodyDescriptor {
    pub _empty: u8,
}

impl BytecodeArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ExternalPointerSlotInvalidator,
        >(obj, TagRange::new(kBytecodeArrayTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(BytecodeArray, wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kBytecodeArrayTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(obj, offset_of!(BytecodeArray, wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kBytecodeArrayTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(BytecodeArray, wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kBytecodeArrayTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset_of!(BytecodeArray, wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kBytecodeArrayTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(BytecodeArray, wrapper_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(BytecodeArray, wrapper_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(BytecodeArray, source_position_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(BytecodeArray, handler_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(BytecodeArray, constant_pool_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) -> i32 {
        BytecodeArray::SizeFor(BytecodeArray::length_AcquireLoadTag(obj.op_arrow(), kAcquireLoad))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWrapper_BodyDescriptor {
    pub _empty: u8,
}

impl BytecodeWrapper_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1045_3f3e5<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<BytecodeWrapper>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            BytecodeArray,
            ObjectVisitor,
            { kBytecodeArrayTrustedPointerTag },
        >(obj, &raw mut (*wrapper.op_arrow()).bytecode_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1045_94ed9<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<BytecodeWrapper>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            BytecodeArray,
            ObjectVisitor,
            { kBytecodeArrayTrustedPointerTag },
        >(obj, &raw mut (*wrapper.op_arrow()).bytecode_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<BytecodeWrapper>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            BytecodeArray,
            { kBytecodeArrayTrustedPointerTag },
        >(obj, &raw mut (*wrapper.op_arrow()).bytecode_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<BytecodeWrapper>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigInt_BodyDescriptor {
    pub _empty: u8,
}

impl BigInt_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        BigInt::SizeFor(BigIntBase::length_AcquireLoadTag(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<BigInt>(obj).op_arrow() as *const BigIntBase,
            kAcquireLoad,
        )) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArray_BodyDescriptor {
    pub _empty: u8,
}

impl FixedDoubleArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        PrimitiveArrayBase_FixedDoubleArray_f64::internal_AllocatedSize_const_b3943(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedDoubleArray>(obj).op_arrow()
                as *const PrimitiveArrayBase_FixedDoubleArray_f64,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadata_BodyDescriptor {
    pub _empty: u8,
}

impl FeedbackMetadata_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        FeedbackMetadata::AllocatedSize(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FeedbackMetadata>(obj).op_arrow(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseData_BodyDescriptor {
    pub _empty: u8,
}

impl PreparseData_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_a16c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_ed6d(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        let start_offset = PreparseData::children_start_offset(data.op_arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.op_arrow()).wrapping_mul(kTaggedSize));
        BodyDescriptorBase::IteratePointers::<N>(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<PreparseData>(obj);
        PreparseData::SizeFor(
            PreparseData::data_length(data.op_arrow()),
            PreparseData::children_length(data.op_arrow()),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterData_BodyDescriptor {
    pub _empty: u8,
}

impl InterpreterData_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kInterpreterDataTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(InterpreterData, bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kInterpreterDataTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(InterpreterData, bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kInterpreterDataTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(InterpreterData, bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kInterpreterDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(InterpreterData, bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(InterpreterData, bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        size_of::<InterpreterData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseData_BodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithoutPreparseData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1115_8346b<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1115_a2cbd<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_7672(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kUncompiledDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        size_of::<UncompiledDataWithoutPreparseData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseData_BodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithPreparseData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1131_d0667<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1131_f94e9<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_f65a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kUncompiledDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        size_of::<UncompiledDataWithPreparseData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataWithJob_BodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithoutPreparseDataWithJob_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1149_d44b5<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1149_55457<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_41a9(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kUncompiledDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataAndJob_BodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithPreparseDataAndJob_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1166_8575b<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1166_723a1<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_2fd8(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kUncompiledDataTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kUncompiledDataTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        size_of::<UncompiledDataWithPreparseDataAndJob>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfo_BodyDescriptor {
    pub _empty: u8,
}

impl SharedFunctionInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ExternalPointerSlotInvalidator,
        >(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            v,
            trusted_pointer_mode::kCustom,
            SharedFunctionInfo::kTrustedDataTrustedPointerRange,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            ConcurrentMarkingVisitor,
        >(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            v,
            trusted_pointer_mode::kCustom,
            SharedFunctionInfo::kTrustedDataTrustedPointerRange,
        );
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            SharedFunctionInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            MainMarkingVisitor,
        >(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            v,
            trusted_pointer_mode::kCustom,
            SharedFunctionInfo::kTrustedDataTrustedPointerRange,
        );
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            SharedFunctionInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            v,
            trusted_pointer_mode::kCustom,
            SharedFunctionInfo::kTrustedDataTrustedPointerRange,
        );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            SharedFunctionInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateTrustedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            v,
            trusted_pointer_mode::kCustom,
            SharedFunctionInfo::kTrustedDataTrustedPointerRange,
        );
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            SharedFunctionInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            SharedFunctionInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        SharedFunctionInfo::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfo_BodyDescriptor {
    pub _empty: u8,
}

impl DebugInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ExternalPointerSlotInvalidator,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_c785(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kDebugInfoTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ScavengerCopiedObjectVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ScavengerPromotedObjectVisitor,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kDebugInfoTrustedPointerTag), v);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(DebugInfo, shared_) as i32,
            (offset_of!(DebugInfo, coverage_info_) + kTaggedSize as usize) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(obj.op_arrow(), map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfo_BodyDescriptor {
    pub _empty: u8,
}

impl PrototypeInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_bb5b(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(obj, size_of::<HeapObject>() as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, size_of::<HeapObject>() as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, size_of::<HeapObject>() as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(obj, size_of::<HeapObject>() as i32, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(obj.op_arrow(), map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakCollection_BodyDescriptorImpl {
    pub _empty: u8,
}

impl JSWeakCollection_BodyDescriptorImpl {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_bbd4(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash_) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hole_BodyDescriptor {
    pub _empty: u8,
}

impl Hole_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<Hole>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeInfo_BodyDescriptor {
    pub _empty: u8,
}

impl WasmTypeInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_13eb(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length_) as i32,
            Self::SizeOf(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmTypeInfo::AllocatedSize(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmTypeInfo>(
                object,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRef_BodyDescriptor {
    pub _empty: u8,
}

impl WasmFuncRef_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1271_b9175<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let func_ref = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmFuncRef>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_9b5cf::<
            WasmInternalFunction,
            ObjectVisitor,
            3,
        >(obj, &raw mut (*func_ref.op_arrow()).trusted_internal_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1271_ba0e7<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let func_ref = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmFuncRef>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_c58ef::<
            WasmInternalFunction,
            ObjectVisitor,
            3,
        >(obj, &raw mut (*func_ref.op_arrow()).trusted_internal_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let func_ref = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmFuncRef>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__2dbd9::<
            WasmInternalFunction,
            3,
        >(obj, &raw mut (*func_ref.op_arrow()).trusted_internal_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmFuncRef::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmResumeData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmResumeData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1286_deb61<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmSuspenderObject,
            ObjectVisitor,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1286_bc1e3<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmSuspenderObject,
            YoungGenerationMarkingVisitor<N>,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_b6b7(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmResumeData, on_resume_) as i32, v);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmSuspenderObject,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmSuspenderObject,
            ConcurrentMarkingVisitor,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmResumeData, on_resume_) as i32, v);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmSuspenderObject,
            MainMarkingVisitor,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmSuspenderObject,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmResumeData>(obj);
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmSuspenderObject,
            { kWasmSuspenderTrustedPointerTag },
        >(obj, &raw mut (*data.op_arrow()).trusted_suspender_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmResumeData, on_resume_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmResumeData::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmStackObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(WasmStackObject, stack_) as i32,
                TagRange::new(kWasmStackMemoryTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1302_73c31<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        MarkingVisitorBase::<ObjectVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(WasmStackObject, stack_) as i32,
                TagRange::new(kWasmStackMemoryTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1302_2559f<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(WasmStackObject, stack_) as i32,
                TagRange::new(kWasmStackMemoryTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(WasmStackObject, stack_) as i32,
                TagRange::new(kWasmStackMemoryTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(WasmStackObject, stack_) as i32,
                TagRange::new(kWasmStackMemoryTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(WasmStackObject, stack_) as i32, TagRange::new(kWasmStackMemoryTag)));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(WasmStackObject, stack_) as i32, TagRange::new(kWasmStackMemoryTag)));
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmStackObject::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspendingObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmSuspendingObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_6d7c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmSuspendingObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmSuspendingObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            WasmSuspendingObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmSuspendingObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInstanceObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmInstanceObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_b157(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmInstanceObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            ConcurrentMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            MainMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmTrustedInstanceData,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerCopiedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerPromotedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmInstanceObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let instance = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmInstanceObject>(obj);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            YoungGenerationMarkingVisitor<N>,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*instance.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(WasmInstanceObject, module_object_) as i32,
            WasmInstanceObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmInstanceObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTagObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmTagObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_58ab(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmTagObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            ConcurrentMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            MainMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmTrustedInstanceData,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerCopiedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerPromotedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmTagObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let tag_object = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTagObject>(obj);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
            offset_of!(WasmTagObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            YoungGenerationMarkingVisitor<N>,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*tag_object.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmTagObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmImportData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1390_a9529<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmImportData, callable_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1390_0be63<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmImportData, callable_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_f7e3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmImportData, native_context_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmImportData, callable_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmImportData, wrapper_budget_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmImportData, callable_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmImportData, callable_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmImportData, callable_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(WasmImportData, callable_) as i32, v);
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmImportData, native_context_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmImportData, callable_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmImportData, wrapper_budget_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<WasmImportData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunction_BodyDescriptor {
    pub _empty: u8,
}

impl WasmInternalFunction_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1409_c7dbd<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1409_fb6ff<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_438f(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmInternalFunction, external_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmInternalFunction, function_index_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kWasmInternalFunctionTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kWasmInternalFunctionTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmInternalFunction, external_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmInternalFunction, function_index_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<WasmInternalFunction>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmFunctionData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_89173<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_1b0b9<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_fa38(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmFunctionData, func_ref_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmFunctionData, js_promise_flags_) as i32, v);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmFunctionData, func_ref_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, kWasmFunctionDataTrustedPointerTagRange, v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            kWasmFunctionDataTrustedPointerTagRange,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmFunctionData, func_ref_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags_) as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmFunctionData, protected_internal_) as i32,
            v,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunctionData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmExportedFunctionData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1444_77e91<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_89173::<
            ObjectVisitor,
        >(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            ObjectVisitor,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1444_3e17b<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmFunctionData_BodyDescriptor::internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_1b0b9::<N>(
            map,
            obj,
            object_size,
            v,
        );
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_1a7e(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_fa38(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmExportedFunctionData, function_index_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmExportedFunctionData, packed_args_size_) as i32, v);
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_ConcurrentMarkingVisitor(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            ConcurrentMarkingVisitor,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_MainMarkingVisitor(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            MainMarkingVisitor,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_SharedHeapObjectVisitor(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, &raw mut (*data.op_arrow()).c_wrapper_code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_ObjectVisitorForwarder(map, obj, object_size, v);
        let data = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmExportedFunctionData>(obj);
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
        BodyDescriptorBase::IterateCodePointer_ObjectVisitorForwarder(
            obj,
            &raw mut (*data.op_arrow()).c_wrapper_code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_RecordMigratedSlotVisitor(map, obj, object_size, v);
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, function_index_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<WasmExportedFunctionData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunctionData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmCapiFunctionData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1467_e3bff<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_89173::<
            ObjectVisitor,
        >(map, obj, object_size, v);
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1467_5ae27<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmFunctionData_BodyDescriptor::internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1426_1b0b9::<N>(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_6699(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_fa38(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmCapiFunctionData, embedder_data_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_ConcurrentMarkingVisitor(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_MainMarkingVisitor(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_SharedHeapObjectVisitor(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_ObjectVisitorForwarder(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmFunctionData_BodyDescriptor::IterateBody_RecordMigratedSlotVisitor(map, obj, object_size, v);
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<WasmCapiFunctionData>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspenderObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmSuspenderObject_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1481_01f05<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1481_35da1<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_d9fe(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmSuspenderObject, promise_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmSuspenderObject, resume_) as i32, v);
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(WasmSuspenderObject, reject_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmSuspenderObject, promise_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmSuspenderObject, resume_) as i32, v);
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(WasmSuspenderObject, reject_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kWasmSuspenderTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kWasmSuspenderTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmSuspenderObject, parent_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmSuspenderObject, promise_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmSuspenderObject, resume_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmSuspenderObject, reject_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<WasmSuspenderObject>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrustedInstanceData_BodyDescriptor {
    pub _empty: u8,
}

impl WasmTrustedInstanceData_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1499_f1f89<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
                obj,
                offset as i32,
                v,
            );
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1499_2e2b5<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_da76(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_d4f5(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
                obj,
                offset as i32,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag = if shared {
            kSharedWasmTrustedInstanceDataTrustedPointerTag
        } else {
            kWasmTrustedInstanceDataTrustedPointerTag
        };
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(obj, TagRange::new(tag), v);
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 13>::begin_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 13>::end_const(WasmTrustedInstanceData_kTaggedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(obj, offset as i32, v);
        }
        for offset in rt::values(
            __Cr_array_b7f31::<u16, 8>::begin_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
            __Cr_array_b7f31::<u16, 8>::end_const(WasmTrustedInstanceData_kProtectedFieldOffsets.p()).__i_,
        ) {
            BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmTrustedInstanceData::kSize as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmTableObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            ExternalPointerSlotInvalidator,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_c0e0(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmTableObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmDispatchTable,
            ConcurrentMarkingVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            ConcurrentMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmDispatchTable,
            MainMarkingVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            MainMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmDispatchTable,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmTrustedInstanceData,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            ScavengerCopiedObjectVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerCopiedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            ScavengerPromotedObjectVisitor,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerPromotedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmTableObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTableObject>(obj);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmTableObject, trusted_dispatch_table_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmDispatchTable,
            YoungGenerationMarkingVisitor<N>,
            { kWasmDispatchTableTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_dispatch_table_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            YoungGenerationMarkingVisitor<N>,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*table.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmTableObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmGlobalObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_e460(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            PromotedPageRecordMigratedSlotVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmGlobalObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            ConcurrentMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_7231f::<
            WasmTrustedInstanceData,
            MainMarkingVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            MarkCompactCollector_SharedHeapObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_ObjectVisitorForwarder_ptr__5fcf9::<
            WasmTrustedInstanceData,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerCopiedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            ScavengerPromotedObjectVisitor,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmGlobalObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let global = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmGlobalObject>(obj);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmGlobalObject, trusted_data_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_T_T_TrustedPointerMode_296_39b3d::<
            WasmTrustedInstanceData,
            YoungGenerationMarkingVisitor<N>,
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(obj, &raw mut (*global.op_arrow()).trusted_data_, v, trusted_pointer_mode::kStrong);
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(WasmGlobalObject, buffer_) as i32,
            WasmGlobalObject::kHeaderSize,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmGlobalObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTable_BodyDescriptor {
    pub _empty: u8,
}

impl WasmDispatchTable_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag =
            if shared { kSharedWasmDispatchTableTrustedPointerTag } else { kWasmDispatchTableTrustedPointerTag };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ObjectVisitor,
        >(obj, TagRange::new(tag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            WasmDispatchTable::kProtectedOffheapDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            WasmDispatchTable::kProtectedUsesOffset as i32,
            v,
        );
        let length = WasmDispatchTable::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTable>(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
                obj,
                WasmDispatchTable::OffsetOf(i).wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag =
            if shared { kSharedWasmDispatchTableTrustedPointerTag } else { kWasmDispatchTableTrustedPointerTag };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(tag), v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            WasmDispatchTable::kProtectedOffheapDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            WasmDispatchTable::kProtectedUsesOffset as i32,
            v,
        );
        let length = WasmDispatchTable::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTable>(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
                obj,
                WasmDispatchTable::OffsetOf(i).wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag =
            if shared { kSharedWasmDispatchTableTrustedPointerTag } else { kWasmDispatchTableTrustedPointerTag };
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(tag), v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            WasmDispatchTable::kProtectedOffheapDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            WasmDispatchTable::kProtectedUsesOffset as i32,
            v,
        );
        let length = WasmDispatchTable::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTable>(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
                obj,
                WasmDispatchTable::OffsetOf(i).wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let shared = HeapLayout::InAnySharedSpace(obj);
        let tag: TrustedPointerTag =
            if shared { kSharedWasmDispatchTableTrustedPointerTag } else { kWasmDispatchTableTrustedPointerTag };
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(obj, TagRange::new(tag), v);
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            WasmDispatchTable::kProtectedOffheapDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            WasmDispatchTable::kProtectedUsesOffset as i32,
            v,
        );
        let length = WasmDispatchTable::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTable>(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
                obj,
                WasmDispatchTable::OffsetOf(i).wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            WasmDispatchTable::kProtectedOffheapDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            WasmDispatchTable::kProtectedUsesOffset as i32,
            v,
        );
        let length = WasmDispatchTable::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTable>(obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
                obj,
                WasmDispatchTable::OffsetOf(i).wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn SizeOf(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    ) -> i32 {
        let capacity = WasmDispatchTable::capacity(object.op_arrow());
        WasmDispatchTable::SizeFor(capacity)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableForImports_BodyDescriptor {
    pub _empty: u8,
}

impl WasmDispatchTableForImports_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            WasmDispatchTableForImports::kProtectedOffheapDataOffset as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTableForImports>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
                obj,
                WasmDispatchTableForImports::OffsetOf(i)
                    .wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            WasmDispatchTableForImports::kProtectedOffheapDataOffset as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTableForImports>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
                obj,
                WasmDispatchTableForImports::OffsetOf(i)
                    .wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            WasmDispatchTableForImports::kProtectedOffheapDataOffset as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTableForImports>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
                obj,
                WasmDispatchTableForImports::OffsetOf(i)
                    .wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            WasmDispatchTableForImports::kProtectedOffheapDataOffset as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTableForImports>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
                obj,
                WasmDispatchTableForImports::OffsetOf(i)
                    .wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            WasmDispatchTableForImports::kProtectedOffheapDataOffset as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_AcquireLoadTag(
            TrustedCast_Tagged_HeapObject::<WasmDispatchTableForImports>(obj, SourceLocation::CurrentIfDebug())
                .op_arrow(),
            kAcquireLoad,
        );
        for i in 0..length {
            BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
                obj,
                WasmDispatchTableForImports::OffsetOf(i)
                    .wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn SizeOf(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject>,
    ) -> i32 {
        let length = WasmDispatchTableForImports::length(object.op_arrow());
        WasmDispatchTableForImports::SizeFor(length)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArray_BodyDescriptor {
    pub _empty: u8,
}

impl WasmArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {}
    }

    #[inline]
    pub unsafe fn IterateBody_8587(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_ed6d(obj, WasmArray::HeaderSize_Tagged_Map(map), object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            WasmArray::HeaderSize_Tagged_Map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        if !WasmArray::GcSafeElementType(map).base.is_ref() {
            return;
        }
        BodyDescriptorBase::IteratePointers::<N>(obj, WasmArray::HeaderSize_Tagged_Map(map), object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmArray::SizeFor(
            map,
            WasmArray::length(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmArray>(object).op_arrow())
                as i32,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStruct_BodyDescriptor {
    pub _empty: u8,
}

impl WasmStruct_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1623_b9cdb<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            crate::src::objects::visitors::ObjectVisitor::VisitPointer(
                v as *mut crate::src::objects::visitors::ObjectVisitor,
                wasm_struct.base,
                WasmStruct::RawField(wasm_struct.op_arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                crate::src::objects::visitors::ObjectVisitor::VisitPointer(
                    v as *mut crate::src::objects::visitors::ObjectVisitor,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1623_78415<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            YoungGenerationMarkingVisitor::<N>::VisitPointer(
                v,
                wasm_struct.base,
                WasmStruct::RawField(wasm_struct.op_arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                YoungGenerationMarkingVisitor::<N>::VisitPointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_6168(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            PromotedPageRecordMigratedSlotVisitor::VisitPointer(
                v,
                wasm_struct.base,
                WasmStruct::RawField(wasm_struct.op_arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                PromotedPageRecordMigratedSlotVisitor::VisitPointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, wasm_struct.base, WasmStruct::RawField(wasm_struct.op_arrow(), 0));
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, wasm_struct.base, WasmStruct::RawField(wasm_struct.op_arrow(), offset));
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(v as *mut MarkingVisitorBase<MainMarkingVisitor>, wasm_struct.base, WasmStruct::RawField(wasm_struct.op_arrow(), 0));
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(v as *mut MarkingVisitorBase<MainMarkingVisitor>, wasm_struct.base, WasmStruct::RawField(wasm_struct.op_arrow(), offset));
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer(
                v,
                wasm_struct.base,
                WasmStruct::RawField(wasm_struct.op_arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            ObjectVisitorForwarder::VisitPointer(v, wasm_struct.base, WasmStruct::RawField(wasm_struct.op_arrow(), 0));
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                ObjectVisitorForwarder::VisitPointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmStruct>(obj);
        let type_ = WasmStruct::GcSafeType(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            RecordMigratedSlotVisitor::VisitPointer(
                v,
                wasm_struct.base,
                WasmStruct::RawField(wasm_struct.op_arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                RecordMigratedSlotVisitor::VisitPointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::RawField(wasm_struct.op_arrow(), offset),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmStruct::GcSafeSize(map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNull_BodyDescriptor {
    pub _empty: u8,
}

impl WasmNull_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        WasmNull::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryObject_BodyDescriptor {
    pub _empty: u8,
}

impl WasmMemoryObject_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::IterateJSObjectBodyImpl_ExternalPointerSlotInvalidator(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_9aaf(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ee14(map, obj, WasmMemoryObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ConcurrentMarkingVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_MainMarkingVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_SharedHeapObjectVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ObjectVisitorForwarder(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_RecordMigratedSlotVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerCopiedObjectVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl_ScavengerPromotedObjectVisitor(
            map,
            obj,
            WasmMemoryObject::kHeaderSize,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            JSObject_BodyDescriptor::kStartOffset,
            offset_of!(WasmMemoryObject, address_type_) as i32,
            v,
        );
        BodyDescriptorBase::IterateJSObjectBodyImpl::<N>(map, obj, WasmMemoryObject::kHeaderSize, object_size, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Map::instance_size(map.op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalString_BodyDescriptor {
    pub _empty: u8,
}

impl ExternalString_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ExternalPointerSlotInvalidator::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_4384(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {}
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1673_e5be9<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        MarkingVisitorBase::<ObjectVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        MarkingVisitorBase::<ObjectVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1673_e2dcd<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitorForwarder::VisitCppHeapPointer(
            v,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {}
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let string = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ExternalString>(obj);
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::new_CppHeapPointerMember_ptr(&raw mut (*string.op_arrow()).base.resource_),
        );
        if ExternalString::is_uncached(string.op_arrow()) {
            return;
        }
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, ExternalPointerSlot::new_1_1(&raw mut (*string.op_arrow()).resource_data_));
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        let type_ = Map::instance_type(map.op_arrow());
        let is_uncached = (type_ as u32 & kUncachedExternalStringMask) == kUncachedExternalStringTag;
        (if is_uncached { size_of::<UncachedExternalString>() } else { size_of::<ExternalString>() }) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfo_BodyDescriptor {
    pub _empty: u8,
}

impl CoverageInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        let info = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CoverageInfo>(
            object,
            SourceLocation::CurrentIfDebug(),
        );
        CoverageInfo::SizeFor(CoverageInfo::slot_count(info.op_arrow()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStream_BodyDescriptor {
    pub _empty: u8,
}

impl InstructionStream_BodyDescriptor {
    pub const kRelocModeMask: i32 = 30910;

    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(obj, InstructionStream::kCodeOffset as i32, v);
        BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            crate::src::objects::visitors::ObjectVisitor::VisitRelocInfo(
                v as *mut crate::src::objects::visitors::ObjectVisitor,
                istream,
                it,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_i32<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        Self::IterateBody::<ObjectVisitor>(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            InstructionStream::kCodeOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            ObjectVisitor::VisitRelocInfo(v as *mut ObjectVisitor, istream, it);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(obj, InstructionStream::kCodeOffset as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            ObjectVisitor::VisitRelocInfo(v as *mut ObjectVisitor, istream, it);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitor(obj, InstructionStream::kCodeOffset as i32, v);
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitor(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            ObjectVisitor::VisitRelocInfo(v, istream, it);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            InstructionStream::kCodeOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            ObjectVisitor::VisitRelocInfo(v as *mut ObjectVisitor, istream, it);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            InstructionStream::kCodeOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            InstructionStream::kRelocationInfoOffset as i32,
            v,
        );
        let istream = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(obj);
        if InstructionStream::IsFullyInitialized(istream.op_arrow()) {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_InstructionStream(it, istream, Self::kRelocModeMask);
            ObjectVisitor::VisitRelocInfo(v as *mut ObjectVisitor, istream, it);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_i32(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        Self::IterateBody_ConcurrentMarkingVisitor(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_i32(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        Self::IterateBody_MainMarkingVisitor(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_i32(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        Self::IterateBody_ObjectVisitorForwarder(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_i32(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        Self::IterateBody_RecordMigratedSlotVisitor(map, obj, v);
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        InstructionStream::Size(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<InstructionStream>(object).op_arrow(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_BodyDescriptor {
    pub _empty: u8,
}

impl Map_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
            ExternalPointerSlotInvalidator,
        >(obj, offset_of!(Map, transitions_or_prototype_info_) as i32, v);
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
        }
    }

    #[inline]
    pub unsafe fn IterateBody_4d85(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_104b(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ed6d(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_ConcurrentMarkingVisitor(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_MainMarkingVisitor(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_SharedHeapObjectVisitor(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_ObjectVisitor(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ObjectVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_ObjectVisitorForwarder(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointer_RecordMigratedSlotVisitor(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
            ScavengerCopiedObjectVisitor,
        >(obj, offset_of!(Map, transitions_or_prototype_info_) as i32, v);
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_67b95::<
            ScavengerPromotedObjectVisitor,
        >(obj, offset_of!(Map, transitions_or_prototype_info_) as i32, v);
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(Map, prototype_) as i32,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateMaybeWeakPointer_Tagged_HeapObject_i32_T_250_4f8cf::<N>(
            obj,
            offset_of!(Map, transitions_or_prototype_info_) as i32,
            v,
        );
        if IsExtendedMap(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            BodyDescriptorBase::IteratePointers::<N>(
                obj,
                ExtendedMap::kStartOfStrongExtendedFieldsOffset,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        Map::AllocatedSize(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Map>(obj).op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMap_BodyDescriptor {
    pub _empty: u8,
}

impl WasmCustomMap_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        Map_BodyDescriptor::IterateBody_ObjectVisitor(map, obj, Map::kSize, v);
        BodyDescriptorBase::IteratePointers_ObjectVisitor(
            obj,
            offset_of!(WasmCustomMap, js_wrapper_) as i32,
            WasmCustomMap::kHeaderSize,
            v,
        );
        let wasm_struct = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmCustomMap>(obj);
        // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
        let type_ = WasmStruct::GcSafeType(map);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            'next: {
                if !CanonicalStructType::field(type_, i).base.is_ref() {
                    break 'next;
                }
                let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                ((**(v as *const *const ObjectVisitor_vtable)).VisitPointer)(
                    v,
                    rt::same_bytes(wasm_struct.base),
                    rt::same_bytes(WasmCustomMap::RawField(wasm_struct.op_arrow(), offset)),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
        WasmStruct::GcSafeSize(map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandler_BodyDescriptor {
    pub _empty: u8,
}

impl DataHandler_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_15d7(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_35ff(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ConcurrentMarkingVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_MainMarkingVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_SharedHeapObjectVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ObjectVisitorForwarder(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_RecordMigratedSlotVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(DataHandler, smi_handler_) as i32,
            DataHandler::OffsetOfDataStart_DataHandler(),
            v,
        );
        BodyDescriptorBase::IterateMaybeWeakPointers::<N>(
            obj,
            DataHandler::OffsetOfDataStart_DataHandler(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(object.op_arrow(), map)
    }
}

/// Covers the non-NativeContext leaves (Block / Script / Function / ...),
/// whose slots are all strong. NativeContext has its own descriptor below
/// to cover the weak tail slots that only exist past MIN_CONTEXT_EXTENDED_SLOTS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Context_BodyDescriptor {
    pub _empty: u8,
}

impl Context_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        Context::AllocatedSize(internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Context>(raw_object).op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContext_BodyDescriptor {
    pub _empty: u8,
}

impl NativeContext_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IterateCustomWeakPointers::<ExternalPointerSlotInvalidator>(
            obj,
            NativeContext::kStartOfWeakFieldsOffset as i32,
            NativeContext::kEndOfWeakFieldsOffset as i32,
            v,
        );
        ExternalPointerSlotInvalidator::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            Context::OffsetOfDataStart_Context(),
            NativeContext::kEndOfStrongFieldsOffset as i32,
            v,
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            Context::OffsetOfDataStart_Context(),
            NativeContext::kEndOfStrongFieldsOffset as i32,
            v,
        );
        MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            Context::OffsetOfDataStart_Context(),
            NativeContext::kEndOfStrongFieldsOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointers::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            NativeContext::kStartOfWeakFieldsOffset as i32,
            NativeContext::kEndOfWeakFieldsOffset as i32,
            v,
        );
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            Context::OffsetOfDataStart_Context(),
            NativeContext::kEndOfStrongFieldsOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointers_ObjectVisitorForwarder(
            obj,
            NativeContext::kStartOfWeakFieldsOffset as i32,
            NativeContext::kEndOfWeakFieldsOffset as i32,
            v,
        );
        ObjectVisitorForwarder::VisitCppHeapPointer(
            v,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Strong fields start at elements[0]; length_ is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            Context::OffsetOfDataStart_Context(),
            NativeContext::kEndOfStrongFieldsOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateCustomWeakPointers_RecordMigratedSlotVisitor(
            obj,
            NativeContext::kStartOfWeakFieldsOffset as i32,
            NativeContext::kEndOfWeakFieldsOffset as i32,
            v,
        );
        ObjectVisitor::VisitCppHeapPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawCppHeapPointerField(obj.op_arrow(), NativeContext::kMicrotaskQueueOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        NativeContext::kSize as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Code_BodyDescriptor {
    pub _empty: u8,
}

impl Code_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ExternalPointerSlotInvalidator,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ExternalPointerSlotInvalidator>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ExternalPointerSlotInvalidator,
        >(obj, Code::kDispatchHandleOffset as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_97f3(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, Code::kDispatchHandleOffset as i32, v);
        NewSpaceVisitor::<PromotedPageRecordMigratedSlotVisitor>::VisitInstructionStreamPointer(
            v as *mut NewSpaceVisitor<PromotedPageRecordMigratedSlotVisitor>,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            ConcurrentMarkingVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(obj, Code::kPositionTableOffset as i32, v);
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<ConcurrentMarkingVisitor>(
            obj,
            Code::kDispatchHandleOffset as i32,
            v,
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_df31a(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()), HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32));
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_92a3f::<
            MainMarkingVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(obj, Code::kPositionTableOffset as i32, v);
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<MainMarkingVisitor>(
            obj,
            Code::kDispatchHandleOffset as i32,
            v,
        );
        MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitInstructionStreamPointer_Tagged_Code_InstructionStreamSlot_d47ab(v as *mut MarkingVisitorBase<MainMarkingVisitor>, TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()), HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32));
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<MarkCompactCollector_SharedHeapObjectVisitor>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, Code::kDispatchHandleOffset as i32, v);
        MarkCompactCollector_SharedHeapObjectVisitor::VisitInstructionStreamPointer(
            v,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateSelfTrustedPointer_ObjectVisitorForwarder(
            obj,
            TagRange::new(kCodeTrustedPointerTag),
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(obj, Code::kPositionTableOffset as i32, v);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateJSDispatchEntry_ObjectVisitorForwarder(obj, Code::kDispatchHandleOffset as i32, v);
        ObjectVisitorForwarder::VisitInstructionStreamPointer(
            v,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateJSDispatchEntry_RecordMigratedSlotVisitor(
            obj,
            Code::kDispatchHandleOffset as i32,
            v,
        );
        RecordMigratedSlotVisitor::VisitInstructionStreamPointer(
            v,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ScavengerCopiedObjectVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerCopiedObjectVisitor>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ScavengerCopiedObjectVisitor,
        >(obj, Code::kDispatchHandleOffset as i32, v);
        NewSpaceVisitor::<ScavengerCopiedObjectVisitor>::VisitInstructionStreamPointer(
            v as *mut NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            ScavengerPromotedObjectVisitor,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<ScavengerPromotedObjectVisitor>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            ScavengerPromotedObjectVisitor,
        >(obj, Code::kDispatchHandleOffset as i32, v);
        NewSpaceVisitor::<ScavengerPromotedObjectVisitor>::VisitInstructionStreamPointer(
            v as *mut NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IterateSelfTrustedPointer_Tagged_HeapObject_TrustedPointerTagRange_T_326_41f9f::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, TagRange::new(kCodeTrustedPointerTag), v);
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            Code::kDeoptimizationDataOrInterpreterDataOffset as i32,
            v,
        );
        BodyDescriptorBase::IterateProtectedPointer::<YoungGenerationMarkingVisitor<N>>(
            obj,
            Code::kPositionTableOffset as i32,
            v,
        );
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            Code::kStartOfStrongFieldsOffset as i32,
            Code::kEndOfStrongFieldsWithMainCageBaseOffset as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, Code::kDispatchHandleOffset as i32, v);
        NewSpaceVisitor::<YoungGenerationMarkingVisitor<N>>::VisitInstructionStreamPointer(
            v as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<N>>,
            TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug()),
            HeapObject::RawInstructionStreamField(obj.op_arrow(), Code::kInstructionStreamOffset as i32),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        Code::kSize as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeWrapper_BodyDescriptor {
    pub _empty: u8,
}

impl CodeWrapper_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1873_8c6e1<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CodeWrapper>(obj);
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_40d85::<
            ObjectVisitor,
        >(obj, &raw mut (*wrapper.op_arrow()).code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1873_8fe39<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CodeWrapper>(obj);
        BodyDescriptorBase::internal_IterateCodePointer_Tagged_HeapObject_CodePointerMember_ptr_T_Trust_e2d0d::<
            ObjectVisitor,
        >(obj, &raw mut (*wrapper.op_arrow()).code_, v, trusted_pointer_mode::kStrong);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let wrapper = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<CodeWrapper>(obj);
        BodyDescriptorBase::IterateCodePointer_ObjectVisitorForwarder(
            obj,
            &raw mut (*wrapper.op_arrow()).code_,
            v,
            trusted_pointer_mode::kStrong,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, obj: Tagged_HeapObject) -> i32 {
        size_of::<CodeWrapper>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataArray_BodyDescriptor {
    pub _empty: u8,
}

impl EmbedderDataArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<
                ExternalPointerSlotInvalidator,
            >(obj, offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset), v);
            ExternalPointerSlotInvalidator::VisitCppHeapPointer(
                v,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_32c0(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_d4f5(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            ObjectVisitor::VisitCppHeapPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitCppHeapPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_MainMarkingVisitor(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitCppHeapPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            ObjectVisitor::VisitCppHeapPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            ObjectVisitorForwarder::VisitCppHeapPointer(
                v,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            ObjectVisitor::VisitCppHeapPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1887_73745<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            crate::src::objects::visitors::ObjectVisitor::VisitCppHeapPointer(
                v as *mut crate::src::objects::visitors::ObjectVisitor,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_1887_eb9bd<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let mut offset = EmbedderDataArray::OffsetOfElementAt(0);
        while offset < object_size {
            BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
                obj,
                offset.wrapping_add(EmbedderDataSlot::kTaggedPayloadOffset),
                v,
            );
            YoungGenerationMarkingVisitor::<N>::VisitCppHeapPointer(
                v,
                obj,
                HeapObject::RawCppHeapPointerField(
                    obj.op_arrow(),
                    offset.wrapping_add(EmbedderDataSlot::kCppHeapPointerOffset),
                ),
            );
            offset = offset.wrapping_add(kEmbedderDataSlotSize);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(object.op_arrow(), map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTable_BodyDescriptor {
    pub _empty: u8,
}

impl EphemeronHashTable_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                { kEntrySize },
                { kElementsStartIndex },
            >(i);
            let value_index = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i);
            BodyDescriptorBase::IterateEphemeron::<ExternalPointerSlotInvalidator>(
                obj,
                i.as_int(),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(key_index),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(value_index),
                v,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let entries_start =
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(kElementsStartIndex);
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            FixedArray::OffsetOfDataStart_EphemeronHashTable(),
            entries_start,
            v,
        );
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                { kEntrySize },
                { kElementsStartIndex },
            >(i);
            let value_index = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i);
            BodyDescriptorBase::IterateEphemeron::<MarkCompactCollector_SharedHeapObjectVisitor>(
                obj,
                i.as_int(),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(key_index),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(value_index),
                v,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let entries_start =
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(kElementsStartIndex);
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            FixedArray::OffsetOfDataStart_EphemeronHashTable(),
            entries_start,
            v,
        );
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                { kEntrySize },
                { kElementsStartIndex },
            >(i);
            let value_index = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i);
            BodyDescriptorBase::IterateEphemeron_ObjectVisitorForwarder(
                obj,
                i.as_int(),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(key_index),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(value_index),
                v,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let entries_start =
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(kElementsStartIndex);
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            FixedArray::OffsetOfDataStart_EphemeronHashTable(),
            entries_start,
            v,
        );
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                { kEntrySize },
                { kElementsStartIndex },
            >(i);
            let value_index = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i);
            BodyDescriptorBase::IterateEphemeron_RecordMigratedSlotVisitor(
                obj,
                i.as_int(),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(key_index),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(value_index),
                v,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        let entries_start =
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(kElementsStartIndex);
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            FixedArray::OffsetOfDataStart_EphemeronHashTable(),
            entries_start,
            v,
        );
        let table = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<EphemeronHashTable>(obj);
        let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::EntryToIndex::<
                { kEntrySize },
                { kElementsStartIndex },
            >(i);
            let value_index = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::EntryToValueIndex(i);
            BodyDescriptorBase::IterateEphemeron_ScavengerPromotedObjectVisitor(
                obj,
                i.as_int(),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(key_index),
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(value_index),
                v,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        HeapObject::SizeFromMap(object.op_arrow(), map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_BodyDescriptor {
    pub _empty: u8,
}

impl AccessorInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_29b7(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(AccessorInfo, getter_) as i32, TagRange::new(kAccessorInfoGetterTag)));
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(AccessorInfo, setter_) as i32, TagRange::new(kAccessorInfoSetterTag)));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(AccessorInfo, getter_) as i32, TagRange::new(kAccessorInfoGetterTag)));
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(AccessorInfo, setter_) as i32, TagRange::new(kAccessorInfoSetterTag)));
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, getter_) as i32,
                TagRange::new(kAccessorInfoGetterTag),
            ),
        );
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(AccessorInfo, setter_) as i32,
                TagRange::new(kAccessorInfoSetterTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        AccessorInfo::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_BodyDescriptor {
    pub _empty: u8,
}

impl InterceptorInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            ExternalPointerSlotInvalidator::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_f0ec(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
                v as *mut MarkingVisitorBase<MainMarkingVisitor>,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            ObjectVisitor::VisitExternalPointer(
                v as *mut ObjectVisitor,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            ObjectVisitorForwarder::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, getter_) as i32, TagRange::new(kApiNamedPropertyGetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, setter_) as i32, TagRange::new(kApiNamedPropertySetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, query_) as i32, TagRange::new(kApiNamedPropertyQueryCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, descriptor_) as i32, TagRange::new(kApiNamedPropertyDescriptorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, deleter_) as i32, TagRange::new(kApiNamedPropertyDeleterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, enumerator_) as i32, TagRange::new(kApiNamedPropertyEnumeratorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, definer_) as i32, TagRange::new(kApiNamedPropertyDefinerCallbackTag)));
        } else {
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, getter_) as i32, TagRange::new(kApiIndexedPropertyGetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, setter_) as i32, TagRange::new(kApiIndexedPropertySetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, query_) as i32, TagRange::new(kApiIndexedPropertyQueryCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, descriptor_) as i32, TagRange::new(kApiIndexedPropertyDescriptorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, deleter_) as i32, TagRange::new(kApiIndexedPropertyDeleterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, enumerator_) as i32, TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, definer_) as i32, TagRange::new(kApiIndexedPropertyDefinerCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, index_of_) as i32, TagRange::new(kApiIndexedPropertyIndexOfCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, iterable_to_list_) as i32, TagRange::new(kApiIndexedPropertyIterableToListCallbackTag)));
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, getter_) as i32, TagRange::new(kApiNamedPropertyGetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, setter_) as i32, TagRange::new(kApiNamedPropertySetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, query_) as i32, TagRange::new(kApiNamedPropertyQueryCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, descriptor_) as i32, TagRange::new(kApiNamedPropertyDescriptorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, deleter_) as i32, TagRange::new(kApiNamedPropertyDeleterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, enumerator_) as i32, TagRange::new(kApiNamedPropertyEnumeratorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, definer_) as i32, TagRange::new(kApiNamedPropertyDefinerCallbackTag)));
        } else {
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, getter_) as i32, TagRange::new(kApiIndexedPropertyGetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, setter_) as i32, TagRange::new(kApiIndexedPropertySetterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, query_) as i32, TagRange::new(kApiIndexedPropertyQueryCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, descriptor_) as i32, TagRange::new(kApiIndexedPropertyDescriptorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, deleter_) as i32, TagRange::new(kApiIndexedPropertyDeleterCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, enumerator_) as i32, TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, definer_) as i32, TagRange::new(kApiIndexedPropertyDefinerCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, index_of_) as i32, TagRange::new(kApiIndexedPropertyIndexOfCallbackTag)));
            ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(InterceptorInfo, iterable_to_list_) as i32, TagRange::new(kApiIndexedPropertyIterableToListCallbackTag)));
        }
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::kEndOfStrongFieldsOffset,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                obj,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        if is_named {
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiNamedPropertyGetterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiNamedPropertySetterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiNamedPropertyQueryCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiNamedPropertyDescriptorCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiNamedPropertyDeleterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiNamedPropertyEnumeratorCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiNamedPropertyDefinerCallbackTag),
                ),
            );
        } else {
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, getter_) as i32,
                    TagRange::new(kApiIndexedPropertyGetterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, setter_) as i32,
                    TagRange::new(kApiIndexedPropertySetterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, query_) as i32,
                    TagRange::new(kApiIndexedPropertyQueryCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, descriptor_) as i32,
                    TagRange::new(kApiIndexedPropertyDescriptorCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, deleter_) as i32,
                    TagRange::new(kApiIndexedPropertyDeleterCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, enumerator_) as i32,
                    TagRange::new(kApiIndexedPropertyEnumeratorCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, definer_) as i32,
                    TagRange::new(kApiIndexedPropertyDefinerCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, index_of_) as i32,
                    TagRange::new(kApiIndexedPropertyIndexOfCallbackTag),
                ),
            );
            YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
                v,
                obj,
                HeapObject::RawExternalPointerField(
                    obj.op_arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list_) as i32,
                    TagRange::new(kApiIndexedPropertyIterableToListCallbackTag),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        InterceptorInfo::kSize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfo_BodyDescriptor {
    pub _empty: u8,
}

impl FunctionTemplateInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody_ExternalPointerSlotInvalidator(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_5db7(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        MarkingVisitorBase::<ConcurrentMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        MarkingVisitorBase::<MainMarkingVisitor>::VisitExternalPointer(
            v as *mut MarkingVisitorBase<MainMarkingVisitor>,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        ObjectVisitor::VisitExternalPointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        ObjectVisitorForwarder::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerCopiedObjectVisitor, 1>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_2ab60(v as *mut ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, 1>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(FunctionTemplateInfo, callback_) as i32, TagRange::new(kFunctionTemplateInfoCallbackTag)));
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        ScavengerObjectVisitorBase::<ScavengerPromotedObjectVisitor, 0>::internal_VisitExternalPointer_Tagged_HeapObject_ExternalPointerSlot_7ab0e(v as *mut ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, 0>, obj, HeapObject::RawExternalPointerField(obj.op_arrow(), offset_of!(FunctionTemplateInfo, callback_) as i32, TagRange::new(kFunctionTemplateInfoCallbackTag)));
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(
            obj,
            offset_of!(TemplateInfo, template_info_flags_) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data_) + kTaggedSize as usize) as i32,
            v,
        );
        YoungGenerationMarkingVisitor::<N>::VisitExternalPointer(
            v,
            obj,
            HeapObject::RawExternalPointerField(
                obj.op_arrow(),
                offset_of!(FunctionTemplateInfo, callback_) as i32,
                TagRange::new(kFunctionTemplateInfoCallbackTag),
            ),
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<FunctionTemplateInfo>() as i32
    }
}

/// TODO(jgruber): Combine these into generic Suffix descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl FixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_FixedArray_Object::internal_AllocatedSize_const_bf2c7(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<FixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl TrustedFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_bb52::internal_AllocatedSize_const_f31d0(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_bb52,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl ProtectedFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let mut offset = ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray();
        while offset < object_size {
            BodyDescriptorBase::IterateProtectedPointer::<ObjectVisitor>(obj, offset, v);
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let mut offset = ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray();
        while offset < object_size {
            BodyDescriptorBase::IterateProtectedPointer_ConcurrentMarkingVisitor(obj, offset, v);
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let mut offset = ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray();
        while offset < object_size {
            BodyDescriptorBase::IterateProtectedPointer_MainMarkingVisitor(obj, offset, v);
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let mut offset = ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray();
        while offset < object_size {
            BodyDescriptorBase::IterateProtectedPointer_ObjectVisitorForwarder(obj, offset, v);
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let mut offset = ProtectedFixedArray::OffsetOfDataStart_ProtectedFixedArray();
        while offset < object_size {
            BodyDescriptorBase::IterateProtectedPointer_RecordMigratedSlotVisitor(obj, offset, v);
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_a8fc::internal_AllocatedSize_const_c1893(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_a8fc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElements_BodyDescriptor {
    pub _empty: u8,
}

impl SloppyArgumentsElements_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_bd90::internal_AllocatedSize_const_40055(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<SloppyArgumentsElements>(raw_object).op_arrow()
                as *const TaggedArrayBase_bd90,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfo_BodyDescriptor {
    pub _empty: u8,
}

impl RegExpMatchInfo_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_RegExpMatchInfo_Smi::internal_AllocatedSize_const_da738(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<RegExpMatchInfo>(raw_object).op_arrow()
                as *const TaggedArrayBase_RegExpMatchInfo_Smi,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayList_BodyDescriptor {
    pub _empty: u8,
}

impl ArrayList_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_ArrayList_Object_HeapObject::internal_AllocatedSize_const_b3b4b(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ArrayList>(raw_object).op_arrow()
                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayList_BodyDescriptor {
    pub _empty: u8,
}

impl WeakArrayList_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        WeakArrayList::AllocatedSize(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakArrayList>(raw_object).op_arrow(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescription_BodyDescriptor {
    pub _empty: u8,
}

impl ObjectBoilerplateDescription_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_bc34::internal_AllocatedSize_const_fa86d(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ObjectBoilerplateDescription>(raw_object).op_arrow()
                as *const TaggedArrayBase_bc34,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCell_BodyDescriptor {
    pub _empty: u8,
}

impl FeedbackCell_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_2111_d3c75<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_873ef::<ObjectVisitor>(
            obj,
            offset_of!(FeedbackCell, value_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<ObjectVisitor>(
            obj,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_2111_ce8ff<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::internal_IteratePointer_Tagged_HeapObject_i32_T_235_8fef3::<N>(
            obj,
            offset_of!(FeedbackCell, value_) as i32,
            v,
        );
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            YoungGenerationMarkingVisitor<N>,
        >(obj, offset_of!(FeedbackCell, dispatch_handle_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_43aa(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_d4f5(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            PromotedPageRecordMigratedSlotVisitor,
        >(obj, offset_of!(FeedbackCell, dispatch_handle_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_ConcurrentMarkingVisitor(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<ConcurrentMarkingVisitor>(
            obj,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_MainMarkingVisitor(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_55e17::<MainMarkingVisitor>(
            obj,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_SharedHeapObjectVisitor(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::internal_IterateJSDispatchEntry_Tagged_HeapObject_i32_T_346_e86db::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(obj, offset_of!(FeedbackCell, dispatch_handle_) as i32, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointer_ObjectVisitorForwarder(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::IterateJSDispatchEntry_ObjectVisitorForwarder(
            obj,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointer_RecordMigratedSlotVisitor(obj, offset_of!(FeedbackCell, value_) as i32, v);
        BodyDescriptorBase::IterateJSDispatchEntry_RecordMigratedSlotVisitor(
            obj,
            offset_of!(FeedbackCell, dispatch_handle_) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, object: Tagged_HeapObject) -> i32 {
        size_of::<FeedbackCell>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureFeedbackCellArray_BodyDescriptor {
    pub _empty: u8,
}

impl ClosureFeedbackCellArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_ebc1::internal_AllocatedSize_const_754bd(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ClosureFeedbackCellArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_ebc1,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTable_BodyDescriptor {
    pub _empty: u8,
}

impl ScriptContextTable_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_442b::internal_AllocatedSize_const_dbc96(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ScriptContextTable>(raw_object).op_arrow()
                as *const TaggedArrayBase_442b,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl WeakFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_WeakFixedArray_MaybeObject::internal_AllocatedSize_const_3bc53(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl WeakHomomorphicFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_56cf::internal_AllocatedSize_const_f7fc1(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WeakHomomorphicFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_56cf,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl TrustedWeakFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_6b0d::internal_AllocatedSize_const_08741(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<TrustedWeakFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_6b0d,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArray_BodyDescriptor {
    pub _empty: u8,
}

impl ProtectedWeakFixedArray_BodyDescriptor {
    #[inline]
    pub unsafe fn IterateBody<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        let mut offset = ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray();
        while offset < object_size {
            crate::src::objects::visitors::ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                v as *mut crate::src::objects::visitors::ObjectVisitor,
                host,
                TrustedObject::RawProtectedMaybeObjectField(host.op_arrow(), offset),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        let mut offset = ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray();
        while offset < object_size {
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_73e97(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, host, TrustedObject::RawProtectedMaybeObjectField(host.op_arrow(), offset));
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        let mut offset = ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray();
        while offset < object_size {
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitProtectedPointer_Tagged_TrustedObject_ProtectedMaybeObjectSlot_9ad4e(v as *mut MarkingVisitorBase<MainMarkingVisitor>, host, TrustedObject::RawProtectedMaybeObjectField(host.op_arrow(), offset));
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        let mut offset = ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray();
        while offset < object_size {
            ObjectVisitorForwarder::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                v,
                host,
                TrustedObject::RawProtectedMaybeObjectField(host.op_arrow(), offset),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let host = TrustedCast_Tagged_HeapObject::<TrustedObject>(obj, SourceLocation::CurrentIfDebug());
        let mut offset = ProtectedWeakFixedArray::OffsetOfDataStart_ProtectedWeakFixedArray();
        while offset < object_size {
            RecordMigratedSlotVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                v,
                host,
                TrustedObject::RawProtectedMaybeObjectField(host.op_arrow(), offset),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        TaggedArrayBase_0a70::internal_AllocatedSize_const_32e7c(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<ProtectedWeakFixedArray>(raw_object).op_arrow()
                as *const TaggedArrayBase_0a70,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCache_BodyDescriptor {
    pub _empty: u8,
}

impl DoubleStringCache_BodyDescriptor {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_2191_811ed<ObjectVisitor: Copy>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            crate::src::objects::visitors::ObjectVisitor::VisitPointer(
                v as *mut crate::src::objects::visitors::ObjectVisitor,
                host.base,
                slot,
            );
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_2191_a5b29<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            YoungGenerationMarkingVisitor::<N>::VisitPointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_8c70(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            PromotedPageRecordMigratedSlotVisitor::VisitPointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            MarkingVisitorBase::<ConcurrentMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_d081e(v as *mut MarkingVisitorBase<ConcurrentMarkingVisitor>, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            MarkingVisitorBase::<MainMarkingVisitor>::internal_VisitPointer_Tagged_HeapObject_CompressedObjectSlot_eb457(v as *mut MarkingVisitorBase<MainMarkingVisitor>, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            MarkCompactCollector_SharedHeapObjectVisitor::VisitPointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            ObjectVisitorForwarder::VisitPointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let host = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<DoubleStringCache>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        let mut offset = DoubleStringCache::OffsetOfDataStart_DoubleStringCache();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.op_arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCache_Entry, value_)),
            );
            RecordMigratedSlotVisitor::VisitPointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCache_Entry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn SizeOf(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, raw_object: Tagged_HeapObject) -> i32 {
        DoubleStringCache::AllocatedSize(
            internal_UncheckedCast_Tagged_HeapObject_244_eea31::<DoubleStringCache>(raw_object).op_arrow(),
        )
    }
}

/// This is the base class for object's body descriptors.
///
/// Each BodyDescriptor subclass must provide the following methods:
///
/// 1) Iterate object's body using stateful object visitor.
///
///   template <typename ObjectVisitor>
///   static inline void IterateBody(Tagged<Map> map, HeapObject obj, int
///   object_size,
///                                  ObjectVisitor* v);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyDescriptorBase {
    pub _empty: u8,
}

/// This class describes a body of an object in which all pointer fields are
/// located in the [start_offset, end_offset) interval.
/// All pointers have to be strong.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedRangeBodyDescriptor<const START_OFFSET: i32, const END_OFFSET: i32> {
    pub _empty: u8,
}

impl<const START_OFFSET: i32, const END_OFFSET: i32> FixedRangeBodyDescriptor<START_OFFSET, END_OFFSET> {
    #[inline]
    pub unsafe fn IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_PromotedPageRe(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        Self::IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        Self::IterateBody_ConcurrentMarkingVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        Self::IterateBody_MainMarkingVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        Self::IterateBody_SharedHeapObjectVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        Self::IterateBody_ObjectVisitorForwarder_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        Self::IterateBody_RecordMigratedSlotVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        Self::IterateBody_ScavengerCopiedObjectVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        Self::IterateBody_ScavengerPromotedObjectVisitor_ptr(map, obj, v);
    }

    #[inline]
    pub unsafe fn IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_139<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        Self::IterateBody::<N>(map, obj, v);
    }
}

/// This class describes a body of an object of a fixed size
/// in which all pointer fields are located in the [start_offset, end_offset)
/// interval.
/// All pointers have to be strong.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedBodyDescriptor<const START_OFFSET: i32, const END_OFFSET: i32, const SIZE: i32> {
    pub _empty: u8,
}

pub type FixedBodyDescriptor_12_12_12 = FixedBodyDescriptor<12, 12, 12>;

pub type FixedBodyDescriptor_12_16_16 = FixedBodyDescriptor<12, 16, 16>;

pub type FixedBodyDescriptor_12_20_20 = FixedBodyDescriptor<12, 20, 20>;

pub type FixedBodyDescriptor_12_24_28 = FixedBodyDescriptor<12, 24, 28>;

pub type FixedBodyDescriptor_32_48_48 = FixedBodyDescriptor<32, 48, 48>;

pub type FixedBodyDescriptor_32_76_76 = FixedBodyDescriptor<32, 76, 76>;

pub type FixedBodyDescriptor_4_12_12 = FixedBodyDescriptor<4, 12, 12>;

pub type FixedBodyDescriptor_4_12_24 = FixedBodyDescriptor<4, 12, 24>;

pub type FixedBodyDescriptor_4_20_20 = FixedBodyDescriptor<4, 20, 20>;

pub type FixedBodyDescriptor_4_32_32 = FixedBodyDescriptor<4, 32, 32>;

pub type FixedBodyDescriptor_4_56_56 = FixedBodyDescriptor<4, 56, 56>;

pub type FixedBodyDescriptor_4_8_12 = FixedBodyDescriptor<4, 8, 12>;

pub type FixedBodyDescriptor_4_8_8 = FixedBodyDescriptor<4, 8, 8>;

pub type FixedBodyDescriptor_8_12_12 = FixedBodyDescriptor<8, 12, 12>;

pub type FixedBodyDescriptor_8_24_24 = FixedBodyDescriptor<8, 24, 24>;

pub const internal_kSize_42281: i32 = 12;

impl FixedBodyDescriptor_12_16_16 {
    pub const internal_kSize_22a5b: i32 = 16;
}

pub const internal_kSize_a4658: i32 = 20;

impl FixedBodyDescriptor_12_24_28 {
    pub const internal_kSize_68591: i32 = 28;
}

impl FixedBodyDescriptor_32_48_48 {
    pub const internal_kSize_e74aa: i32 = 48;
}

impl FixedBodyDescriptor_32_76_76 {
    pub const internal_kSize_a5fbf: i32 = 76;
}

pub const internal_kSize_a279d: i32 = 24;

impl FixedBodyDescriptor_4_32_32 {
    pub const internal_kSize_9489a: i32 = 32;
}

impl FixedBodyDescriptor_4_56_56 {
    pub const internal_kSize_6db85: i32 = 56;
}

impl FixedBodyDescriptor_4_8_8 {
    pub const internal_kSize_160b3: i32 = 8;
}

impl<const START_OFFSET: i32, const END_OFFSET: i32, const SIZE: i32>
    FixedBodyDescriptor<START_OFFSET, END_OFFSET, SIZE>
{
    #[inline]
    pub unsafe fn SizeOf<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: Tagged_HeapObject,
    ) -> i32 {
        N
    }
}

/// This class describes a body of an object in which all pointer fields are
/// located in the [start_offset, object_size) interval.
/// All pointers have to be strong.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuffixRangeBodyDescriptor<const START_OFFSET: i32> {
    pub _empty: u8,
}

impl SuffixRangeBodyDescriptor<8> {
    pub const kStartOffset: i32 = 8;
}

impl<const START_OFFSET: i32> SuffixRangeBodyDescriptor<START_OFFSET> {
    #[inline]
    pub unsafe fn IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ed6d(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ConcurrentMarkingVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_MainMarkingVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_SharedHeapObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IteratePointers_ObjectVisitorForwarder(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_RecordMigratedSlotVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerCopiedObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IteratePointers_ScavengerPromotedObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IteratePointers::<N>(obj, START_OFFSET, object_size, v);
    }
}

/// This class describes a body of an object of a variable size
/// in which all pointer fields are located in the [start_offset, object_size)
/// interval.
/// All pointers have to be strong.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlexibleBodyDescriptor<const START_OFFSET: i32> {
    pub _empty: u8,
}

/// This class describes a body of an object in which all pointer fields are
/// located in the [start_offset, object_size) interval.
/// Pointers may be strong or may be Tagged<MaybeObject>-style weak pointers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuffixRangeWeakBodyDescriptor<const START_OFFSET: i32> {
    pub _empty: u8,
}

impl<const START_OFFSET: i32> SuffixRangeWeakBodyDescriptor<START_OFFSET> {
    #[inline]
    pub unsafe fn IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_35ff(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ConcurrentMarkingVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_MainMarkingVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_SharedHeapObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ObjectVisitorForwarder(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_RecordMigratedSlotVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(obj, START_OFFSET, object_size, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers::<N>(obj, START_OFFSET, object_size, v);
    }
}

/// This class describes a body of an object of a fixed size
/// in which all pointer fields are located in the [start_offset, end_offset)
/// interval.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedWeakBodyDescriptor<const END_OFFSET: i32> {
    pub _empty: u8,
}

impl FixedWeakBodyDescriptor<12> {
    pub const internal_kSize_c96b8: i32 = 12;
}

impl FixedWeakBodyDescriptor<16> {
    pub const internal_kSize_3f3bc: i32 = 16;
}

impl FixedWeakBodyDescriptor<8> {
    pub const internal_kSize_23df8: i32 = 8;
}

impl<const END_OFFSET: i32> FixedWeakBodyDescriptor<END_OFFSET> {
    #[inline]
    pub unsafe fn IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_35ff(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ConcurrentMarkingVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_MainMarkingVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_SharedHeapObjectVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ObjectVisitorForwarder(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_RecordMigratedSlotVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerCopiedObjectVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers_ScavengerPromotedObjectVisitor(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn IterateBody<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::IterateMaybeWeakPointers::<N>(obj, 4, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn SizeOf<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: Tagged_HeapObject,
    ) -> i32 {
        N
    }
}

/// This class describes a body of an object which has a parent class that also
/// has a body descriptor. This represents a union of the parent's body
/// descriptor, and a new descriptor for the child -- so, both parent and child's
/// slots are iterated. The parent must be fixed size, and its slots be disjoint
/// with the child's.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubclassBodyDescriptor<ChildBodyDescriptor> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<ChildBodyDescriptor>,
}

impl<const N: i32> SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>> {
    #[inline]
    pub unsafe fn IterateBody_PromotedPageRecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_PromotedPageRe(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_PromotedPageRe(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ConcurrentMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_MainMarkingVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_SharedHeapObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ObjectVisitorForwarder_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerCopiedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody_ScavengerPromotedObjectVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn IterateBody<const M: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<M>,
    ) {
        FixedRangeBodyDescriptor::<4, 32>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_139::<M>(
            map,
            obj,
            object_size,
            v,
        );
        FixedRangeBodyDescriptor::<32, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_139::<M>(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn SizeOf<const M: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        object: Tagged_HeapObject,
    ) -> i32 {
        // The child should know its full size.
        FixedBodyDescriptor::<32, N, N>::SizeOf::<M>(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStrongTrustedPointer_BodyDescriptor<Base> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Base>,
}

impl WithStrongTrustedPointer_BodyDescriptor<FixedBodyDescriptor_8_24_24> {
    #[inline]
    pub unsafe fn internal_IterateBody_ExternalPointerSlotInvalidator_Tagged_Map_Tagged_HeapObject_i32_ExternalPointe_6e42c(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ExternalPointerSlotInvalidator,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn IterateBody_e357(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_PromotedPageRe(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            PromotedPageRecordMigratedSlotVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ConcurrentMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark_e4141(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            ConcurrentMarkingVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_MainMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis_cf524(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            MainMarkingVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_SharedHeapObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje_213b0(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ObjectVisitorForwarder_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF_6257d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::IterateTrustedPointer_ObjectVisitorForwarder(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerCopiedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie_e3884(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ScavengerCopiedObjectVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerPromotedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo_28bf7(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ScavengerPromotedObjectVisitor,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }
}

impl<const N: i32> WithStrongTrustedPointer_BodyDescriptor<FixedBodyDescriptor<8, N, N>> {
    #[inline]
    pub unsafe fn IterateBody_RecordMigratedSlotVisitor_ptr(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, N>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_RecordMigrated(
            map,
            obj,
            object_size,
            v,
        );
    }
}

impl WithStrongTrustedPointer_BodyDescriptor<FixedBodyDescriptor_8_24_24> {
    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_311_0efd3<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_139::<N>(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            YoungGenerationMarkingVisitor<N>,
        >(
            obj, 4, v, trusted_pointer_mode::kStrong, TagRange { first: kBytecodeArrayTrustedPointerTag, last: 13 }
        );
    }
}

impl WithStrongTrustedPointer_BodyDescriptor<FixedBodyDescriptor_8_12_12> {
    #[inline]
    pub unsafe fn internal_IterateBody_ExternalPointerSlotInvalidator_Tagged_Map_Tagged_HeapObject_i32_ExternalPointe_75925(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ExternalPointerSlotInvalidator,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn IterateBody_790d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_PromotedPageRe(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            PromotedPageRecordMigratedSlotVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ConcurrentMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark_41c6a(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ConcurrentMark(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            ConcurrentMarkingVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_MainMarkingVisitor_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis_bf2e6(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_MainMarkingVis(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_21aaf::<
            MainMarkingVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_SharedHeapObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje_dedba(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut MarkCompactCollector_SharedHeapObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_SharedHeapObje(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            MarkCompactCollector_SharedHeapObjectVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ObjectVisitorForwarder_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF_9e973(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ObjectVisitorF(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::IterateTrustedPointer_ObjectVisitorForwarder(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerCopiedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie_9ac60(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerCopie(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ScavengerCopiedObjectVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_ScavengerPromotedObjectVisitor_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo_9866d(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_ScavengerPromo(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            ScavengerPromotedObjectVisitor,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }

    #[inline]
    pub unsafe fn internal_IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_311_94e61<const N: i32>(
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        obj: Tagged_HeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::IterateBody_Tagged_Map_Tagged_HeapObject_i32_T_139::<N>(
            map,
            obj,
            object_size,
            v,
        );
        BodyDescriptorBase::internal_IterateTrustedPointer_Tagged_HeapObject_i32_T_TrustedPointerMode_Trus_0abcf::<
            YoungGenerationMarkingVisitor<N>,
        >(
            obj,
            4,
            v,
            trusted_pointer_mode::kStrong,
            TagRange { first: kRegExpDataTrustedPointerTag, last: kRegExpDataTrustedPointerTag },
        );
    }
}
