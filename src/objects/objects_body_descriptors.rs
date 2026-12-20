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
    API_NAMED_PROPERTY_SETTER_CALLBACK_TAG, ARRAY_BUFFER_EXTENSION_TAG, FUNCTION_TEMPLATE_INFO_CALLBACK_TAG, Internals,
    TagRange, WASM_STACK_MEMORY_TAG,
};
use crate::lib::array::array;
use crate::opaque::{HeapObjectSizeTag, JSDispatchHandleAliasTag};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::reloc_info::RelocIterator;
use crate::src::common::globals::{ACQUIRE_LOAD, EMBEDDER_DATA_SLOT_SIZE, RecordYoungSlot, TAGGED_SIZE, TrustedPointerMode};
use crate::src::heap::{heap, mark_compact, marking_visitor};
use crate::src::heap::concurrent_marking::{ConcurrentMarkingVisitor, RecordSlot};
use crate::src::heap::heap::ExternalPointerSlotInvalidator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{NewSpaceVisitor, VisitInstructionStreamPointer, VisitMapPointer};
use crate::src::heap::mark_compact::{
    MainMarkingVisitor, RecordMigratedSlotVisitor, SharedHeapObjectVisitor, VisitPointer, VisitPointers,
    VisitPointers_2, VisitProtectedPointer_2,
};
use crate::src::heap::marking_visitor::{
    MarkingVisitorBase, VisitCppHeapPointer, VisitExternalPointer, VisitJsDispatchTableEntry, VisitPointer_2,
    VisitProtectedPointer, VisitTrustedPointer, VisitTrustedPointerTableEntry,
};
use crate::src::heap::scavenger::{
    ObjectAge, ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase, ScavengerPromotedObjectVisitor, VisitEphemeron,
};
use crate::src::heap::sweeper::PromotedPageRecordMigratedSlotVisitor;
use crate::src::heap::visit_object::ObjectVisitorForwarder;
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitorVtable;
use crate::src::objects::visitors;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::{BigInt, BigIntBase};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedObjectSlot};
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
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase, TaggedArrayBaseArrayList,
    TaggedArrayBaseProtectedFixedArray, TaggedArrayBaseProtectedWeakFixedArray, TaggedArrayBaseScriptContextTable,
    TaggedArrayBaseSloppyArgumentsElements, TaggedArrayBaseTrustedFixedArray, TaggedArrayBaseTrustedWeakFixedArray,
    TrustedFixedArray, TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedDoubleArray, PrimitiveArrayBase, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray,
};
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
use crate::src::objects::union::UnionHeapObject;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorVtable};
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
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

impl<ObjectVisitor: Copy, const START_OFFSET: i32, const END_OFFSET: i32> IterateBody_2<ObjectVisitor, (), ()>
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

pub type FixedBodyDescriptor12_12 = FixedBodyDescriptor<12, 12, 12>;

pub type FixedBodyDescriptor16 = FixedBodyDescriptor<12, 16, 16>;

pub type FixedBodyDescriptor20_12 = FixedBodyDescriptor<12, 20, 20>;

pub type FixedBodyDescriptor28 = FixedBodyDescriptor<12, 24, 28>;

pub type FixedBodyDescriptor48 = FixedBodyDescriptor<32, 48, 48>;

pub type FixedBodyDescriptor76 = FixedBodyDescriptor<32, 76, 76>;

pub type FixedBodyDescriptor12_4_12 = FixedBodyDescriptor<4, 12, 12>;

pub type FixedBodyDescriptor24_4 = FixedBodyDescriptor<4, 12, 24>;

pub type FixedBodyDescriptor20_4 = FixedBodyDescriptor<4, 20, 20>;

pub type FixedBodyDescriptor32 = FixedBodyDescriptor<4, 32, 32>;

pub type FixedBodyDescriptor56 = FixedBodyDescriptor<4, 56, 56>;

pub type FixedBodyDescriptor12_4_8 = FixedBodyDescriptor<4, 8, 12>;

pub type FixedBodyDescriptor8 = FixedBodyDescriptor<4, 8, 8>;

pub type FixedBodyDescriptor12_8 = FixedBodyDescriptor<8, 12, 12>;

pub type FixedBodyDescriptor24_8 = FixedBodyDescriptor<8, 24, 24>;

pub const FIXED_BODY_DESCRIPTOR_SIZE_12: i32 = 12;

impl FixedBodyDescriptor16 {
    pub const SIZE: i32 = 16;
}

pub const FIXED_BODY_DESCRIPTOR_SIZE_20: i32 = 20;

impl FixedBodyDescriptor28 {
    pub const SIZE: i32 = 28;
}

impl FixedBodyDescriptor48 {
    pub const SIZE: i32 = 48;
}

impl FixedBodyDescriptor76 {
    pub const SIZE: i32 = 76;
}

pub const FIXED_BODY_DESCRIPTOR_SIZE_24: i32 = 24;

impl FixedBodyDescriptor32 {
    pub const SIZE: i32 = 32;
}

impl FixedBodyDescriptor56 {
    pub const SIZE: i32 = 56;
}

impl FixedBodyDescriptor8 {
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

impl<ObjectVisitor: Copy, const START_OFFSET: i32> IterateBody_2<ObjectVisitor, (), ()>
    for SuffixRangeBodyDescriptor<START_OFFSET>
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

impl<ObjectVisitor: Copy, const START_OFFSET: i32> IterateBody_2<ObjectVisitor, (), ()>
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

impl<ObjectVisitor: Copy, const END_OFFSET: i32> IterateBody_2<ObjectVisitor, (), ()>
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

impl<ObjectVisitor: Copy, const N: i32> IterateBody_2<ObjectVisitor, (), ()>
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

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor24_8> {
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
            TagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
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
            TagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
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
            TagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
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

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor12_8> {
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
            TagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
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
            TagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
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
            TagRange { first: REGEXP_DATA_TRUSTED_POINTER_TAG, last: REGEXP_DATA_TRUSTED_POINTER_TAG },
        );
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor24_8>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor24_8>::iterate_body::<ObjectVisitor, T>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor12_8>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor12_8>::iterate_body::<ObjectVisitor, T>(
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

pub trait SizeOf<const N: i32>: Sized {
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32;
}

impl<const START_OFFSET: i32> SizeOf<0> for FlexibleBodyDescriptor<START_OFFSET> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FlexibleBodyDescriptor::<START_OFFSET>::size_of(map, object)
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
        ObjectVisitor: VisitPointer + heap::VisitCppHeapPointer,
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
                <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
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
        U: marking_visitor::VisitPointers,
    {
        if start_offset as usize == offset_of!(HeapObject, map) {
            <T as VisitMapPointer>::visit_map_pointer(v as *mut T, obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        <U as marking_visitor::VisitPointers>::visit_pointers(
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
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            NewSpaceVisitor::<YoungGenerationMarkingVisitorVtable<N>>::visit_map_pointer(
                v as *mut NewSpaceVisitor<YoungGenerationMarkingVisitorVtable<N>>,
                obj,
            );
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        YoungGenerationMarkingVisitorVtable::<N>::visit_pointers(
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
        T: marking_visitor::VisitPointer,
    {
        <T as marking_visitor::VisitPointer>::visit_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_field(obj.arrow(), offset),
        );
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
        ObjectVisitor: VisitPointers_2,
    {
        <ObjectVisitor as VisitPointers_2>::visit_pointers(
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
        T: marking_visitor::VisitPointers_2,
    {
        <T as marking_visitor::VisitPointers_2>::visit_pointers(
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
        T: VisitPointer_2,
    {
        <T as VisitPointer_2>::visit_pointer(v as *mut T, obj, HeapObject::raw_maybe_weak_field(obj.arrow(), offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitor,
    ) where
        ObjectVisitor: mark_compact::VisitPointer_2,
    {
        <ObjectVisitor as mark_compact::VisitPointer_2>::visit_pointer(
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
    pub unsafe fn iterate_ephemeron<ObjectVisitor: Copy>(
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
    pub unsafe fn iterate_ephemeron_2<ObjectVisitor: Copy>(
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
        tag_range: TagRange,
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
    pub unsafe fn iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member_ptr<T: Copy, const N: u16>(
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
        member: *mut TrustedPointerMember<Code>,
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
        tag_range: TagRange,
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
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(HeapObject::relaxed_read_field(
            obj.arrow(),
            offset as usize,
        ));
        <T as VisitJsDispatchTableEntry>::visit_js_dispatch_table_entry(v as *mut T, obj, handle);
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = Map::get_in_object_property_offset(map.arrow(), 0);
        // We are always requested to process header and embedder fields.
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            Self::iterate_pointers::<RecordMigratedSlotVisitor>(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer::<RecordMigratedSlotVisitor>(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                ObjectVisitor::visit_cpp_heap_pointer(
                    v as *mut ObjectVisitor,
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
        Self::iterate_pointers::<RecordMigratedSlotVisitor>(obj, start_offset, end_offset, v);
    }
}

impl IterateJsObjectBodyImpl<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_external_pointer_slot_invalidator(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(map, obj, start_offset, end_offset, v)
    }
}

impl IterateJsObjectBodyImpl<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<SharedHeapObjectVisitor, ObjectVisitor>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<ScavengerCopiedObjectVisitor, ObjectVisitor>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl::<ScavengerPromotedObjectVisitor, ObjectVisitor>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_2::<ObjectVisitorForwarder>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl<const N: i32> IterateJsObjectBodyImpl<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_2::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateJsObjectBodyImpl<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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
        ObjectVisitor: heap::VisitCppHeapPointer,
    {
        // Visit JSObject header.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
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

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(
                obj.arrow(),
                offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32,
            ),
        );
    }

    pub const HEADER_SIZE: i32 = JSSpecialObject::HEADER_SIZE;
}

pub trait IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>: Sized {
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    );
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<ExternalPointerSlotInvalidator>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<PromotedPageRecordMigratedSlotVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            PromotedPageRecordMigratedSlotVisitor,
            ObjectVisitor,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<ConcurrentMarkingVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<MainMarkingVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut MainMarkingVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            MainMarkingVisitor,
            MarkingVisitorBase<MainMarkingVisitor>,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<SharedHeapObjectVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            SharedHeapObjectVisitor,
            ObjectVisitor,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerCopiedObjectVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            ScavengerCopiedObjectVisitor,
            ObjectVisitor,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerPromotedObjectVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header::<
            ScavengerPromotedObjectVisitor,
            ObjectVisitor,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitorForwarder>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_2::<
            ObjectVisitorForwarder,
        >(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateJsapiObjectWithEmbedderSlotsHeader<YoungGenerationMarkingVisitorVtable<N>>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_2::<
            YoungGenerationMarkingVisitorVtable<N>,
        >(map, obj, object_size, v)
    }
}

impl IterateJsapiObjectWithEmbedderSlotsHeader<RecordMigratedSlotVisitor>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_record_migrated_slot_visitor(map, obj, object_size, v)
    }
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

pub trait IterateBody<ObjectVisitor>: Sized {
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor);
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

pub trait SizeOf_2: Sized {
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32;
}

impl SizeOf_2 for JSAPIObjectWithEmbedderSlotsBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSAPIObjectWithEmbedderSlotsBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf_2 for JSGlobalProxyBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSGlobalProxyBodyDescriptor::size_of(map, object)
    }
}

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
        ObjectVisitor: heap::VisitCppHeapPointer,
    {
        <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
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
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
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

pub trait IteratePointers<ObjectVisitor>: Sized {
    unsafe fn iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitor);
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
            ((**(v as *const *const ObjectVisitorVtable)).visit_map_pointer)(v, rt::same_bytes(obj));
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        ((**(v as *const *const ObjectVisitorVtable)).visit_pointers)(
            v,
            rt::same_bytes(obj),
            rt::same_bytes(HeapObject::raw_field(obj.arrow(), start_offset)),
            rt::same_bytes(HeapObject::raw_field(obj.arrow(), end_offset)),
        );
    }
}

impl IteratePointers<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<PromotedPageRecordMigratedSlotVisitor>(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<SharedHeapObjectVisitor>(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_pointers::<ObjectVisitorForwarder>(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers_2::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_pointers_2::<
            MainMarkingVisitor,
            MarkingVisitorBase<MainMarkingVisitor>,
            MarkingVisitorBase<MainMarkingVisitor>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers_2::<
            ScavengerCopiedObjectVisitor,
            NewSpaceVisitor<ScavengerCopiedObjectVisitor>,
            ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_pointers_2::<
            ScavengerPromotedObjectVisitor,
            NewSpaceVisitor<ScavengerPromotedObjectVisitor>,
            ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IteratePointers<ObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: *mut ObjectVisitor) {
        BodyDescriptorBase::iterate_pointers_object_visitor(obj, start_offset, end_offset, v)
    }
}

impl<const N: i32> IteratePointers<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor::<N>(obj, start_offset, end_offset, v)
    }
}

pub trait IteratePointer<ObjectVisitor>: Sized {
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl IteratePointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) {
        BodyDescriptorBase::iterate_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(obj, offset, v)
    }
}

impl IteratePointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) {
        BodyDescriptorBase::iterate_pointer_2::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>(
            obj, offset, v,
        )
    }
}

impl IteratePointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_pointer_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, offset, v,
        )
    }
}

impl IteratePointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) {
        BodyDescriptorBase::iterate_pointer_2::<ScavengerCopiedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IteratePointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) {
        BodyDescriptorBase::iterate_pointer_2::<ScavengerPromotedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IteratePointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut PromotedPageRecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_pointer::<PromotedPageRecordMigratedSlotVisitor>(obj, offset, v)
    }
}

impl IteratePointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) {
        BodyDescriptorBase::iterate_pointer::<SharedHeapObjectVisitor>(obj, offset, v)
    }
}

impl IteratePointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_pointer::<ObjectVisitorForwarder>(obj, offset, v)
    }
}

impl IteratePointer<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(obj, offset, v)
    }
}

impl<const N: i32> IteratePointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: *mut YoungGenerationMarkingVisitorVtable<N>) {
        BodyDescriptorBase::iterate_pointer::<YoungGenerationMarkingVisitorVtable<N>>(obj, offset, v)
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

impl IterateMaybeWeakPointers<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<PromotedPageRecordMigratedSlotVisitor>(
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateMaybeWeakPointers<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<SharedHeapObjectVisitor>(obj, start_offset, end_offset, v)
    }
}

impl IterateMaybeWeakPointers<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<ObjectVisitorForwarder>(obj, start_offset, end_offset, v)
    }
}

impl IterateMaybeWeakPointers<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<RecordMigratedSlotVisitor>(obj, start_offset, end_offset, v)
    }
}

impl<const N: i32> IterateMaybeWeakPointers<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers::<YoungGenerationMarkingVisitorVtable<N>>(
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateMaybeWeakPointers<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers_2::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IterateMaybeWeakPointers<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut MainMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl IterateMaybeWeakPointers<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers_2::<
            ScavengerCopiedObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
        >(obj, start_offset, end_offset, v)
    }
}

impl IterateMaybeWeakPointers<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers_2::<
            ScavengerPromotedObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
        >(obj, start_offset, end_offset, v)
    }
}

pub trait IterateMaybeWeakPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) {
        ((**(v as *const *const ObjectVisitorVtable)).visit_pointer_2)(
            v,
            rt::same_bytes(obj),
            rt::same_bytes(HeapObject::raw_maybe_weak_field(obj.arrow(), offset)),
        );
    }
}

impl IterateMaybeWeakPointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, offset, v,
        )
    }
}

impl IterateMaybeWeakPointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<PromotedPageRecordMigratedSlotVisitor>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<SharedHeapObjectVisitor>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<ObjectVisitorForwarder>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<RecordMigratedSlotVisitor>(obj, offset, v)
    }
}

impl<const N: i32> IterateMaybeWeakPointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_2::<YoungGenerationMarkingVisitorVtable<N>>(obj, offset, v)
    }
}

impl IterateMaybeWeakPointer<ObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_object_visitor(obj, offset, v)
    }
}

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

    #[inline]
    pub unsafe fn iterate_custom_weak_pointers_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::visit_custom_weak_pointers(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::raw_field(obj.arrow(), start_offset),
            HeapObject::raw_field(obj.arrow(), end_offset),
        );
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

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_ephemeron_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        RecordMigratedSlotVisitor::visit_ephemeron(
            v,
            obj,
            index,
            HeapObject::raw_field(obj.arrow(), key_offset),
            HeapObject::raw_field(obj.arrow(), value_offset),
        );
    }
}

impl IterateEphemeron<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_ephemeron::<ExternalPointerSlotInvalidator>(obj, index, key_offset, value_offset, v)
    }
}

impl IterateEphemeron<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_ephemeron::<SharedHeapObjectVisitor>(obj, index, key_offset, value_offset, v)
    }
}

impl IterateEphemeron<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        BodyDescriptorBase::iterate_ephemeron_2::<ObjectVisitorForwarder>(obj, index, key_offset, value_offset, v)
    }
}

impl IterateEphemeron<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_ephemeron_2::<ScavengerPromotedObjectVisitor>(
            obj,
            index,
            key_offset,
            value_offset,
            v,
        )
    }
}

impl IterateEphemeron<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_ephemeron_record_migrated_slot_visitor(obj, index, key_offset, value_offset, v)
    }
}

pub trait IterateCustomWeakPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_custom_weak_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        ObjectVisitorForwarder::visit_custom_weak_pointer(v, obj, HeapObject::raw_field(obj.arrow(), offset));
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointer_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        ObjectVisitor::visit_custom_weak_pointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::raw_field(obj.arrow(), offset),
        );
    }
}

impl IterateCustomWeakPointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<PromotedPageRecordMigratedSlotVisitor>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ConcurrentMarkingVisitor>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<MainMarkingVisitor>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<SharedHeapObjectVisitor>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ScavengerCopiedObjectVisitor>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<ScavengerPromotedObjectVisitor>(obj, offset, v)
    }
}

impl<const N: i32> IterateCustomWeakPointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<YoungGenerationMarkingVisitorVtable<N>>(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_custom_weak_pointer_object_visitor_forwarder(obj, offset, v)
    }
}

impl IterateCustomWeakPointer<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_custom_weak_pointer_record_migrated_slot_visitor(obj, offset, v)
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
        tag_range: TagRange,
    ) {
        ObjectVisitorForwarder::visit_trusted_pointer(
            v,
            obj,
            HeapObject::raw_trusted_pointer_field(obj.arrow(), offset, tag_range),
            mode,
        );
    }
}

pub trait IterateTrustedPointer<T, ObjectVisitor, const N: u16>: Sized {
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    );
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

impl<T: Copy, const N: i32, const M: u16> IterateTrustedPointer<T, YoungGenerationMarkingVisitorVtable<N>, M>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<T>,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<T, YoungGenerationMarkingVisitorVtable<N>, ObjectVisitor, M>(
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
        BodyDescriptorBase::iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member_ptr::<T, N>(
            obj, member, v, mode,
        )
    }
}

pub trait IterateCodePointer<ObjectVisitor>: Sized {
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitor,
        mode: TrustedPointerMode,
    );
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_code_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        Self::iterate_trusted_pointer_object_visitor_forwarder_ptr::<Code, 13>(obj, member, v, mode);
    }
}

impl IterateCodePointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ExternalPointerSlotInvalidator,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(obj, member, v, mode)
    }
}

impl IterateCodePointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>(
            obj, member, v, mode,
        )
    }
}

impl IterateCodePointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ConcurrentMarkingVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<ConcurrentMarkingVisitor, MarkingVisitorBase<ConcurrentMarkingVisitor>>(
            obj, member, v, mode,
        )
    }
}

impl IterateCodePointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut MainMarkingVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, member, v, mode,
        )
    }
}

impl IterateCodePointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut SharedHeapObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<SharedHeapObjectVisitor, ObjectVisitor>(obj, member, v, mode)
    }
}

impl IterateCodePointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ScavengerCopiedObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>(obj, member, v, mode)
    }
}

impl IterateCodePointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ScavengerPromotedObjectVisitor,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>(obj, member, v, mode)
    }
}

impl<const N: i32> IterateCodePointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer::<YoungGenerationMarkingVisitorVtable<N>, ObjectVisitor>(
            obj, member, v, mode,
        )
    }
}

impl IterateCodePointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_code_pointer(
        obj: TaggedHeapObject,
        member: *mut TrustedPointerMember<Code>,
        v: *mut ObjectVisitorForwarder,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_code_pointer_object_visitor_forwarder(obj, member, v, mode)
    }
}

pub trait IterateSelfTrustedPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: TagRange, v: *mut ObjectVisitor);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_self_trusted_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        tag_range: TagRange,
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

impl IterateSelfTrustedPointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ExternalPointerSlotInvalidator, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

impl IterateSelfTrustedPointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

impl IterateSelfTrustedPointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, tag_range, v)
    }
}

impl IterateSelfTrustedPointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: TagRange, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, tag_range, v,
        )
    }
}

impl IterateSelfTrustedPointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut SharedHeapObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<SharedHeapObjectVisitor, ObjectVisitor>(obj, tag_range, v)
    }
}

impl IterateSelfTrustedPointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ScavengerCopiedObjectVisitor, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

impl IterateSelfTrustedPointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<ScavengerPromotedObjectVisitor, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

impl<const N: i32> IterateSelfTrustedPointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: TagRange,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<YoungGenerationMarkingVisitorVtable<N>, ObjectVisitor>(
            obj, tag_range, v,
        )
    }
}

impl IterateSelfTrustedPointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: TagRange, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_self_trusted_pointer_object_visitor_forwarder(obj, tag_range, v)
    }
}

pub trait IterateProtectedPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_protected_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor) {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        ((**(v as *const *const ObjectVisitorVtable)).visit_protected_pointer)(
            v,
            rt::same_bytes(host),
            rt::same_bytes(TrustedObject::raw_protected_pointer_field(host.arrow(), offset)),
        );
    }
}

impl IterateProtectedPointer<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) {
        BodyDescriptorBase::iterate_protected_pointer_2::<ExternalPointerSlotInvalidator, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateProtectedPointer<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_2::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>(
            obj, offset, v,
        )
    }
}

impl IterateProtectedPointer<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_2::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, offset, v)
    }
}

impl IterateProtectedPointer<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_2::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, offset, v,
        )
    }
}

impl IterateProtectedPointer<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_2::<SharedHeapObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateProtectedPointer<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_2::<ScavengerCopiedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateProtectedPointer<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) {
        BodyDescriptorBase::iterate_protected_pointer_2::<ScavengerPromotedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl<const N: i32> IterateProtectedPointer<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_2::<YoungGenerationMarkingVisitorVtable<N>, ObjectVisitor>(
            obj, offset, v,
        )
    }
}

impl IterateProtectedPointer<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_protected_pointer::<ObjectVisitorForwarder>(obj, offset, v)
    }
}

impl IterateProtectedPointer<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(obj, offset, v)
    }
}

pub trait IterateJsDispatchEntry<ObjectVisitor>: Sized {
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitor);
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut ObjectVisitorForwarder,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(HeapObject::relaxed_read_field(
            obj.arrow(),
            offset as usize,
        ));
        ObjectVisitorForwarder::visit_js_dispatch_table_entry(v, obj, handle);
    }

    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(HeapObject::relaxed_read_field(
            obj.arrow(),
            offset as usize,
        ));
        ObjectVisitor::visit_js_dispatch_table_entry(v as *mut ObjectVisitor, obj, handle);
    }
}

impl IterateJsDispatchEntry<ExternalPointerSlotInvalidator> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ExternalPointerSlotInvalidator) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<ExternalPointerSlotInvalidator, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateJsDispatchEntry<PromotedPageRecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<PromotedPageRecordMigratedSlotVisitor, ObjectVisitor>(
            obj, offset, v,
        )
    }
}

impl IterateJsDispatchEntry<ConcurrentMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ConcurrentMarkingVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(obj, offset, v)
    }
}

impl IterateJsDispatchEntry<MainMarkingVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut MainMarkingVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            obj, offset, v,
        )
    }
}

impl IterateJsDispatchEntry<SharedHeapObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut SharedHeapObjectVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<SharedHeapObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateJsDispatchEntry<ScavengerCopiedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerCopiedObjectVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<ScavengerCopiedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl IterateJsDispatchEntry<ScavengerPromotedObjectVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ScavengerPromotedObjectVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<ScavengerPromotedObjectVisitor, ObjectVisitor>(obj, offset, v)
    }
}

impl<const N: i32> IterateJsDispatchEntry<YoungGenerationMarkingVisitorVtable<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(
        obj: TaggedHeapObject,
        offset: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<YoungGenerationMarkingVisitorVtable<N>, ObjectVisitor>(
            obj, offset, v,
        )
    }
}

impl IterateJsDispatchEntry<ObjectVisitorForwarder> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut ObjectVisitorForwarder) {
        BodyDescriptorBase::iterate_js_dispatch_entry_object_visitor_forwarder(obj, offset, v)
    }
}

impl IterateJsDispatchEntry<RecordMigratedSlotVisitor> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: *mut RecordMigratedSlotVisitor) {
        BodyDescriptorBase::iterate_js_dispatch_entry_record_migrated_slot_visitor(obj, offset, v)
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

impl SizeOf<0> for HeapNumberBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HeapNumberBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf<0> for UninitializedHeapNumberBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        UninitializedHeapNumberBodyDescriptor::size_of(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedWrapperBodyDescriptor {
    pub _empty: u8,
}

impl HashSeedWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<HashSeedWrapper>() as i32 }
}

impl SizeOf<0> for HashSeedWrapperBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        HashSeedWrapperBodyDescriptor::size_of(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeTypeBodyDescriptor {
    pub _empty: u8,
}

impl SizeOf<0> for TurboshaftWord32RangeTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurboshaftWord32RangeTypeBodyDescriptor::size_of(p1, p2)
    }
}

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

impl SizeOf<0> for TurboshaftWord64RangeTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurboshaftWord64RangeTypeBodyDescriptor::size_of(p1, p2)
    }
}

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

impl SizeOf<0> for TurboshaftFloat64RangeTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurboshaftFloat64RangeTypeBodyDescriptor::size_of(p1, p2)
    }
}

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

impl SizeOf<0> for TurboshaftWord32SetTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftWord32SetTypeBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for TurboshaftWord64SetTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftWord64SetTypeBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for TurboshaftFloat64SetTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftFloat64SetTypeBodyDescriptor::size_of(map, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanBitsetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanBitsetType>() as i32 }
}

impl SizeOf<0> for TurbofanBitsetTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurbofanBitsetTypeBodyDescriptor::size_of(p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanRangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanRangeType>() as i32 }
}

impl SizeOf<0> for TurbofanRangeTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurbofanRangeTypeBodyDescriptor::size_of(p1, p2)
    }
}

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

impl SizeOf<0> for TurbofanOtherNumberConstantTypeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 {
        TurbofanOtherNumberConstantTypeBodyDescriptor::size_of(p1, p2)
    }
}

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

impl SizeOf_2 for JSObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSObjectBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf_2 for FastBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { FastBodyDescriptor::size_of(map, object) }
}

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

impl IterateBody<ExternalPointerSlotInvalidator> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSDateBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSDateBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSDateBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSDateBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSDateBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSDateBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSDateBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSDateBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSDateBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSDateBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSDateBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { JSDateBodyDescriptor::size_of(map, object) }
}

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
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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

impl IterateBody<ExternalPointerSlotInvalidator> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSRegExpBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSRegExpBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSRegExpBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSRegExpBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSRegExpBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSRegExpBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSRegExpBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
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

pub trait IterateBody_2<T, U, V>: Sized {
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut T);
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for RegExpDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        RegExpDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for RegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { RegExpDataBodyDescriptor::size_of(map, obj) }
}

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
            TagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for AtomRegExpDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AtomRegExpDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for AtomRegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        AtomRegExpDataBodyDescriptor::size_of(map, obj)
    }
}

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
            TagRange::new(REGEXP_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for IrRegExpDataBodyDescriptor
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

impl SizeOf<0> for IrRegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { IrRegExpDataBodyDescriptor::size_of(map, obj) }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for RegExpDataWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<RegExpData, ObjectVisitor, { REGEXP_DATA_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        RegExpDataWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for RegExpDataWrapperBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        RegExpDataWrapperBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for ScopeInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ScopeInfoBodyDescriptor::size_of(map, raw_object)
    }
}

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
        FeedbackVector::size_for(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(
            unchecked_cast_heap_object::<Tagged<FeedbackVector>>(obj).arrow(),
        )) as i32)
    }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for FeedbackVectorBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FeedbackVectorBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for FeedbackVectorBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        FeedbackVectorBodyDescriptor::size_of(map, obj)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for DescriptorArrayBodyDescriptor
where
    BodyDescriptorBase:
        IteratePointer<ObjectVisitor> + IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DescriptorArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for DescriptorArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        DescriptorArrayBodyDescriptor::size_of(map, obj)
    }
}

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
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateCustomWeakPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            Self::TARGET_OFFSET,
            v,
        );
        <BodyDescriptorBase as IterateCustomWeakPointer<ObjectVisitor>>::iterate_custom_weak_pointer(
            obj,
            Self::TARGET_OFFSET,
            v,
        );
        <BodyDescriptorBase as IterateCustomWeakPointer<ObjectVisitor>>::iterate_custom_weak_pointer(
            obj,
            Self::UNREGISTER_TOKEN_OFFSET,
            v,
        );
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::UNREGISTER_TOKEN_OFFSET + TAGGED_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WeakCellBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateCustomWeakPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WeakCellBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WeakCellBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WeakCellBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateCustomWeakPointer<ObjectVisitor>
            + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSWeakRef, base.base.properties_or_hash) as i32,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        <BodyDescriptorBase as IterateCustomWeakPointer<ObjectVisitor>>::iterate_custom_weak_pointer(
            obj,
            offset_of!(JSWeakRef, target) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitor>>::iterate_js_object_body_impl(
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

impl IterateBody<ExternalPointerSlotInvalidator> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSWeakRefBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSWeakRefBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSWeakRefBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSWeakRefBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSWeakRefBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSWeakRefBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for JSProxyBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        JSProxyBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for JSProxyBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSProxyBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateCustomWeakPointer<ObjectVisitor>
            + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSFinalizationRegistry, base.base.properties_or_hash) as i32,
            offset_of!(JSFinalizationRegistry, next_dirty) as i32,
            v,
        );
        <BodyDescriptorBase as IterateCustomWeakPointer<ObjectVisitor>>::iterate_custom_weak_pointer(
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl IterateBody<ExternalPointerSlotInvalidator> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl SizeOf_2 for JSFinalizationRegistryBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSFinalizationRegistryBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for AllocationSiteBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AllocationSiteBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for AllocationSiteBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        AllocationSiteBodyDescriptor::size_of(map, object)
    }
}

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
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateJsDispatchEntry<ObjectVisitor>
            + IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        // Iterate JSFunction header fields up to dispatch handle field.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Self::START_OFFSET,
            Self::DISPATCH_HANDLE_OFFSET,
            v,
        );
        <BodyDescriptorBase as IterateJsDispatchEntry<ObjectVisitor>>::iterate_js_dispatch_entry(
            obj,
            Self::DISPATCH_HANDLE_OFFSET,
            v,
        );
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl IterateBody<ExternalPointerSlotInvalidator> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSFunctionBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSFunctionBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSFunctionBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSFunctionBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSFunctionBodyDescriptor::size_of(map, object)
    }
}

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
                TagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        ObjectVisitor: VisitPointers_2,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSObject with wrapper field.
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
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
                TagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            ObjectVisitor,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: heap::VisitCppHeapPointer + VisitPointers_2 + heap::VisitExternalPointer,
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
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(JSArrayBuffer, extension) as i32,
                TagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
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

impl IterateBody<ExternalPointerSlotInvalidator> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_2::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_2::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSArrayBufferBodyDescriptor::iterate_body::<
            MainMarkingVisitor,
            MarkingVisitorBase<MainMarkingVisitor>,
            MarkingVisitorBase<MainMarkingVisitor>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSArrayBufferBodyDescriptor::iterate_body::<SharedHeapObjectVisitor, ObjectVisitor, ObjectVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body::<
            ScavengerCopiedObjectVisitor,
            ObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body::<
            ScavengerPromotedObjectVisitor,
            ObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSArrayBufferBodyDescriptor::iterate_body_3::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_3::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSArrayBufferBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSArrayBufferBodyDescriptor::size_of(map, object)
    }
}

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

impl IterateBody<ExternalPointerSlotInvalidator> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSTypedArrayBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSTypedArrayBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSTypedArrayBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSTypedArrayBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for JSTypedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSTypedArrayBodyDescriptor::size_of(map, object)
    }
}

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

impl IterateBody<ExternalPointerSlotInvalidator> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body_external_pointer_slot_invalidator(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSDataViewOrRabGsabDataViewBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl SizeOf_2 for JSDataViewOrRabGsabDataViewBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSDataViewOrRabGsabDataViewBodyDescriptor::size_of(map, object)
    }
}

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
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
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
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: heap::VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::with_tag_range(&raw mut (*external.arrow()).value, EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Map::instance_size(map.arrow()) }
}

impl IterateBody<ExternalPointerSlotInvalidator> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_2::<PromotedPageRecordMigratedSlotVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_2::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body::<
            ConcurrentMarkingVisitor,
            MarkingVisitorBase<ConcurrentMarkingVisitor>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        JSExternalObjectBodyDescriptor::iterate_body::<MainMarkingVisitor, MarkingVisitorBase<MainMarkingVisitor>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<SharedHeapObjectVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        JSExternalObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor, ObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body::<
            ScavengerCopiedObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body::<
            ScavengerPromotedObjectVisitor,
            ScavengerObjectVisitorBase<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>,
        >(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        JSExternalObjectBodyDescriptor::iterate_body_3::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_3::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl SizeOf_2 for JSExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        JSExternalObjectBodyDescriptor::size_of(map, object)
    }
}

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
        ObjectVisitor: heap::VisitExternalPointer,
    {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: TagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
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
        let tag_range: TagRange = if HeapLayout::in_writable_shared_space(obj) {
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

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for ForeignBodyDescriptor
where
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ForeignBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for ForeignBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        ForeignBodyDescriptor::size_of(map, object)
    }
}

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
        ObjectVisitor: heap::VisitCppHeapPointer,
    {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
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
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(&raw mut (*managed.arrow()).cpp_gc_wrapper),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CppGCManagedBase::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for CppGCManagedBaseBodyDescriptor
where
    T: VisitCppHeapPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        CppGCManagedBaseBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for CppGCManagedBaseBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        CppGCManagedBaseBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy, Derived: Copy> IterateBody_2<ObjectVisitor, (), ()>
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for SwissNameDictionaryBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SwissNameDictionaryBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for SwissNameDictionaryBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        SwissNameDictionaryBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for ByteArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { ByteArrayBodyDescriptor::size_of(map, obj) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedByteArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        PrimitiveArrayBaseTrustedByteArray::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedByteArray>>(obj).arrow()
                as *const PrimitiveArrayBaseTrustedByteArray,
        )
    }
}

impl SizeOf<0> for TrustedByteArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TrustedByteArrayBodyDescriptor::size_of(map, obj)
    }
}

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
            TagRange::new(BYTECODE_ARRAY_TRUSTED_POINTER_TAG),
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

pub trait IterateBody_3<ObjectVisitor>: Sized {
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor);
}

impl<ObjectVisitor: Copy> IterateBody_3<ObjectVisitor> for BytecodeArrayBodyDescriptor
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

pub trait SizeOf_3<T>: Sized {
    unsafe fn size_of_(map: Tagged<Map>, obj: Tagged<T>) -> i32;
}

impl SizeOf_3<BytecodeArray> for BytecodeArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: Tagged<BytecodeArray>) -> i32 {
        BytecodeArrayBodyDescriptor::size_of(map, obj)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for BytecodeWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<BytecodeArray, ObjectVisitor, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        BytecodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for BytecodeWrapperBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        BytecodeWrapperBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for BigIntBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { BigIntBodyDescriptor::size_of(map, obj) }
}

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

impl SizeOf<0> for FixedDoubleArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        FixedDoubleArrayBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf<0> for FeedbackMetadataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        FeedbackMetadataBodyDescriptor::size_of(map, obj)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for PreparseDataBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        PreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for PreparseDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { PreparseDataBodyDescriptor::size_of(map, obj) }
}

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
            TagRange::new(INTERPRETER_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for InterpreterDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InterpreterDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for InterpreterDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        InterpreterDataBodyDescriptor::size_of(map, raw_object)
    }
}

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
            TagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for UncompiledDataWithoutPreparseDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithoutPreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for UncompiledDataWithoutPreparseDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        UncompiledDataWithoutPreparseDataBodyDescriptor::size_of(map, raw_object)
    }
}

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
            TagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for UncompiledDataWithPreparseDataBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithPreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for UncompiledDataWithPreparseDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        UncompiledDataWithPreparseDataBodyDescriptor::size_of(map, raw_object)
    }
}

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
            TagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()>
    for UncompiledDataWithoutPreparseDataWithJobBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithoutPreparseDataWithJobBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for UncompiledDataWithoutPreparseDataWithJobBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        UncompiledDataWithoutPreparseDataWithJobBodyDescriptor::size_of(map, raw_object)
    }
}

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
            TagRange::new(UNCOMPILED_DATA_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for UncompiledDataWithPreparseDataAndJobBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        UncompiledDataWithPreparseDataAndJobBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for UncompiledDataWithPreparseDataAndJobBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        UncompiledDataWithPreparseDataAndJobBodyDescriptor::size_of(map, raw_object)
    }
}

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

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for SharedFunctionInfoBodyDescriptor
where
    T: VisitTrustedPointer,
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        SharedFunctionInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for SharedFunctionInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        SharedFunctionInfoBodyDescriptor::size_of(map, raw_object)
    }
}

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
            TagRange::new(DEBUG_INFO_TRUSTED_POINTER_TAG),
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
            TagRange::new(DEBUG_INFO_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for DebugInfoBodyDescriptor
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

impl SizeOf<0> for DebugInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { DebugInfoBodyDescriptor::size_of(map, obj) }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for PrototypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        PrototypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for PrototypeInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        PrototypeInfoBodyDescriptor::size_of(map, obj)
    }
}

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

impl SizeOf_2 for BodyDescriptorImpl {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { BodyDescriptorImpl::size_of(map, object) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleBodyDescriptor {
    pub _empty: u8,
}

impl HoleBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<Hole>() as i32 }
}

impl SizeOf<0> for HoleBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { HoleBodyDescriptor::size_of(map, object) }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmTypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmTypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmTypeInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmTypeInfoBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for WasmFuncRefBodyDescriptor
where
    T: VisitTrustedPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmFuncRefBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmFuncRefBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmFuncRefBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmResumeDataBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor>
        + IterateTrustedPointer<WasmSuspenderObject, ObjectVisitor, { WASM_SUSPENDER_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmResumeDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmResumeDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmResumeDataBodyDescriptor::size_of(map, object)
    }
}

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
        ObjectVisitor: heap::VisitExternalPointer,
    {
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(WasmStackObject, stack) as i32,
                TagRange::new(WASM_STACK_MEMORY_TAG),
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
                TagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmStackObject::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for WasmStackObjectBodyDescriptor
where
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmStackObjectBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmStackObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmStackObjectBodyDescriptor::size_of(map, object)
    }
}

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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmSuspendingObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl SizeOf_2 for WasmSuspendingObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmSuspendingObjectBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

impl SizeOf_2 for WasmInstanceObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmInstanceObjectBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmTagObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmTagObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmTagObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

impl SizeOf_2 for WasmTagObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmTagObjectBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmImportDataBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmImportDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmImportDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmImportDataBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(WASM_INTERNAL_FUNCTION_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmInternalFunctionBodyDescriptor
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

impl SizeOf<0> for WasmInternalFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmInternalFunctionBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmExportedFunctionDataBodyDescriptor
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

impl SizeOf<0> for WasmExportedFunctionDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmExportedFunctionDataBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmCapiFunctionDataBodyDescriptor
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

impl SizeOf<0> for WasmCapiFunctionDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmCapiFunctionDataBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(WASM_SUSPENDER_TRUSTED_POINTER_TAG),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmSuspenderObjectBodyDescriptor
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

impl SizeOf<0> for WasmSuspenderObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmSuspenderObjectBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(tag),
            v,
        );
        for offset in rt::values(
            array::<u16, 13>::begin_const(TAGGED_FIELD_OFFSETS.p()).__i,
            array::<u16, 13>::end_const(TAGGED_FIELD_OFFSETS.p()).__i,
        ) {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(obj, offset as i32, v);
        }
        for offset in rt::values(
            array::<u16, 8>::begin_const(PROTECTED_FIELD_OFFSETS.p()).__i,
            array::<u16, 8>::end_const(PROTECTED_FIELD_OFFSETS.p()).__i,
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
            array::<u16, 13>::begin_const(TAGGED_FIELD_OFFSETS.p()).__i,
            array::<u16, 13>::end_const(TAGGED_FIELD_OFFSETS.p()).__i,
        ) {
            BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(obj, offset as i32, v);
        }
        for offset in rt::values(
            array::<u16, 8>::begin_const(PROTECTED_FIELD_OFFSETS.p()).__i,
            array::<u16, 8>::end_const(PROTECTED_FIELD_OFFSETS.p()).__i,
        ) {
            BodyDescriptorBase::iterate_protected_pointer::<RecordMigratedSlotVisitor>(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmTrustedInstanceData::SIZE as i32 }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmTrustedInstanceDataBodyDescriptor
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

impl SizeOf<0> for WasmTrustedInstanceDataBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmTrustedInstanceDataBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmTableObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmTableObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmTableObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

impl SizeOf_2 for WasmTableObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmTableObjectBodyDescriptor::size_of(map, object)
    }
}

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
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

impl SizeOf_2 for WasmGlobalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmGlobalObjectBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(tag),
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

impl<ObjectVisitor: Copy> IterateBody_3<ObjectVisitor> for WasmDispatchTableBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmDispatchTableBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf_3<WasmDispatchTable> for WasmDispatchTableBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: Tagged<WasmDispatchTable>) -> i32 {
        WasmDispatchTableBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_3<ObjectVisitor> for WasmDispatchTableForImportsBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmDispatchTableForImportsBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf_3<WasmDispatchTableForImports> for WasmDispatchTableForImportsBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: Tagged<WasmDispatchTableForImports>) -> i32 {
        WasmDispatchTableForImportsBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmArrayBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmArrayBodyDescriptor::size_of(map, object)
    }
}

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
        T: marking_visitor::VisitPointer,
    {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if StructTypeBase::is_descriptor(type_ as *const StructTypeBase) {
            // The associated Map is stored where the first field would otherwise be.
            <T as marking_visitor::VisitPointer>::visit_pointer(
                v as *mut T,
                wasm_struct.base,
                WasmStruct::raw_field(wasm_struct.arrow(), 0),
            );
        }
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(type_ as *const StructTypeBase) {
            let offset = StructTypeBase::field_offset(type_ as *const StructTypeBase, i) as i32;
            if CanonicalStructType::field(type_, i).base.is_ref() {
                <T as marking_visitor::VisitPointer>::visit_pointer(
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for WasmStructBodyDescriptor
where
    ObjectVisitor: VisitPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        WasmStructBodyDescriptor::iterate_body_2::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for WasmStructBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmStructBodyDescriptor::size_of(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNullBodyDescriptor {
    pub _empty: u8,
}

impl WasmNullBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmNull::SIZE }
}

impl SizeOf<0> for WasmNullBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmNullBodyDescriptor::size_of(map, object)
    }
}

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

impl IterateBody<ExternalPointerSlotInvalidator> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ExternalPointerSlotInvalidator,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body_external_pointer_slot_invalidator(map, obj, object_size, v)
    }
}

impl IterateBody<PromotedPageRecordMigratedSlotVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<PromotedPageRecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ConcurrentMarkingVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ConcurrentMarkingVisitor,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<ConcurrentMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<MainMarkingVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut MainMarkingVisitor) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<MainMarkingVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<SharedHeapObjectVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut SharedHeapObjectVisitor) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<SharedHeapObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ObjectVisitorForwarder> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitorForwarder) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<ObjectVisitorForwarder>(map, obj, object_size, v)
    }
}

impl IterateBody<RecordMigratedSlotVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<RecordMigratedSlotVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerCopiedObjectVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerCopiedObjectVisitor,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<ScavengerCopiedObjectVisitor>(map, obj, object_size, v)
    }
}

impl IterateBody<ScavengerPromotedObjectVisitor> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ScavengerPromotedObjectVisitor,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<ScavengerPromotedObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitorVtable<N>> for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut YoungGenerationMarkingVisitorVtable<N>,
    ) {
        WasmMemoryObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitorVtable<N>>(map, obj, object_size, v)
    }
}

impl SizeOf_2 for WasmMemoryObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        WasmMemoryObjectBodyDescriptor::size_of(map, object)
    }
}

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
        ObjectVisitor: heap::VisitCppHeapPointer + heap::VisitExternalPointer,
    {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
            v,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {
            return;
        }
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            ExternalPointerSlot::from_1_1(&raw mut (*string.arrow()).resource_data),
        );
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
    pub unsafe fn iterate_body_promoted_page_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut PromotedPageRecordMigratedSlotVisitor,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {}
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
            obj,
            CppHeapPointerSlot::from_cpp_heap_pointer_member(
                &raw mut (*(string.arrow() as *mut UncachedExternalString)).resource,
            ),
        );
        if ExternalString::is_uncached(string.arrow()) {}
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        let type_ = Map::instance_type(map.arrow());
        let is_uncached = (type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag;
        (if is_uncached { size_of::<UncachedExternalString>() } else { size_of::<ExternalString>() }) as i32
    }
}

impl<ObjectVisitor: Copy, T: Copy, U: Copy> IterateBody_2<ObjectVisitor, T, U> for ExternalStringBodyDescriptor
where
    T: VisitCppHeapPointer,
    U: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ExternalStringBodyDescriptor::iterate_body_2::<ObjectVisitor, T, U>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for ExternalStringBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        ExternalStringBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf<0> for CoverageInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        CoverageInfoBodyDescriptor::size_of(map, object)
    }
}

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
    pub const RELOC_MODE_MASK: i32 = 30910;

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for InstructionStreamBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InstructionStreamBodyDescriptor::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for InstructionStreamBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        InstructionStreamBodyDescriptor::size_of(map, object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for MapBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        MapBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for MapBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { MapBodyDescriptor::size_of(map, obj) }
}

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
                ((**(v as *const *const ObjectVisitorVtable)).visit_pointer)(
                    v,
                    rt::same_bytes(wasm_struct.base),
                    rt::same_bytes(WasmCustomMap::raw_field(wasm_struct.arrow(), offset)),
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for DataHandlerBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DataHandlerBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for DataHandlerBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        DataHandlerBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf<0> for ContextBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ContextBodyDescriptor::size_of(map, raw_object)
    }
}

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
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut SharedHeapObjectVisitor,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers::<SharedHeapObjectVisitor>(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointers::<SharedHeapObjectVisitor>(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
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
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers::<RecordMigratedSlotVisitor>(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointers_record_migrated_slot_visitor(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        ObjectVisitor::visit_cpp_heap_pointer(
            v as *mut ObjectVisitor,
            obj,
            HeapObject::raw_cpp_heap_pointer_field(obj.arrow(), NativeContext::MICROTASK_QUEUE_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { NativeContext::SIZE as i32 }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for NativeContextBodyDescriptor
where
    ObjectVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>
        + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        NativeContextBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for NativeContextBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        NativeContextBodyDescriptor::size_of(map, object)
    }
}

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
            TagRange::new(CODE_TRUSTED_POINTER_TAG),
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
            TagRange::new(CODE_TRUSTED_POINTER_TAG),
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
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IterateJsDispatchEntry<ObjectVisitor>,
        ObjectVisitor: VisitMapPointer + VisitPointers + mark_compact::VisitInstructionStreamPointer,
    {
        <BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitor>>::iterate_self_trusted_pointer(
            obj,
            TagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers::<ObjectVisitor>(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsDispatchEntry<ObjectVisitor>>::iterate_js_dispatch_entry(
            obj,
            Code::DISPATCH_HANDLE_OFFSET as i32,
            v,
        );
        <ObjectVisitor as mark_compact::VisitInstructionStreamPointer>::visit_instruction_stream_pointer(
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
        BodyDescriptorBase::iterate_js_dispatch_entry_record_migrated_slot_visitor(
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

impl<ObjectVisitor: Copy, T: Copy, U: Copy> IterateBody_2<ObjectVisitor, T, U> for CodeBodyDescriptor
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

impl SizeOf<0> for CodeBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CodeBodyDescriptor::size_of(map, object) }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for CodeWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateCodePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        CodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for CodeWrapperBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { CodeWrapperBodyDescriptor::size_of(map, obj) }
}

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
        ObjectVisitor: heap::VisitCppHeapPointer,
    {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            <ObjectVisitor as heap::VisitCppHeapPointer>::visit_cpp_heap_pointer(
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
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut RecordMigratedSlotVisitor,
    ) {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer::<RecordMigratedSlotVisitor>(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            ObjectVisitor::visit_cpp_heap_pointer(
                v as *mut ObjectVisitor,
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

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for EmbedderDataArrayBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor>,
    T: VisitCppHeapPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        EmbedderDataArrayBodyDescriptor::iterate_body_2::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for EmbedderDataArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        EmbedderDataArrayBodyDescriptor::size_of(map, object)
    }
}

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
            BodyDescriptorBase::iterate_ephemeron::<ExternalPointerSlotInvalidator>(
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for EphemeronHashTableBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateEphemeron<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        EphemeronHashTableBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for EphemeronHashTableBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        EphemeronHashTableBodyDescriptor::size_of(map, object)
    }
}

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
                TagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        ExternalPointerSlotInvalidator::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                TagRange::new(ACCESSOR_INFO_SETTER_TAG),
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
                TagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        <T as VisitExternalPointer>::visit_external_pointer(
            v as *mut T,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                TagRange::new(ACCESSOR_INFO_SETTER_TAG),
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
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: heap::VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, getter) as i32,
                TagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(AccessorInfo, setter) as i32,
                TagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { AccessorInfo::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for AccessorInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        AccessorInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for AccessorInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        AccessorInfoBodyDescriptor::size_of(map, object)
    }
}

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
                    TagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            ExternalPointerSlotInvalidator::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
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
                    TagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            <T as VisitExternalPointer>::visit_external_pointer(
                v as *mut T,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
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
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: heap::VisitExternalPointer,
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
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, getter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, setter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, query) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, deleter) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, definer) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, index_of) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
                v,
                obj,
                HeapObject::raw_external_pointer_field(
                    obj.arrow(),
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    TagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { InterceptorInfo::SIZE }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for InterceptorInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        InterceptorInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for InterceptorInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        InterceptorInfoBodyDescriptor::size_of(map, object)
    }
}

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
                TagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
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
                TagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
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
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ObjectVisitor: heap::VisitExternalPointer,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <ObjectVisitor as heap::VisitExternalPointer>::visit_external_pointer(
            v,
            obj,
            HeapObject::raw_external_pointer_field(
                obj.arrow(),
                offset_of!(FunctionTemplateInfo, callback) as i32,
                TagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        size_of::<FunctionTemplateInfo>() as i32
    }
}

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for FunctionTemplateInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    T: VisitExternalPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FunctionTemplateInfoBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for FunctionTemplateInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FunctionTemplateInfoBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf<0> for FixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        FixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseTrustedFixedArray::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBaseTrustedFixedArray,
        )
    }
}

impl SizeOf<0> for TrustedFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TrustedFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for ProtectedFixedArrayBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ProtectedFixedArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for ProtectedFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ProtectedFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElementsBodyDescriptor {
    pub _empty: u8,
}

impl SloppyArgumentsElementsBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseSloppyArgumentsElements::allocated_size(
            unchecked_cast_heap_object::<Tagged<SloppyArgumentsElements>>(raw_object).arrow()
                as *const TaggedArrayBaseSloppyArgumentsElements,
        )
    }
}

impl SizeOf<0> for SloppyArgumentsElementsBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        SloppyArgumentsElementsBodyDescriptor::size_of(map, raw_object)
    }
}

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

impl SizeOf<0> for RegExpMatchInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        RegExpMatchInfoBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListBodyDescriptor {
    pub _empty: u8,
}

impl ArrayListBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseArrayList::allocated_size(
            unchecked_cast_heap_object::<Tagged<ArrayList>>(raw_object).arrow() as *const TaggedArrayBaseArrayList
        )
    }
}

impl SizeOf<0> for ArrayListBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ArrayListBodyDescriptor::size_of(map, raw_object)
    }
}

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

impl SizeOf<0> for WeakArrayListBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        WeakArrayListBodyDescriptor::size_of(map, raw_object)
    }
}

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

impl SizeOf<0> for ObjectBoilerplateDescriptionBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ObjectBoilerplateDescriptionBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackCellBodyDescriptor {
    pub _empty: u8,
}

impl FeedbackCellBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: *mut ObjectVisitor,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor> + IterateJsDispatchEntry<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(FeedbackCell, value) as i32,
            v,
        );
        <BodyDescriptorBase as IterateJsDispatchEntry<ObjectVisitor>>::iterate_js_dispatch_entry(
            obj,
            offset_of!(FeedbackCell, dispatch_handle) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<FeedbackCell>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for FeedbackCellBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor> + IterateJsDispatchEntry<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        FeedbackCellBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for FeedbackCellBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FeedbackCellBodyDescriptor::size_of(map, object)
    }
}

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

impl SizeOf<0> for ClosureFeedbackCellArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ClosureFeedbackCellArrayBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableBodyDescriptor {
    pub _empty: u8,
}

impl ScriptContextTableBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseScriptContextTable::allocated_size(
            unchecked_cast_heap_object::<Tagged<ScriptContextTable>>(raw_object).arrow()
                as *const TaggedArrayBaseScriptContextTable,
        )
    }
}

impl SizeOf<0> for ScriptContextTableBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ScriptContextTableBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<WeakFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
        )
    }
}

impl SizeOf<0> for WeakFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        WeakFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakHomomorphicFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        <TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>>::allocated_size(
            unchecked_cast_heap_object::<Tagged<WeakHomomorphicFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBase<WeakHomomorphicFixedArray, UnionHeapObject>,
        )
    }
}

impl SizeOf<0> for WeakHomomorphicFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        WeakHomomorphicFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedWeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TaggedArrayBaseTrustedWeakFixedArray::allocated_size(
            unchecked_cast_heap_object::<Tagged<TrustedWeakFixedArray>>(raw_object).arrow()
                as *const TaggedArrayBaseTrustedWeakFixedArray,
        )
    }
}

impl SizeOf<0> for TrustedWeakFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        TrustedWeakFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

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
        T: marking_visitor::VisitProtectedPointer_2,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            <T as marking_visitor::VisitProtectedPointer_2>::visit_protected_pointer(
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
        ObjectVisitor: mark_compact::VisitProtectedPointer,
    {
        let host = trusted_cast::<TaggedHeapObject, Tagged<TrustedObject>, TrustedObject, HeapObject>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            <ObjectVisitor as mark_compact::VisitProtectedPointer>::visit_protected_pointer(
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

impl<ObjectVisitor: Copy, T: Copy> IterateBody_2<ObjectVisitor, T, ()> for ProtectedWeakFixedArrayBodyDescriptor
where
    T: marking_visitor::VisitProtectedPointer_2,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        ProtectedWeakFixedArrayBodyDescriptor::iterate_body::<ObjectVisitor, T>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for ProtectedWeakFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        ProtectedWeakFixedArrayBodyDescriptor::size_of(map, raw_object)
    }
}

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
        T: marking_visitor::VisitPointer,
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
            <T as marking_visitor::VisitPointer>::visit_pointer(v as *mut T, host.base, slot);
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

impl<ObjectVisitor: Copy> IterateBody_2<ObjectVisitor, (), ()> for DoubleStringCacheBodyDescriptor
where
    ObjectVisitor: VisitPointer,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: *mut ObjectVisitor) {
        DoubleStringCacheBodyDescriptor::iterate_body_2::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl SizeOf<0> for DoubleStringCacheBodyDescriptor {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        DoubleStringCacheBodyDescriptor::size_of(map, raw_object)
    }
}
