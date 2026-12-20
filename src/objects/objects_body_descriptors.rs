// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-body-descriptors-inl.h, src/objects/objects-body-descriptors.h

use crate::include::v8_internal::{
    ACCESSOR_INFO_GETTER_TAG, ACCESSOR_INFO_SETTER_TAG, ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE,
    ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE, API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG, API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG,
    API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG, API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG,
    API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG, API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG,
    API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG, API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG, API_NAMED_PROPERTY_DELETER_CALLBACK_TAG,
    API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG, API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG,
    API_NAMED_PROPERTY_GETTER_CALLBACK_TAG, API_NAMED_PROPERTY_QUERY_CALLBACK_TAG,
    API_NAMED_PROPERTY_SETTER_CALLBACK_TAG, ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange,
    FUNCTION_TEMPLATE_INFO_CALLBACK_TAG, Internals, WASM_STACK_MEMORY_TAG,
};
use crate::lib::array::array;
use crate::src::base::strong_alias::{JSDispatchHandle, SafeHeapObjectSize};
use crate::src::codegen::reloc_info::{RelocInfoMode, RelocIterator};
use crate::src::common::globals::{ACQUIRE_LOAD, EMBEDDER_DATA_SLOT_SIZE, RecordYoungSlot, TAGGED_SIZE, TrustedPointerMode};
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::heap::ExternalPointerSlotInvalidator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    IterateBody, IterateBodyPromotedPageRecordMigratedSlotVisitor, IterateBody_2, NewSpaceVisitor, SizeOf,
    SizeOfWithObj, SizeOf_2, VisitMapPointer,
};
use crate::src::heap::mark_compact::{MainMarkingVisitor, RecordMigratedSlotVisitor, SharedHeapObjectVisitor};
use crate::src::heap::marking_visitor::{MarkingVisitorBase, RecordSlot};
use crate::src::heap::scavenger::{
    ObjectAge, ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase, ScavengerPromotedObjectVisitor,
};
use crate::src::heap::sweeper::PromotedPageRecordMigratedSlotVisitor;
use crate::src::heap::visit_object::ObjectVisitorForwarder;
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::objects::visitors;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{
    CompressedHeapObjectSlot, CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot,
    ProtectedMaybeObjectSlot, ProtectedPointerSlot,
};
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
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase,
    TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseProtectedWeakFixedArray, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase,
    ObjectHashTableBase,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{UNCACHED_EXTERNAL_STRING_MASK, kUncachedExternalStringTag};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSDataViewOrRabGsabDataView, JSTypedArray};
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{
    EXTERNAL_OBJECT_VALUE_TAG_RANGE, JSAPIObjectWithEmbedderSlots, JSDate, JSExternalObject, JSObject, JSReceiver,
    JSSpecialObject,
};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::{AtomRegExpData, IrRegExpData, JSRegExp, RegExpData, RegExpDataWrapper};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSWeakRef, WeakCell};
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::managed::CppGCManagedBase;
use crate::src::objects::map::{ExtendedMap, Map, is_extended_map};
use crate::src::objects::number_string_cache::{DoubleStringCache, DoubleStringCacheEntry};
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{
    DataTableSizeFor, NumberOfBuckets_2, PaddingOffset, SmallOrderedHashTableImpl,
};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{
    InterpreterData, PreparseData, SharedFunctionInfo, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ExternalString, UncachedExternalString};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::turbofan_types::{TurbofanBitsetType, TurbofanOtherNumberConstantType, TurbofanRangeType};
use crate::src::objects::turboshaft_types::{
    TurboshaftFloat64RangeType, TurboshaftFloat64SetType, TurboshaftWord32RangeType, TurboshaftWord32SetType,
    TurboshaftWord64RangeType, TurboshaftWord64SetType,
};
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::objects::visitors::ObjectVisitor;
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::{
    BYTECODE_ARRAY_TRUSTED_POINTER_TAG, CODE_TRUSTED_POINTER_TAG, DEBUG_INFO_TRUSTED_POINTER_TAG,
    INTERPRETER_DATA_TRUSTED_POINTER_TAG, REGEXP_DATA_TRUSTED_POINTER_TAG,
    SHARED_WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG, SHARED_WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
    TrustedPointerTag, UNCOMPILED_DATA_TRUSTED_POINTER_TAG, WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG,
    WASM_FUNCTION_DATA_TRUSTED_POINTER_TAG_RANGE, WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG,
    WASM_SUSPENDER_TRUSTED_POINTER_TAG, WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::wasm::struct_types::{CanonicalStructType, StructTypeBase};
use crate::src::wasm::wasm_objects::{
    PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_OFFSETS, WasmArray, WasmCapiFunctionData, WasmCustomMap, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExportedFunctionData, WasmFuncRef, WasmFunctionData, WasmGlobalObject,
    WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmNull, WasmResumeData,
    WasmStackObject, WasmStruct, WasmSuspenderObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
    WasmTrustedInstanceData, WasmTypeInfo,
};
use rt::offset_of;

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
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(map: Tagged<Map>, obj: TaggedHeapObject, v: *mut ObjectVisitor)
    where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, START_OFFSET, END_OFFSET, v);
    }

    #[inline]
    pub unsafe fn iterate_body_i32<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        Self::iterate_body::<ObjectVisitor>(map, obj, v);
    }
}

impl<ObjectVisitor: Copy, const START_OFFSET: i32, const END_OFFSET: i32>
    IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for FixedRangeBodyDescriptor<START_OFFSET, END_OFFSET>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FixedRangeBodyDescriptor::<START_OFFSET, END_OFFSET>::iterate_body_i32::<ObjectVisitor>(
            map,
            obj,
            object_size,
            v,
        )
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

pub const FIXED_BODY_DESCRIPTOR_SIZE_12: i32 = 12;

impl FixedBodyDescriptor<12, 16, 16> {
    pub const SIZE: i32 = 16;
}

pub const FIXED_BODY_DESCRIPTOR_SIZE_20: i32 = 20;

impl FixedBodyDescriptor<12, 24, 28> {
    pub const SIZE: i32 = 28;
}

impl FixedBodyDescriptor<32, 48, 48> {
    pub const SIZE: i32 = 48;
}

impl FixedBodyDescriptor<32, 76, 76> {
    pub const SIZE: i32 = 76;
}

pub const FIXED_BODY_DESCRIPTOR_SIZE_24: i32 = 24;

impl FixedBodyDescriptor<4, 32, 32> {
    pub const SIZE: i32 = 32;
}

impl FixedBodyDescriptor<4, 56, 56> {
    pub const SIZE: i32 = 56;
}

impl FixedBodyDescriptor<4, 8, 8> {
    pub const SIZE: i32 = 8;
}

impl<const START_OFFSET: i32, const END_OFFSET: i32, const SIZE: i32>
    FixedBodyDescriptor<START_OFFSET, END_OFFSET, SIZE>
{
    #[inline]
    pub unsafe fn size_of<const N: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { N }
}

impl<const START_OFFSET: i32, const END_OFFSET: i32, const SIZE: i32, const N: i32> SizeOf<N>
    for FixedBodyDescriptor<START_OFFSET, END_OFFSET, SIZE>
{
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FixedBodyDescriptor::<START_OFFSET, END_OFFSET, SIZE>::size_of::<N>(map, object)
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
    pub const START_OFFSET: i32 = 8;
}

impl<const START_OFFSET: i32> SuffixRangeBodyDescriptor<START_OFFSET> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, START_OFFSET, object_size, v);
    }
}

impl<ObjectVisitor: Copy, const START_OFFSET: i32>
    IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()> for SuffixRangeBodyDescriptor<START_OFFSET>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SuffixRangeBodyDescriptor::<START_OFFSET>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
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
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj,
            START_OFFSET,
            object_size,
            v,
        );
    }
}

impl<ObjectVisitor: Copy, const START_OFFSET: i32>
    IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for SuffixRangeWeakBodyDescriptor<START_OFFSET>
where
    BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SuffixRangeWeakBodyDescriptor::<START_OFFSET>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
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
    pub const SIZE: i32 = 12;
}

impl FixedWeakBodyDescriptor<16> {
    pub const SIZE: i32 = 16;
}

impl FixedWeakBodyDescriptor<8> {
    pub const SIZE: i32 = 8;
}

impl<const END_OFFSET: i32> FixedWeakBodyDescriptor<END_OFFSET> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj, 4, END_OFFSET, v,
        );
    }

    #[inline]
    pub unsafe fn size_of<const N: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { N }
}

impl<ObjectVisitor: Copy, const END_OFFSET: i32> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for FixedWeakBodyDescriptor<END_OFFSET>
where
    BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FixedWeakBodyDescriptor::<END_OFFSET>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const END_OFFSET: i32, const N: i32> SizeOf<N> for FixedWeakBodyDescriptor<END_OFFSET> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FixedWeakBodyDescriptor::<END_OFFSET>::size_of::<N>(map, object)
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
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        FixedRangeBodyDescriptor::<4, 32>::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v);
        FixedRangeBodyDescriptor::<32, N>::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of<const M: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        // The child should know its full size.
        FixedBodyDescriptor::<32, N, N>::size_of::<M>(map, object)
    }
}

impl<ObjectVisitor: Copy, const N: i32> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SubclassBodyDescriptor::<FixedBodyDescriptor<32, N, N>>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32, const M: i32> SizeOf<M> for SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        SubclassBodyDescriptor::<FixedBodyDescriptor<32, N, N>>::size_of::<M>(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStrongTrustedPointerBodyDescriptor<Base> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Base>,
}

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        FixedRangeBodyDescriptor::<8, 24>::iterate_body_i32::<ObjectVisitorForwarder>(map, obj, object_size, v);
        BodyDescriptorBase::iterate_trusted_pointer_i32_object_visitor_forwarder(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitTrustedPointer,
    {
        FixedRangeBodyDescriptor::<8, 24>::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v);
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ObjectVisitor, T>(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
        );
    }
}

impl<const N: i32> WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, N, N>> {
    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        FixedRangeBodyDescriptor::<8, N>::iterate_body_i32::<RecordMigratedSlotVisitor>(map, obj, object_size, v);
    }
}

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        FixedRangeBodyDescriptor::<8, 12>::iterate_body_i32::<ObjectVisitorForwarder>(map, obj, object_size, v);
        BodyDescriptorBase::iterate_trusted_pointer_i32_object_visitor_forwarder(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitTrustedPointer,
    {
        FixedRangeBodyDescriptor::<8, 12>::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v);
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ObjectVisitor, T>(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
        );
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor<8, 24, 24>>::iterate_body::<ObjectVisitor, T>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor<8, 12, 12>>::iterate_body::<ObjectVisitor, T>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl<const START_OFFSET: i32> FlexibleBodyDescriptor<START_OFFSET> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(object.arrow(), map)
    }
}

impl<const START_OFFSET: i32> SizeOf<0> for FlexibleBodyDescriptor<START_OFFSET> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FlexibleBodyDescriptor::<START_OFFSET>::size_of(map, object)
    }
}

pub trait VisitCppHeapPointer_2: Sized {
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot);
}

pub trait VisitCppHeapPointer: Sized {
    unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot);
}

impl BodyDescriptorBase {
    /// Treats all header and in-object fields in the range as tagged. Figures out
    /// dynamically whether the object has embedder fields and visits them
    /// accordingly (as tagged fields and as external pointers).
    #[inline]
    pub unsafe fn iterate_js_object_body_impl_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = Map::get_in_object_property_offset(map.arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                ExternalPointerSlotInvalidator::visit_cpp_heap_pointer(
                    v,
                    obj,
                    HeapObject::raw_cpp_heap_pointer_field(
                        obj.arrow(),
                        offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET),
                    ),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        Self: IteratePointers<ObjectVisitor> + IteratePointer<ObjectVisitor>,
        T: VisitCppHeapPointer,
    {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = Map::get_in_object_property_offset(map.arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                <Self as IteratePointer<ObjectVisitor>>::iterate_pointer(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
                    v as *mut T,
                    obj,
                    HeapObject::raw_cpp_heap_pointer_field(
                        obj.arrow(),
                        offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET),
                    ),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        Self: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitPointer + VisitCppHeapPointer_2,
    {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = Map::get_in_object_property_offset(map.arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer::<ObjectVisitor>(obj, offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET, v);
                <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
                    v,
                    obj,
                    HeapObject::raw_cpp_heap_pointer_field(
                        obj.arrow(),
                        offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET),
                    ),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    /// Treats all header and in-object fields in the range as tagged.
    #[inline]
    pub unsafe fn iterate_js_object_body_without_embedder_fields_impl<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        Self: IteratePointers<ObjectVisitor>,
    {
        // This body iteration assumes that there's no embedder fields.
        <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn iterate_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        if start_offset as usize == offset_of!(HeapObject, map) {
            <ObjectVisitor as VisitMapPointer>::visit_map_pointer(v, obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        <ObjectVisitor as VisitPointers>::visit_pointers(
            v,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_pointers_2<ObjectVisitor: Copy, T: Copy, U: Copy>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitMapPointer,
        U: VisitPointers_2,
    {
        if start_offset as usize == offset_of!(HeapObject, map) {
            <T as VisitMapPointer>::visit_map_pointer(v as *mut T, obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        <U as VisitPointers_2>::visit_pointers(
            v as *mut U,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_pointers_young_generation_marking_visitor<const N: i32>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            NewSpaceVisitor::<YoungGenerationMarkingVisitor<N>>::visit_map_pointer(
                v as *mut NewSpaceVisitor<YoungGenerationMarkingVisitor<N>>,
                obj,
            );
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        YoungGenerationMarkingVisitor::<N>::visit_pointers(
            v,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_pointer_2<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitPointer_2,
    {
        <T as VisitPointer_2>::visit_pointer(v as *mut T, obj, HeapObject::raw_field(obj.arrow(), offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer<ObjectVisitor: Copy>(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor)
    where
        ObjectVisitor: VisitPointer,
    {
        <ObjectVisitor as VisitPointer>::visit_pointer(v, obj, HeapObject::raw_field(obj.arrow(), offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitPointersCompressedMaybeObjectSlot,
    {
        <ObjectVisitor as VisitPointersCompressedMaybeObjectSlot>::visit_pointers(
            v,
            obj,
            HeapObject::raw_maybe_weak_field(obj.arrow(), start_offset),
            HeapObject::raw_maybe_weak_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_2<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitPointersCompressedMaybeObjectSlot_2,
    {
        <T as VisitPointersCompressedMaybeObjectSlot_2>::visit_pointers(
            v as *mut T,
            obj,
            HeapObject::raw_maybe_weak_field(obj.arrow(), start_offset),
            HeapObject::raw_maybe_weak_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitPointerCompressedMaybeObjectSlot_2,
    {
        <T as VisitPointerCompressedMaybeObjectSlot_2>::visit_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_maybe_weak_field(obj.arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitPointerCompressedMaybeObjectSlot,
    {
        <ObjectVisitor as VisitPointerCompressedMaybeObjectSlot>::visit_pointer(
            v,
            obj,
            HeapObject::raw_maybe_weak_field(obj.arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        visitors::ObjectVisitor::visit_custom_weak_pointers(
            v as *mut visitors::ObjectVisitor,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_ephemeron_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        visitors::ObjectVisitor::visit_ephemeron(
            v as *mut visitors::ObjectVisitor,
            obj,
            index,
            HeapObject::raw_field(obj.arrow(), key_offset),
            HeapObject::raw_field(obj.arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_ephemeron<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitEphemeron,
    {
        <ObjectVisitor as VisitEphemeron>::visit_ephemeron(
            v,
            obj,
            index,
            HeapObject::raw_field(obj.arrow(), key_offset),
            HeapObject::raw_field(obj.arrow(), value_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) {
        visitors::ObjectVisitor::visit_custom_weak_pointer(
            v as *mut visitors::ObjectVisitor,
            obj,
            HeapObject::raw_field(obj.arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) where
        T: VisitTrustedPointer,
    {
        <T as VisitTrustedPointer>::visit_trusted_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_trusted_pointer_field(obj.arrow(), offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer<T: Copy, ObjectVisitor: Copy, U: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) where
        U: VisitTrustedPointer,
    {
        <U as VisitTrustedPointer>::visit_trusted_pointer(
            v as *mut U,
            obj,
            TrustedPointerSlot::new::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_ptr<T: Copy, ObjectVisitor: Copy, U: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) where
        U: VisitTrustedPointer,
    {
        <U as VisitTrustedPointer>::visit_trusted_pointer(
            v as *mut U,
            obj,
            TrustedPointerSlot::from_ptr::<T, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member<T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitorForwarder::visit_trusted_pointer(v, obj, TrustedPointerSlot::new::<T, N>(member), mode);
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_object_visitor_forwarder_ptr<T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        ObjectVisitorForwarder::visit_trusted_pointer(v, obj, TrustedPointerSlot::from_ptr::<T, N>(member), mode);
    }

    #[inline]
    pub unsafe fn iterate_code_pointer<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        member: *mut CodePointerMember,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    ) where
        T: VisitTrustedPointer,
    {
        Self::iterate_trusted_pointer_ptr::<Code, ObjectVisitor, T, 13>(obj, member, v, mode);
    }

    #[inline]
    pub unsafe fn iterate_self_trusted_pointer<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: *mut ObjectVisitor,
    ) where
        T: VisitTrustedPointerTableEntry,
    {
        <T as VisitTrustedPointerTableEntry>::visit_trusted_pointer_table_entry(
            v as *mut T,
            obj,
            HeapObject::raw_trusted_pointer_field(
                obj.arrow(),
                offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
                tag_range,
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer_2<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitProtectedPointer,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        <T as VisitProtectedPointer>::visit_protected_pointer(
            v as *mut T,
            host,
            TrustedObject::raw_protected_pointer_field(host.arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitProtectedPointer_2,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        <ObjectVisitor as VisitProtectedPointer_2>::visit_protected_pointer(
            v,
            host,
            TrustedObject::raw_protected_pointer_field(host.arrow(), offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_js_dispatch_entry<ObjectVisitor: Copy, T: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitJsDispatchTableEntry,
    {
        let handle = JSDispatchHandle::new(HeapObject::relaxed_read_field(obj.arrow(), offset as usize));
        <T as VisitJsDispatchTableEntry>::visit_js_dispatch_table_entry(v as *mut T, obj, handle);
    }
}

pub trait IteratePointers<ObjectVisitor>: Sized {
    unsafe fn iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitor);
}

pub trait IteratePointer<ObjectVisitor>: Sized {
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ExternalPointerSlotInvalidator>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_js_object_body_impl_external_pointer_slot_invalidator);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<PromotedPageRecordMigratedSlotVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_js_object_body_impl::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ConcurrentMarkingVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_js_object_body_impl::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<MainMarkingVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_js_object_body_impl::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<SharedHeapObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_js_object_body_impl::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<RecordMigratedSlotVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ScavengerCopiedObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_js_object_body_impl::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ScavengerPromotedObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_js_object_body_impl::<ScavengerPromotedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitorForwarder>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_js_object_body_impl_2::<ObjectVisitorForwarder>);

impl<const N: i32> IterateJsObjectBodyImpl<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_2::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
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
const _: () = assert!(JSAPIObjectWithEmbedderSlots::HEADER_SIZE == JSSpecialObject::HEADER_SIZE);
const _: () = assert!(Internals::JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_HEADER_SIZE == JSSpecialObject::HEADER_SIZE);

impl JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Visit JSObject header.
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ExternalPointerSlotInvalidator::visit_cpp_heap_pointer(
            v,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitCppHeapPointer,
    {
        // Visit JSObject header.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitCppHeapPointer_2,
    {
        // Visit JSObject header.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
            v,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_tail<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        // Visit the tail of JSObject with possible embedder fields and in-object
        // properties. Note that embedder fields are processed in the JSObject base
        // class as there's other object hierarchies that contain embedder fields as
        // well.
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            Self::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_without_embedder_slots_tail<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        BodyDescriptorBase::iterate_js_object_body_without_embedder_fields_impl::<ObjectVisitor>(
            map,
            obj,
            N,
            object_size,
            v,
        );
    }

    pub const HEADER_SIZE: i32 = JSSpecialObject::HEADER_SIZE;
}

rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ExternalPointerSlotInvalidator>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<PromotedPageRecordMigratedSlotVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ConcurrentMarkingVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<MainMarkingVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<SharedHeapObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<RecordMigratedSlotVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<RecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerCopiedObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerPromotedObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_jsapi_object_with_embedder_slots_header::<ScavengerPromotedObjectVisitor, ObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitorForwarder>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_jsapi_object_with_embedder_slots_header_2::<ObjectVisitorForwarder>);

impl<const N: i32> IterateJsapiObjectWithEmbedderSlotsHeader<YoungGenerationMarkingVisitor<N>>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_2::<
            YoungGenerationMarkingVisitor<N>,
        >(map, obj, object_size, v)
    }
}

pub trait IterateJsObjectBodyImpl<ObjectVisitor>: Sized {
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSAPIObjectWithEmbedderSlotsBodyDescriptor {
    pub _empty: u8,
}

impl JSAPIObjectWithEmbedderSlotsBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_tail::<
            ObjectVisitor,
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

pub trait IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>: Sized {
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    );
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor> for JSAPIObjectWithEmbedderSlotsBodyDescriptor
where
    JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
        IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        JSAPIObjectWithEmbedderSlotsBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(JSAPIObjectWithEmbedderSlotsBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGlobalProxyBodyDescriptor {
    pub _empty: u8,
}

impl JSGlobalProxyBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_tail::<
            ObjectVisitor,
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor> for JSGlobalProxyBodyDescriptor
where
    JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
        IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        JSGlobalProxyBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(JSGlobalProxyBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapExternalObjectBodyDescriptor {
    pub _empty: u8,
}

impl CppHeapExternalObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitCppHeapPointer_2,
    {
        <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
            v,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitCppHeapPointer,
    {
        <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32,
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CppHeapExternalObject::HEADER_SIZE }
}

pub trait VisitPointers: Sized {
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    );
}

pub trait VisitPointers_2: Sized {
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    );
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_pointers_object_visitor(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            ObjectVisitor::dyn_visit_map_pointer(v, obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        ObjectVisitor::visit_pointers(
            v,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }
}

rt::forward!(BodyDescriptorBase as IteratePointers<PromotedPageRecordMigratedSlotVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_pointers::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointers<SharedHeapObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_pointers::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointers<ObjectVisitorForwarder>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_pointers::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IteratePointers<RecordMigratedSlotVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_pointers::<RecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointers<ConcurrentMarkingVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_pointers_2::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IteratePointers<MainMarkingVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_pointers_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IteratePointers<ScavengerCopiedObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_pointers_2::<ScavengerCopiedObjectVisitor, NewSpaceVisitor<ScavengerCopiedObjectVisitor>, ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>);
rt::forward!(BodyDescriptorBase as IteratePointers<ScavengerPromotedObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_pointers_2::<ScavengerPromotedObjectVisitor, NewSpaceVisitor<ScavengerPromotedObjectVisitor>, ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>);
rt::forward!(BodyDescriptorBase as IteratePointers<ObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitor) = Self::iterate_pointers_object_visitor);

impl<const N: i32> IteratePointers<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor::<N>(obj, start_offset, end_offset, v)
    }
}

pub trait VisitPointer: Sized {
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot);
}

pub trait VisitPointer_2: Sized {
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedObjectSlot);
}

rt::forward!(BodyDescriptorBase as IteratePointer<ExternalPointerSlotInvalidator>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<ConcurrentMarkingVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_pointer_2::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IteratePointer<MainMarkingVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_pointer_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IteratePointer<ScavengerCopiedObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_pointer_2::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<ScavengerPromotedObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_pointer_2::<ScavengerPromotedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<PromotedPageRecordMigratedSlotVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_pointer::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<SharedHeapObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_pointer::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<ObjectVisitorForwarder>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_pointer::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IteratePointer<RecordMigratedSlotVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_pointer::<RecordMigratedSlotVisitor>);

impl<const N: i32> IteratePointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut YoungGenerationMarkingVisitor<N>) {
        BodyDescriptorBase::iterate_pointer::<YoungGenerationMarkingVisitor<N>>(obj, offset, v)
    }
}

pub trait VisitPointersCompressedMaybeObjectSlot: Sized {
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    );
}

pub trait VisitPointersCompressedMaybeObjectSlot_2: Sized {
    unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    );
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<PromotedPageRecordMigratedSlotVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_maybe_weak_pointers::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<SharedHeapObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_maybe_weak_pointers::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitorForwarder>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_maybe_weak_pointers::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<RecordMigratedSlotVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_maybe_weak_pointers::<RecordMigratedSlotVisitor>);

impl<const N: i32> IterateMaybeWeakPointers<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<YoungGenerationMarkingVisitor<N>>(
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ConcurrentMarkingVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_maybe_weak_pointers_2::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<MainMarkingVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_maybe_weak_pointers_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ScavengerCopiedObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_maybe_weak_pointers_2::<ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ScavengerPromotedObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_maybe_weak_pointers_2::<ScavengerPromotedObjectVisitor, ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>);

pub trait VisitPointerCompressedMaybeObjectSlot: Sized {
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot);
}

pub trait VisitPointerCompressedMaybeObjectSlot_2: Sized {
    unsafe fn visit_pointer(this: *mut Self, host: TaggedHeapObject, p: CompressedMaybeObjectSlot);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) {
        ObjectVisitor::dyn_visit_pointer_compressed_maybe_object_slot(
            v,
            obj,
            HeapObject::raw_maybe_weak_field(obj.arrow(), offset),
        );
    }
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ExternalPointerSlotInvalidator>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_maybe_weak_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ConcurrentMarkingVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_maybe_weak_pointer::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<MainMarkingVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_maybe_weak_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ScavengerCopiedObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_maybe_weak_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ScavengerPromotedObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_maybe_weak_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_maybe_weak_pointer_2::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<SharedHeapObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_maybe_weak_pointer_2::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitorForwarder>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_maybe_weak_pointer_2::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<RecordMigratedSlotVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_maybe_weak_pointer_2::<RecordMigratedSlotVisitor>);

impl<const N: i32> IterateMaybeWeakPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut YoungGenerationMarkingVisitor<N>) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<YoungGenerationMarkingVisitor<N>>(obj, offset, v)
    }
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) = Self::iterate_maybe_weak_pointer_object_visitor);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_custom_weak_pointers_object_visitor_forwarder(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::visit_custom_weak_pointers(
            v,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
    }
}

pub trait VisitEphemeron: Sized {
    unsafe fn visit_ephemeron(
        this: *mut Self,
        host: TaggedHeapObject,
        index: i32,
        key: CompressedObjectSlot,
        value: CompressedObjectSlot,
    );
}

rt::forward!(BodyDescriptorBase as IterateEphemeron<ExternalPointerSlotInvalidator>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_ephemeron_2::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<SharedHeapObjectVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_ephemeron_2::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<ObjectVisitorForwarder>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_ephemeron::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<RecordMigratedSlotVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_ephemeron::<RecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<ScavengerPromotedObjectVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_ephemeron::<ScavengerPromotedObjectVisitor>);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_custom_weak_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::visit_custom_weak_pointer(v, obj, HeapObject::raw_field(obj.arrow(), offset));
    }
}

pub trait VisitTrustedPointer: Sized {
    unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    );
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) {
        ObjectVisitorForwarder::visit_trusted_pointer(
            v,
            obj,
            HeapObject::raw_trusted_pointer_field(obj.arrow(), offset, tag_range),
            mode,
        );
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ExternalPointerSlotInvalidator, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ExternalPointerSlotInvalidator,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, ExternalPointerSlotInvalidator, ObjectVisitor, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, PromotedPageRecordMigratedSlotVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, PromotedPageRecordMigratedSlotVisitor, ObjectVisitor, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ConcurrentMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ConcurrentMarkingVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<
            T,
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
            N,
        >(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, MainMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut MainMarkingVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, SharedHeapObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut SharedHeapObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, SharedHeapObjectVisitor, ObjectVisitor, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ScavengerCopiedObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ScavengerCopiedObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, ScavengerCopiedObjectVisitor, ObjectVisitor, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ScavengerPromotedObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ScavengerPromotedObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, ScavengerPromotedObjectVisitor, ObjectVisitor, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: i32, const M: u16> IterateTrustedPointer<T, YoungGenerationMarkingVisitor<N>, M>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut YoungGenerationMarkingVisitor<N>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, YoungGenerationMarkingVisitor<N>, ObjectVisitor, M>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ObjectVisitorForwarder, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member::<T, N>(
            obj, member, v, mode,
        )
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_code_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        member: *mut CodePointerMember,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        Self::iterate_trusted_pointer_object_visitor_forwarder_ptr::<Code, 13>(obj, member, v, mode);
    }
}

rt::forward!(BodyDescriptorBase as IterateCodePointer<ExternalPointerSlotInvalidator>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut ExternalPointerSlotInvalidator, mode: TrustedPointerMode) = Self::iterate_code_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<PromotedPageRecordMigratedSlotVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut PromotedPageRecordMigratedSlotVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<ConcurrentMarkingVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut ConcurrentMarkingVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<MainMarkingVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut MainMarkingVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<SharedHeapObjectVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut SharedHeapObjectVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<ScavengerCopiedObjectVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut ScavengerCopiedObjectVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCodePointer<ScavengerPromotedObjectVisitor>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut ScavengerPromotedObjectVisitor, mode: TrustedPointerMode) = Self::iterate_code_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>);

impl<const N: i32> IterateCodePointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut CodePointerMember,
        v: *mut YoungGenerationMarkingVisitor<N>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<YoungGenerationMarkingVisitor<N>, ObjectVisitor>(
            obj, member, v, mode,
        )
    }
}

rt::forward!(BodyDescriptorBase as IterateCodePointer<ObjectVisitorForwarder>: iterate_code_pointer(obj: TaggedHeapObject, member: *mut CodePointerMember, v: *mut ObjectVisitorForwarder, mode: TrustedPointerMode) = Self::iterate_code_pointer_object_visitor_forwarder);

pub trait VisitTrustedPointerTableEntry: Sized {
    unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_self_trusted_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::visit_trusted_pointer_table_entry(
            v,
            obj,
            HeapObject::raw_trusted_pointer_field(
                obj.arrow(),
                offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
                tag_range,
            ),
        );
    }
}

rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ExternalPointerSlotInvalidator>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_self_trusted_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_self_trusted_pointer::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ConcurrentMarkingVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut ConcurrentMarkingVisitor) = Self::iterate_self_trusted_pointer::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<MainMarkingVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut MainMarkingVisitor) = Self::iterate_self_trusted_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<SharedHeapObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut SharedHeapObjectVisitor) = Self::iterate_self_trusted_pointer::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ScavengerCopiedObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_self_trusted_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ScavengerPromotedObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_self_trusted_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>);

impl<const N: i32> IterateSelfTrustedPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<YoungGenerationMarkingVisitor<N>, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitorForwarder>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: *mut ObjectVisitorForwarder) = Self::iterate_self_trusted_pointer_object_visitor_forwarder);

pub trait VisitProtectedPointer_2: Sized {
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot);
}

pub trait VisitProtectedPointer: Sized {
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_protected_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        ObjectVisitor::dyn_visit_protected_pointer(
            v,
            host,
            TrustedObject::raw_protected_pointer_field(host.arrow(), offset),
        );
    }
}

rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ExternalPointerSlotInvalidator>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_protected_pointer_2::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ConcurrentMarkingVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_protected_pointer_2::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<MainMarkingVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) = Self::iterate_protected_pointer_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<SharedHeapObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_protected_pointer_2::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ScavengerCopiedObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_protected_pointer_2::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ScavengerPromotedObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_protected_pointer_2::<ScavengerPromotedObjectVisitor, ObjectVisitor>);

impl<const N: i32> IterateProtectedPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut YoungGenerationMarkingVisitor<N>) {
        BodyDescriptorBase::iterate_protected_pointer_2::<YoungGenerationMarkingVisitor<N>, ObjectVisitor>(
            obj, offset, v,
        )
    }
}

rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ObjectVisitorForwarder>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_protected_pointer::<ObjectVisitorForwarder>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<RecordMigratedSlotVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_protected_pointer::<RecordMigratedSlotVisitor>);

pub trait VisitJsDispatchTableEntry: Sized {
    unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let handle = JSDispatchHandle::new(HeapObject::relaxed_read_field(obj.arrow(), offset as usize));
        ObjectVisitorForwarder::visit_js_dispatch_table_entry(v, obj, handle);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberBodyDescriptor {
    pub _empty: u8,
}

impl HeapNumberBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<HeapNumber>() as i32 }
}

rt::forward!(HeapNumberBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumberBodyDescriptor {
    pub _empty: u8,
}

impl UninitializedHeapNumberBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<UninitializedHeapNumber>() as i32
    }
}

rt::forward!(UninitializedHeapNumberBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedWrapperBodyDescriptor {
    pub _empty: u8,
}

impl HashSeedWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<HashSeedWrapper>() as i32 }
}

rt::forward!(HashSeedWrapperBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeTypeBodyDescriptor {
    pub _empty: u8,
}

rt::forward!(TurboshaftWord32RangeTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

impl TurboshaftWord32RangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        size_of::<TurboshaftWord32RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64RangeTypeBodyDescriptor {
    pub _empty: u8,
}

rt::forward!(TurboshaftWord64RangeTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

impl TurboshaftWord64RangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        size_of::<TurboshaftWord64RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64RangeTypeBodyDescriptor {
    pub _empty: u8,
}

rt::forward!(TurboshaftFloat64RangeTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

impl TurboshaftFloat64RangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        size_of::<TurboshaftFloat64RangeType>() as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32SetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord32SetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftWord32SetType::size_for(TurboshaftWord32SetType::set_size(
            unchecked_cast_heap_object::<Tagged<TurboshaftWord32SetType>>(obj).arrow(),
        ) as i32)
    }
}

rt::forward!(TurboshaftWord32SetTypeBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64SetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord64SetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftWord64SetType::size_for(TurboshaftWord64SetType::set_size(
            unchecked_cast_heap_object::<Tagged<TurboshaftWord64SetType>>(obj).arrow(),
        ) as i32)
    }
}

rt::forward!(TurboshaftWord64SetTypeBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64SetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftFloat64SetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftFloat64SetType::size_for(TurboshaftFloat64SetType::set_size(
            unchecked_cast_heap_object::<Tagged<TurboshaftFloat64SetType>>(obj).arrow(),
        ) as i32)
    }
}

rt::forward!(TurboshaftFloat64SetTypeBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanBitsetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanBitsetType>() as i32 }
}

rt::forward!(TurbofanBitsetTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanRangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanRangeType>() as i32 }
}

rt::forward!(TurbofanRangeTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanOtherNumberConstantTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanOtherNumberConstantTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        size_of::<TurbofanOtherNumberConstantType>() as i32
    }
}

rt::forward!(TurbofanOtherNumberConstantTypeBodyDescriptor as SizeOf<0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSObjectBodyDescriptor {
    pub _empty: u8,
}

impl JSObjectBodyDescriptor {
    pub const START_OFFSET: i32 = offset_of!(JSReceiver, properties_or_hash) as i32;

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            Self::START_OFFSET,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor> for JSObjectBodyDescriptor
where
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        JSObjectBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(JSObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastBodyDescriptor {
    pub _empty: u8,
}

impl FastBodyDescriptor {
    pub const START_OFFSET: i32 = offset_of!(JSReceiver, properties_or_hash) as i32;

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::START_OFFSET,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor> for FastBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FastBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(FastBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDateBodyDescriptor {
    pub _empty: u8,
}

impl JSDateBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            offset_of!(JSDate, year) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSDate, base.base.properties_or_hash) as i32,
            offset_of!(JSDate, value) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            offset_of!(JSDate, year) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSDateBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSDateBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSDateBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSDateBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSDateBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpBodyDescriptor {
    pub _empty: u8,
}

impl JSRegExpBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let regexp = unchecked_cast_heap_object::<Tagged<JSRegExp>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<
            RegExpData,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { REGEXP_DATA_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*regexp.arrow()).data, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(JSRegExp, flags) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            JSRegExp::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>
            + IteratePointer<ObjectVisitor>
            + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        let regexp = unchecked_cast_heap_object::<Tagged<JSRegExp>>(obj);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>>::iterate_trusted_pointer(obj, &raw mut (*regexp.arrow()).data, v, TrustedPointerMode::Strong);
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(JSRegExp, flags) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            JSRegExp::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(obj, offset_of!(JSRegExp, flags) as i32, v);
        BodyDescriptorBase::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            JSRegExp::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

pub trait IterateTrustedPointer<T, ObjectVisitor, const N: u16>: Sized {
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    );
}

rt::forward!(JSRegExpBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSRegExpBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(JSRegExpBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpDataBodyDescriptor {
    pub _empty: u8,
}

impl RegExpDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(RegExpData, original_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(RegExpData, escaped_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(RegExpData, wrapper) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(RegExpData, original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(RegExpData, escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(RegExpData, wrapper) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<RegExpData>() as i32 }
}

pub trait IterateSelfTrustedPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: *mut ObjectVisitor,
    );
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for RegExpDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        RegExpDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(RegExpDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpDataBodyDescriptor {
    pub _empty: u8,
}

impl AtomRegExpDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(AtomRegExpData, base.original_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(AtomRegExpData, base.wrapper) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(AtomRegExpData, pattern) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(AtomRegExpData, base.wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(AtomRegExpData, pattern) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<AtomRegExpData>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for AtomRegExpDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AtomRegExpDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(AtomRegExpDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpDataBodyDescriptor {
    pub _empty: u8,
}

impl IrRegExpDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IterateCodePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(IrRegExpData, base.original_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(IrRegExpData, base.escaped_source) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(IrRegExpData, base.wrapper) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(IrRegExpData, capture_name_map) as i32,
            v,
        );
        <BodyDescriptorBase as IterateCodePointer<ObjectVisitor>>::iterate_code_pointer(
            obj,
            &raw mut (*trusted_cast::<TaggedHeapObject, Tagged<IrRegExpData>, IrRegExpData, HeapObject>(obj).arrow())
                .latin1_code,
            v,
            TrustedPointerMode::Strong,
        );
        <BodyDescriptorBase as IterateCodePointer<ObjectVisitor>>::iterate_code_pointer(
            obj,
            &raw mut (*trusted_cast::<TaggedHeapObject, Tagged<IrRegExpData>, IrRegExpData, HeapObject>(obj).arrow())
                .uc16_code,
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, base.original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, base.escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, base.wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(IrRegExpData, capture_name_map) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<IrRegExpData>() as i32 }
}

pub trait IterateCodePointer<ObjectVisitor>: Sized {
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut CodePointerMember,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    );
}

pub trait IterateProtectedPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for IrRegExpDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>
        + IterateCodePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        IrRegExpDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(IrRegExpDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpDataWrapperBodyDescriptor {
    pub _empty: u8,
}

impl RegExpDataWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>,
    {
        <BodyDescriptorBase as IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>>::iterate_trusted_pointer(obj, &raw mut (*cast::<TaggedHeapObject, Tagged<RegExpDataWrapper>, RegExpDataWrapper, HeapObject>(obj).arrow()).data, v, TrustedPointerMode::Strong);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<RegExpDataWrapper>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for RegExpDataWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        RegExpDataWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(RegExpDataWrapperBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

/// ScopeInfo's GC-visible tagged region starts at kFirstTaggedSlotOffset
/// (after the non-tagged flags + optional padding header) and runs to
/// the end of the variable-length tail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeInfoBodyDescriptor {
    pub _empty: u8,
}

impl ScopeInfoBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ScopeInfo::allocated_size(unchecked_cast_heap_object::<Tagged<ScopeInfo>>(raw_object).arrow())
    }
}

rt::forward!(ScopeInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

/// FeedbackVector has three strong header slots (shared_function_info,
/// closure_feedback_cell_array, parent_feedback_cell) followed by a
/// variable-length maybe-weak tail of feedback slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorBodyDescriptor {
    pub _empty: u8,
}

impl FeedbackVectorBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(FeedbackVector, shared_function_info) as i32,
            FeedbackVector::HEADER_SIZE,
            v,
        );
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj,
            FeedbackVector::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        FeedbackVector::size_for(*SafeHeapObjectSize::value_move(&mut FeedbackVector::length(
            unchecked_cast_heap_object::<Tagged<FeedbackVector>>(obj).arrow(),
        )) as i32)
    }
}

pub trait IterateMaybeWeakPointers<ObjectVisitor>: Sized {
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitor,
    );
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for FeedbackVectorBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FeedbackVectorBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(FeedbackVectorBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

/// DescriptorArray has a strong enum_cache header slot followed by a
/// variable-length tail of (key, details, value) triples. Within each entry
/// key and details are always strong; only the value slot may hold a weak
/// reference to a Map.
/// Note: the marking visitor (see MarkingVisitorBase::visit_descriptor_array)
/// bypasses this BodyDescriptor's IterateBody for incremental marking; this
/// descriptor is still used by other paths (size queries, non-incremental
/// visitors).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayBodyDescriptor {
    pub _empty: u8,
}

impl DescriptorArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(DescriptorArray, enum_cache) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::offset_of_descriptor_at(i);
            BodyDescriptorBase::iterate_maybe_weak_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(
                obj,
                entry_offset.wrapping_add(DescriptorArray::ENTRY_VALUE_OFFSET),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase:
            IteratePointer<ObjectVisitor> + IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(DescriptorArray, enum_cache) as i32,
            v,
        );
        let nof_all_descriptors = DescriptorArray::number_of_all_descriptors(
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).arrow(),
        ) as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::offset_of_descriptor_at(i);
            <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
                obj,
                entry_offset + DescriptorArray::ENTRY_KEY_OFFSET,
                entry_offset.wrapping_add(DescriptorArray::ENTRY_VALUE_OFFSET),
                v,
            );
            <BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitor>>::iterate_maybe_weak_pointer(
                obj,
                entry_offset.wrapping_add(DescriptorArray::ENTRY_VALUE_OFFSET),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        DescriptorArray::size_for(DescriptorArray::number_of_all_descriptors(
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).arrow(),
        ) as i32)
    }
}

pub trait IterateMaybeWeakPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for DescriptorArrayBodyDescriptor
where
    BodyDescriptorBase:
        IteratePointer<ObjectVisitor> + IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DescriptorArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(DescriptorArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCellBodyDescriptor {
    pub _empty: u8,
}
const _: () =
    assert!(WeakCellBodyDescriptor::UNREGISTER_TOKEN_OFFSET == WeakCellBodyDescriptor::TARGET_OFFSET + TAGGED_SIZE);

impl WeakCellBodyDescriptor {
    pub const TARGET_OFFSET: i32 = offset_of!(WeakCell, target) as i32;

    pub const UNREGISTER_TOKEN_OFFSET: i32 = offset_of!(WeakCell, unregister_token) as i32;

    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>(obj, Self::TARGET_OFFSET, v);
        BodyDescriptorBase::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>(
            obj,
            Self::UNREGISTER_TOKEN_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            Self::TARGET_OFFSET,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer::<ObjectVisitor>(obj, Self::TARGET_OFFSET, v);
        BodyDescriptorBase::iterate_custom_weak_pointer::<ObjectVisitor>(obj, Self::UNREGISTER_TOKEN_OFFSET, v);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::UNREGISTER_TOKEN_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            size_of::<HeapObject>() as i32,
            Self::TARGET_OFFSET,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer_object_visitor_forwarder(obj, Self::TARGET_OFFSET, v);
        BodyDescriptorBase::iterate_custom_weak_pointer_object_visitor_forwarder(obj, Self::UNREGISTER_TOKEN_OFFSET, v);
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            Self::UNREGISTER_TOKEN_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WeakCellBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WeakCellBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WeakCellBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWeakRefBodyDescriptor {
    pub _empty: u8,
}

impl JSWeakRefBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            (offset_of!(JSWeakRef, target) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash) as i32,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer::<ObjectVisitor>(obj, offset_of!(JSWeakRef, target) as i32, v);
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            (offset_of!(JSWeakRef, target) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash) as i32,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer_object_visitor_forwarder(
            obj,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl_2::<ObjectVisitorForwarder>(
            map,
            obj,
            (offset_of!(JSWeakRef, target) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSWeakRefBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSWeakRefBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(JSWeakRefBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyBodyDescriptor {
    pub _empty: u8,
}

impl JSProxyBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // Iterate properties_or_hash, target, handler; skip non-tagged flags.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSProxy, base.properties_or_hash) as i32,
            offset_of!(JSProxy, flags) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<JSProxy>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for JSProxyBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        JSProxyBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(JSProxyBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFinalizationRegistryBodyDescriptor {
    pub _empty: u8,
}

impl JSFinalizationRegistryBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer::<ObjectVisitor>(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointer_object_visitor_forwarder(
            obj,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl_2::<ObjectVisitorForwarder>(
            map,
            obj,
            (offset_of!(JSFinalizationRegistry, next_dirty) as i32).wrapping_add(TAGGED_SIZE),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(JSFinalizationRegistryBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationSiteBodyDescriptor {
    pub _empty: u8,
}
const _: () = assert!(AllocationSiteBodyDescriptor::END_OFFSET as usize == size_of::<AllocationSite>());

impl AllocationSiteBodyDescriptor {
    pub const START_OFFSET: i32 = size_of::<HeapObject>() as i32;

    pub const END_OFFSET: i32 = (offset_of!(AllocationSite, dependent_code) as i32).wrapping_add(TAGGED_SIZE);

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::START_OFFSET,
            Self::END_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<AllocationSite>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for AllocationSiteBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AllocationSiteBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(AllocationSiteBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFunctionBodyDescriptor {
    pub _empty: u8,
}

impl JSFunctionBodyDescriptor {
    pub const START_OFFSET: i32 = JSObjectBodyDescriptor::START_OFFSET;

    pub const DISPATCH_HANDLE_OFFSET: i32 = offset_of!(JSFunction, dispatch_handle) as i32;

    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::iterate_js_dispatch_entry::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            Self::DISPATCH_HANDLE_OFFSET,
            v,
        );
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            Self::DISPATCH_HANDLE_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
        T: VisitJsDispatchTableEntry,
    {
        // Iterate JSFunction header fields up to dispatch handle field.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::START_OFFSET,
            Self::DISPATCH_HANDLE_OFFSET,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<ObjectVisitor, T>(obj, Self::DISPATCH_HANDLE_OFFSET, v);
        // Iterate rest of the header fields and JSObject body.
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            Self::DISPATCH_HANDLE_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            Self::START_OFFSET,
            Self::DISPATCH_HANDLE_OFFSET,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry_object_visitor_forwarder(obj, Self::DISPATCH_HANDLE_OFFSET, v);
        // Iterate rest of the header fields and JSObject body.
        BodyDescriptorBase::iterate_js_object_body_impl_2::<ObjectVisitorForwarder>(
            map,
            obj,
            Self::DISPATCH_HANDLE_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSFunctionBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor, ObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor, ObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor, ObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>, ObjectVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(JSFunctionBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(JSFunctionBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferBodyDescriptor {
    pub _empty: u8,
}

impl JSArrayBufferBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitPointersCompressedMaybeObjectSlot,
    {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            ObjectVisitor,
            visitors::ObjectVisitor,
        >(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers::<ObjectVisitor>(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy, U: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
        T: VisitCppHeapPointer,
        U: VisitExternalPointer,
    {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            ObjectVisitor,
            T,
        >(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <U as VisitExternalPointer>::visit_external_pointer(
            v as *mut U,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitCppHeapPointer_2 + VisitPointersCompressedMaybeObjectSlot + VisitExternalPointer_2,
    {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_2::<
            ObjectVisitor,
        >(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers::<ObjectVisitor>(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

pub trait VisitExternalPointer_2: Sized {
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot);
}

pub trait VisitExternalPointer: Sized {
    unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot);
}

rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body_3::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_3::<RecordMigratedSlotVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor, ObjectVisitor, ObjectVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor, ObjectVisitor, ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor, ObjectVisitor, ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body_2::<ObjectVisitorForwarder>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_2::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSArrayBufferBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArrayBufferViewBodyDescriptor {
    pub _empty: u8,
}

impl JSArrayBufferViewBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator(map, obj, object_size, v);
        // buffer is the single strong tagged field.
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSObject with wrapper field.
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        // buffer is the single strong tagged field.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSArrayBufferView, buffer) as i32,
            (offset_of!(JSArrayBufferView, buffer) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedArrayBodyDescriptor {
    pub _empty: u8,
}

impl JSTypedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v);
        // JSTypedArray: base_pointer is the only tagged field (raw_length and
        // external_pointer are raw).
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v);
        // JSTypedArray: base_pointer is the only tagged field (raw_length and
        // external_pointer are raw).
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSTypedArray, base_pointer) as i32,
            (offset_of!(JSTypedArray, base_pointer) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSTypedArray::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSTypedArrayBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataViewOrRabGsabDataViewBodyDescriptor {
    pub _empty: u8,
}

impl JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSDataViewOrRabGsabDataView::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSExternalObjectBodyDescriptor {
    pub _empty: u8,
}

impl JSExternalObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*external.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*external.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitExternalPointer_2,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*external.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body_3::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_3::<RecordMigratedSlotVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor, ObjectVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor, ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body_2::<ObjectVisitorForwarder>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_2::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSExternalObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForeignBodyDescriptor {
    pub _empty: u8,
}

impl ForeignBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitExternalPointer_2,
    {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*foreign.arrow()).foreign_address, tag_range),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitExternalPointer,
    {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*foreign.arrow()).foreign_address, tag_range),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<Foreign>() as i32 }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for ForeignBodyDescriptor
where
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ForeignBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(ForeignBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBaseBodyDescriptor {
    pub _empty: u8,
}

impl CppGCManagedBaseBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitCppHeapPointer_2,
    {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
            v,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(&raw mut (*managed.arrow()).cpp_gc_wrapper),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitCppHeapPointer,
    {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
            v as *mut T,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(&raw mut (*managed.arrow()).cpp_gc_wrapper),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CppGCManagedBase::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for CppGCManagedBaseBodyDescriptor
where
    T: VisitCppHeapPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        CppGCManagedBaseBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(CppGCManagedBaseBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImplBodyDescriptor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy> SmallOrderedHashTableImplBodyDescriptor<Derived> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        SmallOrderedHashTableImpl<Derived>: PaddingOffset + NumberOfBuckets_2 + DataTableSizeFor,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let table = cast::<TaggedHeapObject, Tagged<Derived>, Derived, HeapObject>(obj);
        let start_offset = SmallOrderedHashTableImpl::<Derived>::data_table_start_offset();
        let end_offset = SmallOrderedHashTableImpl::<Derived>::get_buckets_start_offset(
            table.arrow() as *const SmallOrderedHashTableImpl<Derived>
        );
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32
    where
        SmallOrderedHashTableImpl<Derived>: DataTableSizeFor + PaddingOffset + NumberOfBuckets_2,
    {
        let table = cast::<TaggedHeapObject, Tagged<Derived>, Derived, HeapObject>(obj);
        SmallOrderedHashTableImpl::<Derived>::size_for(SmallOrderedHashTableImpl::<Derived>::capacity(
            table.arrow() as *const SmallOrderedHashTableImpl<Derived>
        ))
    }
}

impl<ObjectVisitor: Copy, Derived: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for SmallOrderedHashTableImplBodyDescriptor<Derived>
where
    SmallOrderedHashTableImpl<Derived>: PaddingOffset + NumberOfBuckets_2 + DataTableSizeFor,
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SmallOrderedHashTableImplBodyDescriptor::<Derived>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl<Derived: Copy> SizeOf<0> for SmallOrderedHashTableImplBodyDescriptor<Derived>
where
    SmallOrderedHashTableImpl<Derived>: DataTableSizeFor + PaddingOffset + NumberOfBuckets_2,
{
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        SmallOrderedHashTableImplBodyDescriptor::<Derived>::size_of(map, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryBodyDescriptor {
    pub _empty: u8,
}

impl SwissNameDictionaryBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let table = unchecked_cast_heap_object::<Tagged<SwissNameDictionary>>(obj);
        let start_offset = SwissNameDictionary::meta_table_pointer_offset() as i32;
        let end_offset =
            SwissNameDictionary::data_table_end_offset(SwissNameDictionary::capacity(table.arrow())) as i32;
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        let table = unchecked_cast_heap_object::<Tagged<SwissNameDictionary>>(obj);
        SwissNameDictionary::size_for(SwissNameDictionary::capacity(table.arrow())) as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for SwissNameDictionaryBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SwissNameDictionaryBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(SwissNameDictionaryBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArrayBodyDescriptor {
    pub _empty: u8,
}

impl ByteArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        <PrimitiveArrayBase<ByteArray, u8>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<ByteArray>>(obj).arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
        )
    }
}

rt::forward!(ByteArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedByteArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedByteArray>>(obj).arrow()
                as *const PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        )
    }
}

rt::forward!(TrustedByteArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBodyDescriptor {
    pub _empty: u8,
}

impl BytecodeArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(BYTECODE_ARRAY_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(BytecodeArray, wrapper) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(BytecodeArray, source_position_table) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(BytecodeArray, handler_table) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(BytecodeArray, constant_pool) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(BytecodeArray, wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(BytecodeArray, source_position_table) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(BytecodeArray, handler_table) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(BytecodeArray, constant_pool) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: Tagged<BytecodeArray>) -> i32 {
        BytecodeArray::size_for(BytecodeArray::length_with_tag(obj.arrow(), ACQUIRE_LOAD))
    }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor> for BytecodeArrayBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        BytecodeArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(BytecodeArrayBodyDescriptor as SizeOfWithObj<BytecodeArray>: size_of_(map: Tagged<Map>, obj: Tagged<BytecodeArray>) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeWrapperBodyDescriptor {
    pub _empty: u8,
}

impl BytecodeWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateTrustedPointer<BytecodeArray, ObjectVisitor, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>,
    {
        let wrapper = unchecked_cast_heap_object::<Tagged<BytecodeWrapper>>(obj);
        <BodyDescriptorBase as IterateTrustedPointer<
            BytecodeArray,
            ObjectVisitor,
            { BYTECODE_ARRAY_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, &raw mut (*wrapper.arrow()).bytecode, v, TrustedPointerMode::Strong);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<BytecodeWrapper>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for BytecodeWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<BytecodeArray, ObjectVisitor, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        BytecodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(BytecodeWrapperBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBodyDescriptor {
    pub _empty: u8,
}

impl BigIntBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        BigInt::size_for(BigIntBase::length_with_acquire_load_tag(
            unchecked_cast_heap_object::<Tagged<BigInt>>(obj).arrow() as *const BigIntBase,
            ACQUIRE_LOAD,
        )) as i32
    }
}

rt::forward!(BigIntBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArrayBodyDescriptor {
    pub _empty: u8,
}

impl FixedDoubleArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        <PrimitiveArrayBase<FixedDoubleArray, f64>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<FixedDoubleArray>>(obj).arrow()
                as *const PrimitiveArrayBase<FixedDoubleArray, f64>,
        )
    }
}

rt::forward!(FixedDoubleArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadataBodyDescriptor {
    pub _empty: u8,
}

impl FeedbackMetadataBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        FeedbackMetadata::allocated_size(unchecked_cast_heap_object::<Tagged<FeedbackMetadata>>(obj).arrow())
    }
}

rt::forward!(FeedbackMetadataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreparseDataBodyDescriptor {
    pub _empty: u8,
}

impl PreparseDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let data = unchecked_cast_heap_object::<Tagged<PreparseData>>(obj);
        let start_offset = PreparseData::children_start_offset(data.arrow());
        let end_offset =
            start_offset.wrapping_add(PreparseData::children_length(data.arrow()).wrapping_mul(TAGGED_SIZE));
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        let data = unchecked_cast_heap_object::<Tagged<PreparseData>>(obj);
        PreparseData::size_for(PreparseData::data_length(data.arrow()), PreparseData::children_length(data.arrow()))
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for PreparseDataBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        PreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(PreparseDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterDataBodyDescriptor {
    pub _empty: u8,
}

impl InterpreterDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(INTERPRETER_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(InterpreterData, bytecode_array) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(InterpreterData, bytecode_array) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 { size_of::<InterpreterData>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for InterpreterDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InterpreterDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(InterpreterDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataBodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithoutPreparseDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseData, base.inferred_name) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        size_of::<UncompiledDataWithoutPreparseData>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for UncompiledDataWithoutPreparseDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithoutPreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataBodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithPreparseDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseData, preparse_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        size_of::<UncompiledDataWithPreparseData>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for UncompiledDataWithPreparseDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithPreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithoutPreparseDataWithJobBodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithoutPreparseDataWithJobBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithoutPreparseDataWithJob, base.base.inferred_name) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        size_of::<UncompiledDataWithoutPreparseDataWithJob>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for UncompiledDataWithoutPreparseDataWithJobBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithoutPreparseDataWithJobBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncompiledDataWithPreparseDataAndJobBodyDescriptor {
    pub _empty: u8,
}

impl UncompiledDataWithPreparseDataAndJobBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.preparse_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        size_of::<UncompiledDataWithPreparseDataAndJob>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for UncompiledDataWithPreparseDataAndJobBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithPreparseDataAndJobBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedFunctionInfoBodyDescriptor {
    pub _empty: u8,
}

impl SharedFunctionInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            v,
            TrustedPointerMode::Custom,
            SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitTrustedPointer,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        BodyDescriptorBase::iterate_trusted_pointer_i32::<ObjectVisitor, T>(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            v,
            TrustedPointerMode::Custom,
            SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
        );
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            SharedFunctionInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32_object_visitor_forwarder(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            v,
            TrustedPointerMode::Custom,
            SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
        );
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            SharedFunctionInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            SharedFunctionInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 { SharedFunctionInfo::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for SharedFunctionInfoBodyDescriptor
where
    T: VisitTrustedPointer,
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SharedFunctionInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(SharedFunctionInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugInfoBodyDescriptor {
    pub _empty: u8,
}

impl DebugInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            CppHeapPointerTagRange::new(DEBUG_INFO_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointers<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(DEBUG_INFO_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(DebugInfo, shared) as i32,
            (offset_of!(DebugInfo, coverage_info) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(DebugInfo, original_bytecode_array) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(DebugInfo, shared) as i32,
            (offset_of!(DebugInfo, coverage_info) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(DebugInfo, original_bytecode_array) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(obj.arrow(), map)
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for DebugInfoBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointers<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DebugInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(DebugInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeInfoBodyDescriptor {
    pub _empty: u8,
}

impl PrototypeInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(obj.arrow(), map)
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for PrototypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        PrototypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(PrototypeInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyDescriptorImpl {
    pub _empty: u8,
}
const _: () = assert!(offset_of!(JSWeakCollection, table) + TAGGED_SIZE as usize == size_of::<JSWeakCollection>());

impl BodyDescriptorImpl {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            offset_of!(JSWeakCollection, base.base.properties_or_hash) as i32,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor> for BodyDescriptorImpl
where
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        BodyDescriptorImpl::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(BodyDescriptorImpl as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleBodyDescriptor {
    pub _empty: u8,
}

impl HoleBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<Hole>() as i32 }
}

rt::forward!(HoleBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeInfoBodyDescriptor {
    pub _empty: u8,
}

impl WasmTypeInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(WasmTypeInfo, supertypes_length) as i32,
            Self::size_of(map, obj),
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmTypeInfo::allocated_size(
            cast::<TaggedHeapObject, Tagged<WasmTypeInfo>, WasmTypeInfo, HeapObject>(object).arrow(),
        )
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmTypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmTypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTypeInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRefBodyDescriptor {
    pub _empty: u8,
}

impl WasmFuncRefBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitTrustedPointer,
    {
        let func_ref = unchecked_cast_heap_object::<Tagged<WasmFuncRef>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<WasmInternalFunction, ObjectVisitor, T, 3>(
            obj,
            &raw mut (*func_ref.arrow()).trusted_internal,
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let func_ref = unchecked_cast_heap_object::<Tagged<WasmFuncRef>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer_object_visitor_forwarder_ptr::<WasmInternalFunction, 3>(
            obj,
            &raw mut (*func_ref.arrow()).trusted_internal,
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmFuncRef::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for WasmFuncRefBodyDescriptor
where
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmFuncRefBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(WasmFuncRefBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmResumeDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmResumeDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>
            + IterateTrustedPointer<WasmSuspenderObject, ObjectVisitor, { WASM_SUSPENDER_TRUSTED_POINTER_TAG }>,
    {
        let data = unchecked_cast_heap_object::<Tagged<WasmResumeData>>(obj);
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmResumeData, on_resume) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmSuspenderObject,
            ObjectVisitor,
            { WASM_SUSPENDER_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(
            obj, &raw mut (*data.arrow()).trusted_suspender, v, TrustedPointerMode::Strong
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmResumeData, on_resume) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmResumeData::SIZE }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmResumeDataBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor>
        + IterateTrustedPointer<WasmSuspenderObject, ObjectVisitor, { WASM_SUSPENDER_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmResumeDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmResumeDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmStackObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitExternalPointer_2,
    {
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitExternalPointer,
    {
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmStackObject::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for WasmStackObjectBodyDescriptor
where
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmStackObjectBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(WasmStackObjectBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspendingObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmSuspendingObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmSuspendingObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            WasmSuspendingObject::HEADER_SIZE,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmSuspendingObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmSuspendingObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInstanceObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmInstanceObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let instance = unchecked_cast_heap_object::<Tagged<WasmInstanceObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*instance.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmInstanceObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<
                WasmTrustedInstanceData,
                ObjectVisitor,
                { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
            > + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        let instance = unchecked_cast_heap_object::<Tagged<WasmInstanceObject>>(obj);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            offset_of!(WasmInstanceObject, trusted_data) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(
            obj, &raw mut (*instance.arrow()).trusted_data, v, TrustedPointerMode::Strong
        );
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(WasmInstanceObject, module_object) as i32,
            WasmInstanceObject::HEADER_SIZE,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmInstanceObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            offset_of!(WasmInstanceObject, trusted_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmInstanceObject, module_object) as i32,
            WasmInstanceObject::HEADER_SIZE,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            WasmInstanceObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmInstanceObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTagObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmTagObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let tag_object = unchecked_cast_heap_object::<Tagged<WasmTagObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*tag_object.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmTagObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<
                WasmTrustedInstanceData,
                ObjectVisitor,
                { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
            > + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        let tag_object = unchecked_cast_heap_object::<Tagged<WasmTagObject>>(obj);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            offset_of!(WasmTagObject, trusted_data) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(
            obj, &raw mut (*tag_object.arrow()).trusted_data, v, TrustedPointerMode::Strong
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmTagObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            offset_of!(WasmTagObject, trusted_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            WasmTagObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTagObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmTagObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmImportDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(WasmImportData, protected_importing_instance_data) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmImportData, native_context) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmImportData, callable) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmImportData, wrapper_budget) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<WasmImportData>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmImportDataBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmImportDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmImportDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunctionBodyDescriptor {
    pub _empty: u8,
}

impl WasmInternalFunctionBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmInternalFunction, external) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmInternalFunction, function_index) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmInternalFunction, external) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmInternalFunction, function_index) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<WasmInternalFunction>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmInternalFunctionBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmInternalFunctionBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmInternalFunctionBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmFunctionDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            WASM_FUNCTION_DATA_TRUSTED_POINTER_TAG_RANGE,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmFunctionData, func_ref) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags) as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(WasmFunctionData, protected_internal) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmFunctionData, func_ref) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmFunctionData, protected_internal) as i32,
            v,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunctionDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmExportedFunctionDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IterateCodePointer<ObjectVisitor>,
    {
        WasmFunctionDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v);
        let data = unchecked_cast_heap_object::<Tagged<WasmExportedFunctionData>>(obj);
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmExportedFunctionData, function_index) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size) as i32,
            v,
        );
        <BodyDescriptorBase as IterateCodePointer<ObjectVisitor>>::iterate_code_pointer(
            obj,
            &raw mut (*data.arrow()).c_wrapper_code,
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmFunctionDataBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v);
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, function_index) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmExportedFunctionData, packed_args_size) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<WasmExportedFunctionData>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmExportedFunctionDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>
        + IterateCodePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmExportedFunctionDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmExportedFunctionDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunctionDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmCapiFunctionDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        WasmFunctionDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v);
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmFunctionDataBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v);
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmCapiFunctionData, embedder_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<WasmCapiFunctionData>() as i32
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmCapiFunctionDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmCapiFunctionDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmCapiFunctionDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspenderObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmSuspenderObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(WASM_SUSPENDER_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(WasmSuspenderObject, parent) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmSuspenderObject, promise) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmSuspenderObject, resume) as i32,
            v,
        );
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmSuspenderObject, reject) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, parent) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, promise) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, resume) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmSuspenderObject, reject) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<WasmSuspenderObject>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmSuspenderObjectBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmSuspenderObjectBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmSuspenderObjectBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrustedInstanceDataBodyDescriptor {
    pub _empty: u8,
}

impl WasmTrustedInstanceDataBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        let shared = HeapLayout::in_any_shared_space(obj);
        let tag: TrustedPointerTag = if shared {
            SHARED_WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG
        } else {
            WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG
        };
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(tag),
            v,
        );
        for offset in rt::values(
            array::<u16, 13>::begin(TAGGED_FIELD_OFFSETS.p()).__i,
            array::<u16, 13>::end(TAGGED_FIELD_OFFSETS.p()).__i,
        ) {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(obj, offset as i32, v);
        }
        for offset in rt::values(
            array::<u16, 8>::begin(PROTECTED_FIELD_OFFSETS.p()).__i,
            array::<u16, 8>::end(PROTECTED_FIELD_OFFSETS.p()).__i,
        ) {
            <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
                obj,
                offset as i32,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        for offset in rt::values(
            array::<u16, 13>::begin(TAGGED_FIELD_OFFSETS.p()).__i,
            array::<u16, 13>::end(TAGGED_FIELD_OFFSETS.p()).__i,
        ) {
            BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(obj, offset as i32, v);
        }
        for offset in rt::values(
            array::<u16, 8>::begin(PROTECTED_FIELD_OFFSETS.p()).__i,
            array::<u16, 8>::end(PROTECTED_FIELD_OFFSETS.p()).__i,
        ) {
            BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmTrustedInstanceData::SIZE as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmTrustedInstanceDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmTrustedInstanceDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTrustedInstanceDataBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmTableObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let table = unchecked_cast_heap_object::<Tagged<WasmTableObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<
            WasmDispatchTable,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*table.arrow()).trusted_dispatch_table, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_trusted_pointer::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*table.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmTableObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<WasmDispatchTable, ObjectVisitor, { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG }>
            + IterateTrustedPointer<
                WasmTrustedInstanceData,
                ObjectVisitor,
                { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
            > + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        let table = unchecked_cast_heap_object::<Tagged<WasmTableObject>>(obj);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmTableObject, trusted_dispatch_table) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmDispatchTable,
            ObjectVisitor,
            { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(
            obj,
            &raw mut (*table.arrow()).trusted_dispatch_table,
            v,
            TrustedPointerMode::Strong,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, &raw mut (*table.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmTableObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmTableObject, trusted_dispatch_table) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            WasmTableObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTableObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmTableObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmGlobalObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let global = unchecked_cast_heap_object::<Tagged<WasmGlobalObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<
            WasmTrustedInstanceData,
            ExternalPointerSlotInvalidator,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(obj, &raw mut (*global.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmGlobalObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<
                WasmTrustedInstanceData,
                ObjectVisitor,
                { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
            > + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        let global = unchecked_cast_heap_object::<Tagged<WasmGlobalObject>>(obj);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmGlobalObject, trusted_data) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointer<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, &raw mut (*global.arrow()).trusted_data, v, TrustedPointerMode::Strong);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(WasmGlobalObject, buffer) as i32,
            WasmGlobalObject::HEADER_SIZE,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmGlobalObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmGlobalObject, trusted_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(WasmGlobalObject, buffer) as i32,
            WasmGlobalObject::HEADER_SIZE,
            v,
        );
        BodyDescriptorBase::iterate_js_object_body_impl::<RecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            WasmGlobalObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmGlobalObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableBodyDescriptor {
    pub _empty: u8,
}

impl WasmDispatchTableBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
    {
        let shared = HeapLayout::in_any_shared_space(obj);
        let tag: TrustedPointerTag = if shared {
            SHARED_WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG
        } else {
            WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG
        };
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(tag),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            WasmDispatchTable::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            WasmDispatchTable::PROTECTED_USES_OFFSET as i32,
            v,
        );
        let length = WasmDispatchTable::length_with_acquire_load_tag(
            trusted_cast::<TaggedHeapObject, Tagged<WasmDispatchTable>, WasmDispatchTable, HeapObject>(obj).arrow(),
            ACQUIRE_LOAD,
        );
        for i in 0..length {
            <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
                obj,
                WasmDispatchTable::offset_of(i).wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            WasmDispatchTable::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            WasmDispatchTable::PROTECTED_USES_OFFSET as i32,
            v,
        );
        let length = WasmDispatchTable::length_with_acquire_load_tag(
            trusted_cast::<TaggedHeapObject, Tagged<WasmDispatchTable>, WasmDispatchTable, HeapObject>(obj).arrow(),
            ACQUIRE_LOAD,
        );
        for i in 0..length {
            BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
                obj,
                WasmDispatchTable::offset_of(i).wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: Tagged<WasmDispatchTable>) -> i32 {
        let capacity = WasmDispatchTable::capacity(object.arrow());
        WasmDispatchTable::size_for(capacity)
    }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor> for WasmDispatchTableBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmDispatchTableBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmDispatchTableBodyDescriptor as SizeOfWithObj<WasmDispatchTable>: size_of_(map: Tagged<Map>, object: Tagged<WasmDispatchTable>) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableForImportsBodyDescriptor {
    pub _empty: u8,
}

impl WasmDispatchTableForImportsBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            WasmDispatchTableForImports::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            v,
        );
        let length = WasmDispatchTableForImports::length_with_acquire_load_tag(
            trusted_cast::<
                TaggedHeapObject,
                Tagged<WasmDispatchTableForImports>,
                WasmDispatchTableForImports,
                HeapObject,
            >(obj)
            .arrow(),
            ACQUIRE_LOAD,
        );
        for i in 0..length {
            <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
                obj,
                WasmDispatchTableForImports::offset_of(i)
                    .wrapping_add(WasmDispatchTableForImports::IMPLICIT_ARG_BIAS as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: Tagged<WasmDispatchTableForImports>) -> i32 {
        let length = WasmDispatchTableForImports::length(object.arrow());
        WasmDispatchTableForImports::size_for(length)
    }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor> for WasmDispatchTableForImportsBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmDispatchTableForImportsBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmDispatchTableForImportsBodyDescriptor as SizeOfWithObj<WasmDispatchTableForImports>: size_of_(map: Tagged<Map>, object: Tagged<WasmDispatchTableForImports>) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArrayBodyDescriptor {
    pub _empty: u8,
}

impl WasmArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        if !WasmArray::gc_safe_element_type(map).base.is_ref() {}
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        if !WasmArray::gc_safe_element_type(map).base.is_ref() {
            return;
        }
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            WasmArray::header_size_with_map(map),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmArray::size_for(
            map,
            WasmArray::length(unchecked_cast_heap_object::<Tagged<WasmArray>>(object).arrow()) as i32,
        )
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmArrayBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStructBodyDescriptor {
    pub _empty: u8,
}

impl WasmStructBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitPointer_2,
    {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            <T as VisitPointer_2>::visit_pointer(
                v as *mut T,
                wasm_struct.base,
                WasmStruct::raw_field(wasm_struct.arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                <T as VisitPointer_2>::visit_pointer(
                    v as *mut T,
                    wasm_struct.base,
                    WasmStruct::raw_field(wasm_struct.arrow(), offset),
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitPointer,
    {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            <ObjectVisitor as VisitPointer>::visit_pointer(
                v,
                wasm_struct.base,
                WasmStruct::raw_field(wasm_struct.arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                <ObjectVisitor as VisitPointer>::visit_pointer(
                    v,
                    wasm_struct.base,
                    WasmStruct::raw_field(wasm_struct.arrow(), offset),
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmStruct::gc_safe_size(map) }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for WasmStructBodyDescriptor
where
    ObjectVisitor: VisitPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmStructBodyDescriptor::iterate_body_2::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmStructBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNullBodyDescriptor {
    pub _empty: u8,
}

impl WasmNullBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmNull::SIZE }
}

rt::forward!(WasmNullBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmMemoryObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            WasmMemoryObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmMemoryObject, address_type) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
            map,
            obj,
            WasmMemoryObject::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ExternalPointerSlotInvalidator) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ConcurrentMarkingVisitor) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut RecordMigratedSlotVisitor) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerCopiedObjectVisitor) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ScavengerPromotedObjectVisitor) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitor<N>,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmMemoryObjectBodyDescriptor as SizeOf_2: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringBodyDescriptor {
    pub _empty: u8,
}

impl ExternalStringBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitCppHeapPointer_2 + VisitExternalPointer_2,
    {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
            v,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {
            return;
        }
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::from_1_1(&raw mut (*string.arrow()).resource_data),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        visitors::ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut visitors::ObjectVisitor,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {}
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy, U: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitCppHeapPointer,
        U: VisitExternalPointer,
    {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
            v as *mut T,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {
            return;
        }
        <U as VisitExternalPointer>::visit_external_pointer(
            v as *mut U,
            obj,
            ExternalPointerSlot::from_1_1(&raw mut (*string.arrow()).resource_data),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        let type_ = Map::instance_type(map.arrow());
        let is_uncached = (type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag;
        (if is_uncached { size_of::<UncachedExternalString>() } else { size_of::<ExternalString>() }) as i32
    }
}

impl<ObjectVisitor: Copy, T: Copy, U: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, U>
    for ExternalStringBodyDescriptor
where
    T: VisitCppHeapPointer,
    U: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ExternalStringBodyDescriptor::iterate_body_2::<ObjectVisitor, T, U>(map, obj, object_size, v)
    }
}

rt::forward!(ExternalStringBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfoBodyDescriptor {
    pub _empty: u8,
}

impl CoverageInfoBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        let info = cast::<TaggedHeapObject, Tagged<CoverageInfo>, CoverageInfo, HeapObject>(object);
        CoverageInfo::size_for(CoverageInfo::slot_count(info.arrow()))
    }
}

rt::forward!(CoverageInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamBodyDescriptor {
    pub _empty: u8,
}
const _: () = assert!(size_of::<HeapObject>() as i32 == InstructionStream::CODE_OFFSET as i32);
const _: () =
    assert!(InstructionStream::CODE_OFFSET as i32 + TAGGED_SIZE == InstructionStream::RELOCATION_INFO_OFFSET as i32);
const _: () =
    assert!(InstructionStream::RELOCATION_INFO_OFFSET as i32 + TAGGED_SIZE == InstructionStream::DATA_START as i32);

impl InstructionStreamBodyDescriptor {
    pub const RELOC_MODE_MASK: i32 = (1 << RelocInfoMode::CODE_TARGET as i32)
        | (1 << RelocInfoMode::RELATIVE_CODE_TARGET as i32)
        | (1 << RelocInfoMode::FULL_EMBEDDED_OBJECT as i32)
        | (1 << RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT as i32)
        | (1 << RelocInfoMode::EXTERNAL_REFERENCE as i32)
        | (1 << RelocInfoMode::INTERNAL_REFERENCE as i32)
        | (1 << RelocInfoMode::INTERNAL_REFERENCE_ENCODED as i32)
        | (1 << RelocInfoMode::OFF_HEAP_TARGET as i32)
        | (1 << RelocInfoMode::WASM_STUB_CALL as i32)
        | (1 << RelocInfoMode::JS_DISPATCH_HANDLE as i32);

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(map: Tagged<Map>, obj: TaggedHeapObject, v: *mut ObjectVisitor)
    where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            InstructionStream::CODE_OFFSET as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            InstructionStream::RELOCATION_INFO_OFFSET as i32,
            v,
        );
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(obj);
        if InstructionStream::is_fully_initialized(istream.arrow()) {
            rt::local!(it = RelocIterator::construct_with_istream(istream, Self::RELOC_MODE_MASK));
            visitors::ObjectVisitor::visit_reloc_info(v as *mut visitors::ObjectVisitor, istream, it);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_i32<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        Self::iterate_body::<ObjectVisitor>(map, obj, v);
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor(map: Tagged<Map>, obj: TaggedHeapObject, v: *mut ObjectVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_object_visitor(obj, InstructionStream::CODE_OFFSET as i32, v);
        BodyDescriptorBase::iterate_protected_pointer_object_visitor(
            obj,
            InstructionStream::RELOCATION_INFO_OFFSET as i32,
            v,
        );
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(obj);
        if InstructionStream::is_fully_initialized(istream.arrow()) {
            rt::local!(it = RelocIterator::construct_with_istream(istream, Self::RELOC_MODE_MASK));
            ObjectVisitor::visit_reloc_info(v, istream, it);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        InstructionStream::size(unchecked_cast_heap_object::<Tagged<InstructionStream>>(object).arrow())
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for InstructionStreamBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InstructionStreamBodyDescriptor::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(InstructionStreamBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapBodyDescriptor {
    pub _empty: u8,
}

impl MapBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            offset_of!(Map, transitions_or_prototype_info) as i32,
            v,
        );
        if is_extended_map(unchecked_cast_heap_object::<Tagged<Map>>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(Map, prototype) as i32,
            offset_of!(Map, transitions_or_prototype_info) as i32,
            v,
        );
        <BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitor>>::iterate_maybe_weak_pointer(
            obj,
            offset_of!(Map, transitions_or_prototype_info) as i32,
            v,
        );
        if is_extended_map(unchecked_cast_heap_object::<Tagged<Map>>(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
            <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
                obj,
                ExtendedMap::START_OF_STRONG_EXTENDED_FIELDS_OFFSET,
                object_size,
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        Map::allocated_size(unchecked_cast_heap_object::<Tagged<Map>>(obj).arrow())
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()> for MapBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        MapBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(MapBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMapBodyDescriptor {
    pub _empty: u8,
}

impl WasmCustomMapBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        const { assert!(Map::SIZE as usize == offset_of!(WasmCustomMap, js_wrapper)) };
        MapBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, Map::SIZE, v);
        BodyDescriptorBase::iterate_pointers_object_visitor(
            obj,
            offset_of!(WasmCustomMap, js_wrapper) as i32,
            WasmCustomMap::HEADER_SIZE,
            v,
        );
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmCustomMap>>(obj);
        // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
        let type_ = WasmStruct::gc_safe_type(map);
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            'next: {
                if !CanonicalStructType::field(type_, i).base.is_ref() {
                    break 'next;
                }
                let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
                ObjectVisitor::dyn_visit_pointer(
                    v,
                    wasm_struct.base,
                    WasmCustomMap::raw_field(wasm_struct.arrow(), offset),
                );
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
        WasmStruct::gc_safe_size(map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandlerBodyDescriptor {
    pub _empty: u8,
}

impl DataHandlerBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(DataHandler, smi_handler) as i32,
            DataHandler::offset_of_data_start(),
            v,
        );
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj,
            DataHandler::offset_of_data_start(),
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(object.arrow(), map)
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for DataHandlerBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DataHandlerBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(DataHandlerBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

/// Covers the non-NativeContext leaves (Block / Script / Function / ...),
/// whose slots are all strong. NativeContext has its own descriptor below
/// to cover the weak tail slots that only exist past MIN_CONTEXT_EXTENDED_SLOTS.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextBodyDescriptor {
    pub _empty: u8,
}

impl ContextBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        Context::allocated_size(unchecked_cast_heap_object::<Tagged<Context>>(raw_object).arrow())
    }
}

rt::forward!(ContextBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextBodyDescriptor {
    pub _empty: u8,
}

impl NativeContextBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_custom_weak_pointers::<ExternalPointerSlotInvalidator>(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        ExternalPointerSlotInvalidator::visit_cpp_heap_pointer(
            v,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(obj.arrow(), NativeContext::MICROTASK_QUEUE_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers_2::<
            ObjectVisitor,
            MarkingVisitorBase<ObjectVisitor>,
            MarkingVisitorBase<ObjectVisitor>,
        >(obj, Context::offset_of_data_start(), NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32, v);
        MarkingVisitorBase::<ObjectVisitor>::visit_cpp_heap_pointer(
            v as *mut MarkingVisitorBase<ObjectVisitor>,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(obj.arrow(), NativeContext::MICROTASK_QUEUE_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointers::<ObjectVisitor>(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        visitors::ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut visitors::ObjectVisitor,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(obj.arrow(), NativeContext::MICROTASK_QUEUE_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointers_object_visitor_forwarder(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        ObjectVisitorForwarder::visit_cpp_heap_pointer(
            v,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(obj.arrow(), NativeContext::MICROTASK_QUEUE_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { NativeContext::SIZE as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for NativeContextBodyDescriptor
where
    ObjectVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>
        + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        NativeContextBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(NativeContextBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeBodyDescriptor {
    pub _empty: u8,
}

impl CodeBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj,
            Code::DISPATCH_HANDLE_OFFSET as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy, U: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitTrustedPointerTableEntry + VisitProtectedPointer + VisitJsDispatchTableEntry,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        U: VisitInstructionStreamPointer,
    {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ObjectVisitor, T>(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ObjectVisitor, T>(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<ObjectVisitor, T>(obj, Code::POSITION_TABLE_OFFSET as i32, v);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<ObjectVisitor, T>(obj, Code::DISPATCH_HANDLE_OFFSET as i32, v);
        <U as VisitInstructionStreamPointer>::visit_instruction_stream_pointer(
            v as *mut U,
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj),
            HeapObject::raw_instruction_stream_field(obj.arrow(), Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<SharedHeapObjectVisitor, ObjectVisitor>(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<SharedHeapObjectVisitor, ObjectVisitor>(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2::<SharedHeapObjectVisitor, ObjectVisitor>(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<SharedHeapObjectVisitor>(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<SharedHeapObjectVisitor, ObjectVisitor>(
            obj,
            Code::DISPATCH_HANDLE_OFFSET as i32,
            v,
        );
        SharedHeapObjectVisitor::visit_instruction_stream_pointer(
            v,
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj),
            HeapObject::raw_instruction_stream_field(obj.arrow(), Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer_object_visitor_forwarder(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<ObjectVisitorForwarder>(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<ObjectVisitorForwarder>(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry_object_visitor_forwarder(
            obj,
            Code::DISPATCH_HANDLE_OFFSET as i32,
            v,
        );
        ObjectVisitorForwarder::visit_instruction_stream_pointer(
            v,
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj),
            HeapObject::raw_instruction_stream_field(obj.arrow(), Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<RecordMigratedSlotVisitor, ObjectVisitor>(
            obj,
            Code::DISPATCH_HANDLE_OFFSET as i32,
            v,
        );
        RecordMigratedSlotVisitor::visit_instruction_stream_pointer(
            v,
            trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj),
            HeapObject::raw_instruction_stream_field(obj.arrow(), Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Code::SIZE as i32 }
}

pub trait VisitInstructionStreamPointer: Sized {
    unsafe fn visit_instruction_stream_pointer(this: *mut Self, p1: Tagged<Code>, p2: InstructionStreamSlot);
}

impl<ObjectVisitor: Copy, T: Copy, U: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, U>
    for CodeBodyDescriptor
where
    T: VisitTrustedPointerTableEntry + VisitProtectedPointer + VisitJsDispatchTableEntry,
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    U: VisitInstructionStreamPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        CodeBodyDescriptor::iterate_body::<ObjectVisitor, T, U>(map, obj, object_size, v)
    }
}

rt::forward!(CodeBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeWrapperBodyDescriptor {
    pub _empty: u8,
}

impl CodeWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateCodePointer<ObjectVisitor>,
    {
        let wrapper = unchecked_cast_heap_object::<Tagged<CodeWrapper>>(obj);
        <BodyDescriptorBase as IterateCodePointer<ObjectVisitor>>::iterate_code_pointer(
            obj,
            &raw mut (*wrapper.arrow()).code,
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<CodeWrapper>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for CodeWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateCodePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        CodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(CodeWrapperBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataArrayBodyDescriptor {
    pub _empty: u8,
}

impl EmbedderDataArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>,
        ObjectVisitor: VisitCppHeapPointer_2,
    {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            <ObjectVisitor as VisitCppHeapPointer_2>::visit_cpp_heap_pointer(
                v,
                obj,
                HeapObject::raw_cpp_heap_pointer_field(
                    obj.arrow(),
                    offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET),
                ),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>,
        T: VisitCppHeapPointer,
    {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            <T as VisitCppHeapPointer>::visit_cpp_heap_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_cpp_heap_pointer_field(
                    obj.arrow(),
                    offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET),
                ),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(object.arrow(), map)
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for EmbedderDataArrayBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor>,
    T: VisitCppHeapPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        EmbedderDataArrayBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(EmbedderDataArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTableBodyDescriptor {
    pub _empty: u8,
}

impl EphemeronHashTableBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let table = unchecked_cast_heap_object::<Tagged<EphemeronHashTable>>(obj);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(i);
            let value_index =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i);
            BodyDescriptorBase::iterate_ephemeron_2::<ExternalPointerSlotInvalidator>(
                obj,
                i.as_int(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(key_index),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(value_index),
                v,
            );
            InternalIndex::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateEphemeron<ObjectVisitor>,
    {
        let entries_start = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(ELEMENTS_START_INDEX);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            FixedArray::offset_of_data_start_ephemeron_hash_table(),
            entries_start,
            v,
        );
        let table = unchecked_cast_heap_object::<Tagged<EphemeronHashTable>>(obj);
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(i);
            let value_index =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i);
            <BodyDescriptorBase as IterateEphemeron<ObjectVisitor>>::iterate_ephemeron(
                obj,
                i.as_int(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(key_index),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(value_index),
                v,
            );
            InternalIndex::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HeapObject::size_from_map(object.arrow(), map)
    }
}

pub trait IterateEphemeron<ObjectVisitor>: Sized {
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitor,
    );
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for EphemeronHashTableBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateEphemeron<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        EphemeronHashTableBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(EphemeronHashTableBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfoBodyDescriptor {
    pub _empty: u8,
}
const _: () = assert!(AccessorInfo::END_OF_STRONG_FIELDS_OFFSET as usize == offset_of!(AccessorInfo, getter));
const _: () = assert!(offset_of!(AccessorInfo, getter) < offset_of!(AccessorInfo, setter));
const _: () = assert!(offset_of!(AccessorInfo, setter) < offset_of!(AccessorInfo, flags));
const _: () = assert!(offset_of!(AccessorInfo, flags) < AccessorInfo::SIZE as usize);

impl AccessorInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitExternalPointer_2,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { AccessorInfo::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for AccessorInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AccessorInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(AccessorInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfoBodyDescriptor {
    pub _empty: u8,
}
const _: () = assert!(InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET as usize == offset_of!(InterceptorInfo, flags));
const _: () = assert!(offset_of!(InterceptorInfo, flags) < offset_of!(InterceptorInfo, getter));
const _: () = assert!(offset_of!(InterceptorInfo, getter) < offset_of!(InterceptorInfo, setter));
const _: () = assert!(offset_of!(InterceptorInfo, setter) < offset_of!(InterceptorInfo, query));
const _: () = assert!(offset_of!(InterceptorInfo, query) < offset_of!(InterceptorInfo, descriptor));
const _: () = assert!(offset_of!(InterceptorInfo, descriptor) < offset_of!(InterceptorInfo, deleter));
const _: () = assert!(offset_of!(InterceptorInfo, deleter) < offset_of!(InterceptorInfo, enumerator));
const _: () = assert!(offset_of!(InterceptorInfo, enumerator) < offset_of!(InterceptorInfo, definer));
const _: () = assert!(offset_of!(InterceptorInfo, definer) < offset_of!(InterceptorInfo, index_of));
const _: () = assert!(offset_of!(InterceptorInfo, index_of) < offset_of!(InterceptorInfo, iterable_to_list));

impl InterceptorInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        let is_named = InterceptorInfo::is_named(
            cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(obj).arrow(),
        );
        if is_named {
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(obj).arrow(),
        );
        if is_named {
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitExternalPointer_2,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = InterceptorInfo::is_named(
            cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(obj).arrow(),
        );
        if is_named {
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { InterceptorInfo::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for InterceptorInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InterceptorInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(InterceptorInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfoBodyDescriptor {
    pub _empty: u8,
}

impl FunctionTemplateInfoBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitMapPointer + VisitPointers,
    {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        T: VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: VisitExternalPointer_2,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <ObjectVisitor as VisitExternalPointer_2>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<FunctionTemplateInfo>() as i32
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for FunctionTemplateInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FunctionTemplateInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(FunctionTemplateInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

/// TODO(jgruber): Combine these into generic Suffix descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl FixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<FixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<FixedArray, Object>,
        )
    }
}

rt::forward!(FixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
        )
    }
}

rt::forward!(TrustedFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl ProtectedFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        let mut offset = ProtectedFixedArray::offset_of_data_start();
        while offset < object_size {
            <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(obj, offset, v);
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseProtectedFixedArray::allocated_size(
            unchecked_cast_heap_object::<Tagged<ProtectedFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBaseProtectedFixedArray,
        )
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for ProtectedFixedArrayBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ProtectedFixedArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(ProtectedFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElementsBodyDescriptor {
    pub _empty: u8,
}

impl SloppyArgumentsElementsBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<SloppyArgumentsElements>>(raw_object).arrow()
                as *const TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>,
        )
    }
}

rt::forward!(SloppyArgumentsElementsBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfoBodyDescriptor {
    pub _empty: u8,
}

impl RegExpMatchInfoBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<RegExpMatchInfo, Smi>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<RegExpMatchInfo>>(raw_object).arrow()
                as *const TaggedArrayBase<RegExpMatchInfo, Smi>,
        )
    }
}

rt::forward!(RegExpMatchInfoBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListBodyDescriptor {
    pub _empty: u8,
}

impl ArrayListBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBase::<ArrayList, Object, HeapObject>::allocated_size(
            unchecked_cast_heap_object::<Tagged<ArrayList>>(raw_object).arrow()
                as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
        )
    }
}

rt::forward!(ArrayListBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListBodyDescriptor {
    pub _empty: u8,
}

impl WeakArrayListBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        WeakArrayList::allocated_size(unchecked_cast_heap_object::<Tagged<WeakArrayList>>(raw_object).arrow())
    }
}

rt::forward!(WeakArrayListBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionBodyDescriptor {
    pub _empty: u8,
}

impl ObjectBoilerplateDescriptionBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<ObjectBoilerplateDescription, Object>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<ObjectBoilerplateDescription>>(raw_object).arrow()
                as *const TaggedArrayBase<ObjectBoilerplateDescription, Object>,
        )
    }
}

rt::forward!(ObjectBoilerplateDescriptionBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCellBodyDescriptor {
    pub _empty: u8,
}

impl FeedbackCellBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>,
        T: VisitJsDispatchTableEntry,
    {
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(FeedbackCell, value) as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry::<ObjectVisitor, T>(
            obj,
            offset_of!(FeedbackCell, dispatch_handle) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_pointer::<ObjectVisitorForwarder>(obj, offset_of!(FeedbackCell, value) as i32, v);
        BodyDescriptorBase::iterate_js_dispatch_entry_object_visitor_forwarder(
            obj,
            offset_of!(FeedbackCell, dispatch_handle) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<FeedbackCell>() as i32 }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for FeedbackCellBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor>,
    T: VisitJsDispatchTableEntry,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FeedbackCellBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(FeedbackCellBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureFeedbackCellArrayBodyDescriptor {
    pub _empty: u8,
}

impl ClosureFeedbackCellArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<ClosureFeedbackCellArray>>(raw_object).arrow()
                as *const TaggedArrayBase<ClosureFeedbackCellArray, FeedbackCell>,
        )
    }
}

rt::forward!(ClosureFeedbackCellArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableBodyDescriptor {
    pub _empty: u8,
}

impl ScriptContextTableBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBase::<ScriptContextTable, Context, HeapObject>::allocated_size(
            unchecked_cast_heap_object::<Tagged<ScriptContextTable>>(raw_object).arrow()
                as *const TaggedArrayBase<ScriptContextTable, Context, HeapObject>,
        )
    }
}

rt::forward!(ScriptContextTableBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<WeakFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
        )
    }
}

rt::forward!(WeakFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakHomomorphicFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<WeakHomomorphicFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<WeakHomomorphicFixedArray, MaybeObject>,
        )
    }
}

rt::forward!(WeakHomomorphicFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedWeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBase::<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedWeakFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<TrustedWeakFixedArray, MaybeObject, TrustedFixedArrayBase>,
        )
    }
}

rt::forward!(TrustedWeakFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl ProtectedWeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitProtectedPointerProtectedMaybeObjectSlot,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            <T as VisitProtectedPointerProtectedMaybeObjectSlot>::visit_protected_pointer(
                v as *mut T,
                host,
                TrustedObject::raw_protected_maybe_object_field(host.arrow(), offset),
            );
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitProtectedPointerProtectedMaybeObjectSlot_2,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            <ObjectVisitor as VisitProtectedPointerProtectedMaybeObjectSlot_2>::visit_protected_pointer(
                v,
                host,
                TrustedObject::raw_protected_maybe_object_field(host.arrow(), offset),
            );
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseProtectedWeakFixedArray::allocated_size(
            unchecked_cast_heap_object::<Tagged<ProtectedWeakFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBaseProtectedWeakFixedArray,
        )
    }
}

pub trait VisitProtectedPointerProtectedMaybeObjectSlot_2: Sized {
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot);
}

pub trait VisitProtectedPointerProtectedMaybeObjectSlot: Sized {
    unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedMaybeObjectSlot);
}

impl<ObjectVisitor: Copy, T: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, T, ()>
    for ProtectedWeakFixedArrayBodyDescriptor
where
    T: VisitProtectedPointerProtectedMaybeObjectSlot,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ProtectedWeakFixedArrayBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCacheBodyDescriptor {
    pub _empty: u8,
}

impl DoubleStringCacheBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, T: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        T: VisitPointer_2,
    {
        let host = cast::<TaggedHeapObject, Tagged<DoubleStringCache>, DoubleStringCache, HeapObject>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            <T as VisitPointer_2>::visit_pointer(v as *mut T, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: VisitPointer,
    {
        let host = cast::<TaggedHeapObject, Tagged<DoubleStringCache>, DoubleStringCache, HeapObject>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                HeapObject::address(host.arrow() as *const HeapObject)
                    .wrapping_add(offset as usize)
                    .wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            <ObjectVisitor as VisitPointer>::visit_pointer(v, host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        DoubleStringCache::allocated_size(unchecked_cast_heap_object::<Tagged<DoubleStringCache>>(raw_object).arrow())
    }
}

impl<ObjectVisitor: Copy> IterateBodyPromotedPageRecordMigratedSlotVisitor<ObjectVisitor, (), ()>
    for DoubleStringCacheBodyDescriptor
where
    ObjectVisitor: VisitPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DoubleStringCacheBodyDescriptor::iterate_body_2::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(DoubleStringCacheBodyDescriptor as SizeOf<0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);
