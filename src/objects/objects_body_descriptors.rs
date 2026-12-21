// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-body-descriptors-inl.h, src/objects/objects-body-descriptors.h

use std::marker::PhantomData;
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
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::codegen::reloc_info::{RelocInfoMode, RelocIterator};
use crate::src::common::globals::{ACQUIRE_LOAD, EMBEDDER_DATA_SLOT_SIZE, TAGGED_SIZE, TrustedPointerMode};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme};
use crate::src::heap::concurrent_marking::ConcurrentMarkingVisitor;
use crate::src::heap::heap::ExternalPointerSlotInvalidator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::{
    IterateBody, IterateBodyExternalPointerSlotInvalidator, IterateBodyExternalPointerSlotInvalidator_2, IterateBody_2,
    NewSpaceVisitor, SizeOf, SizeOfWithObj, SizeOf_2,
};
use crate::src::heap::mark_compact::{MainMarkingVisitor, RecordMigratedSlotVisitor, SharedHeapObjectVisitor};
use crate::src::heap::marking_visitor::{
    MarkingVisitorBase, ProcessStrongHeapObject, ProcessStrongHeapObjectCompressedObjectSlot,
    ProcessStrongHeapObjectInstructionStreamSlot, ProcessStrongHeapObjectProtectedMaybeObjectSlot,
    ProcessWeakHeapObject, ProcessWeakHeapObjectProtectedMaybeObjectSlot,
};
use crate::src::heap::scavenger::{
    ObjectAge, ScavengerCopiedObjectVisitor, ScavengerObjectVisitorBase, ScavengerPromotedObjectVisitor,
    VisitPointersImpl, VisitPointersImplCompressedMaybeObjectSlot,
};
use crate::src::heap::sweeper::PromotedPageRecordMigratedSlotVisitor;
use crate::src::heap::visit_object::ObjectVisitorForwarder;
use crate::src::heap::young_generation_marking_visitor::YoungGenerationMarkingVisitor;
use crate::src::objects::visitors;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{cast, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{CompressedObjectSlot, InstructionStreamSlot, ProtectedPointerSlot};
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
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase, TrustedFixedArray,
    TrustedWeakFixedArray, WeakArrayList, WeakFixedArray, WeakHomomorphicFixedArray,
};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedDoubleArray, TrustedByteArray};
use crate::src::objects::foreign::Foreign;
use crate::src::objects::hash_seed_wrapper::HashSeedWrapper;
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, EphemeronHashTable, EphemeronHashTableShape, HashTable, ObjectHashTableBase,
};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::{UNCACHED_EXTERNAL_STRING_MASK, kUncachedExternalStringTag};
use crate::src::objects::instruction_stream::InstructionStream;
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
use crate::src::objects::ordered_hash_table::{NumberOfBuckets_2, SmallOrderedHashTableImpl};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::{
    InterpreterData, PreparseData, SharedFunctionInfo, UncompiledDataWithPreparseData,
    UncompiledDataWithPreparseDataAndJob, UncompiledDataWithoutPreparseData, UncompiledDataWithoutPreparseDataWithJob,
};
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot, TrustedPointerSlot};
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
use crate::src::wasm::wasm_objects::{
    PROTECTED_FIELD_OFFSETS, TAGGED_FIELD_OFFSETS, WasmArray, WasmCapiFunctionData, WasmCustomMap, WasmDispatchTable,
    WasmDispatchTableForImports, WasmExportedFunctionData, WasmFuncRef, WasmFunctionData, WasmGlobalObject,
    WasmImportData, WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmNull, WasmResumeData,
    WasmStackObject, WasmStruct, WasmSuspenderObject, WasmSuspendingObject, WasmTableObject, WasmTagObject,
    WasmTrustedInstanceData, WasmTypeInfo,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::struct_types::StructTypeBase};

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

impl FixedRangeBodyDescriptor<12, 20> {
    pub const START_OFFSET: i32 = 12;

    pub const END_OFFSET: i32 = 20;
}

impl<const START_OFFSET: i32, const END_OFFSET: i32> FixedRangeBodyDescriptor<START_OFFSET, END_OFFSET> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(map: Tagged<Map>, obj: TaggedHeapObject, v: Ptr<ObjectVisitor>)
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        Self::iterate_body(map, obj, v);
    }
}

impl<ObjectVisitor: Copy, const START_OFFSET: i32, const END_OFFSET: i32> IterateBody<ObjectVisitor, 0, 0>
    for FixedRangeBodyDescriptor<START_OFFSET, END_OFFSET>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
    // DCHECK_EQ(kSize, map->instance_size());
    pub unsafe fn size_of<const N: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { N }
}

impl<const START_OFFSET: i32, const END_OFFSET: i32, const SIZE: i32, const N: i32> SizeOf<N, 0>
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, START_OFFSET, object_size, v);
    }
}

impl<ObjectVisitor: Copy, const START_OFFSET: i32> IterateBody<ObjectVisitor, 0, 0>
    for SuffixRangeBodyDescriptor<START_OFFSET>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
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

impl<ObjectVisitor: Copy, const START_OFFSET: i32> IterateBody<ObjectVisitor, 0, 0>
    for SuffixRangeWeakBodyDescriptor<START_OFFSET>
where
    BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj, 4, END_OFFSET, v,
        );
    }

    #[inline]
    // DCHECK_EQ(kSize, map->instance_size());
    pub unsafe fn size_of<const N: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { N }
}

impl<ObjectVisitor: Copy, const END_OFFSET: i32> IterateBody<ObjectVisitor, 0, 0>
    for FixedWeakBodyDescriptor<END_OFFSET>
where
    BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        FixedWeakBodyDescriptor::<END_OFFSET>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const END_OFFSET: i32, const N: i32> SizeOf<N, 0> for FixedWeakBodyDescriptor<END_OFFSET> {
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
    pub _of: PhantomData<ChildBodyDescriptor>,
}

impl<const N: i32> SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        FixedRangeBodyDescriptor::<4, 32>::iterate_body_i32(map, obj, object_size, v);
        FixedRangeBodyDescriptor::<32, N>::iterate_body_i32(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of<const M: i32>(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        // The child should know its full size.
        FixedBodyDescriptor::<32, N, N>::size_of::<M>(map, object)
    }
}

impl<ObjectVisitor: Copy, const N: i32> IterateBody<ObjectVisitor, 0, 0>
    for SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>>
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        SubclassBodyDescriptor::<FixedBodyDescriptor<32, N, N>>::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

impl<const N: i32, const M: i32> SizeOf<M, 0> for SubclassBodyDescriptor<FixedBodyDescriptor<32, N, N>> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        SubclassBodyDescriptor::<FixedBodyDescriptor<32, N, N>>::size_of::<M>(map, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStrongTrustedPointerBodyDescriptor<Base> {
    pub _empty: u8,
    pub _of: PhantomData<Base>,
}

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: BYTECODE_ARRAY_TRUSTED_POINTER_TAG, last: 13 },
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateTrustedPointerWithOffset<ObjectVisitor>,
    {
        FixedRangeBodyDescriptor::<8, 24>::iterate_body_i32(map, obj, object_size, v);
        <BodyDescriptorBase as IterateTrustedPointerWithOffset<ObjectVisitor>>::iterate_trusted_pointer(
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        FixedRangeBodyDescriptor::<8, N>::iterate_body_i32(map, obj, object_size, v);
    }
}

impl WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: 16, last: 16 },
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateTrustedPointerWithOffset<ObjectVisitor>,
    {
        FixedRangeBodyDescriptor::<8, 12>::iterate_body_i32(map, obj, object_size, v);
        <BodyDescriptorBase as IterateTrustedPointerWithOffset<ObjectVisitor>>::iterate_trusted_pointer(
            obj,
            4,
            v,
            TrustedPointerMode::Strong,
            CppHeapPointerTagRange { first: 16, last: 16 },
        );
    }
}

rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>> as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 24, 24>>
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor<8, 24, 24>>::iterate_body::<
            YoungGenerationMarkingVisitor<N>,
        >(map, obj, object_size, v)
    }
}

impl<const N: i32> IterateBody<RecordMigratedSlotVisitor, 0, 0>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, N, N>>
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor<8, N, N>>::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v)
    }
}

rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>> as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for WithStrongTrustedPointerBodyDescriptor<FixedBodyDescriptor<8, 12, 12>>
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WithStrongTrustedPointerBodyDescriptor::<FixedBodyDescriptor<8, 12, 12>>::iterate_body::<
            YoungGenerationMarkingVisitor<N>,
        >(map, obj, object_size, v)
    }
}

impl<const START_OFFSET: i32> FlexibleBodyDescriptor<START_OFFSET> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { object.size_from_map(map) }
}

impl<const START_OFFSET: i32> SizeOf<0, 0> for FlexibleBodyDescriptor<START_OFFSET> {
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        FlexibleBodyDescriptor::<START_OFFSET>::size_of(map, object)
    }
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer(obj, offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET, v);
                v.visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        Self: IteratePointers<ObjectVisitor> + IteratePointer<ObjectVisitor>,
    {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                <Self as IteratePointer<ObjectVisitor>>::iterate_pointer(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                v.cast::<visitors::ObjectVisitor>().visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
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
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            Self::iterate_pointers(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer_2(obj, offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET, v);
                v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            Self::iterate_pointers_young_generation_marking_visitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer_young_generation_marking_visitor(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                v.visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::iterate_pointers_young_generation_marking_visitor(obj, start_offset, end_offset, v);
    }

    /// Treats all header and in-object fields in the range as tagged.
    #[inline]
    pub unsafe fn iterate_js_object_body_without_embedder_fields_impl<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        Self: IteratePointers<ObjectVisitor>,
    {
        // This body iteration assumes that there's no embedder fields.
        // DCHECK_IMPLIES(JSObject::may_have_embedder_fields(map),
        //     UncheckedCast<JSObject>(obj)->get_embedder_field_count(map) == 0);
        <Self as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn iterate_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_pointers(
            obj,
            obj.raw_field(start_offset),
            obj.raw_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_pointers_2<ObjectVisitor: Copy, const N: i32>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImpl,
    {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.cast::<NewSpaceVisitor<ObjectVisitor>>().visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>().visit_pointers(
            obj,
            obj.raw_field(start_offset),
            obj.raw_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_pointers_young_generation_marking_visitor<const N: i32>(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer<ObjectVisitor: Copy>(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.cast::<visitors::ObjectVisitor>().visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer_2<ObjectVisitor: Copy>(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>)
    where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer_young_generation_marking_visitor<const N: i32>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_2<ObjectVisitor: Copy, const N: i32>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImplCompressedMaybeObjectSlot,
    {
        v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>().visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_young_generation_marking_visitor<const N: i32>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        v.visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.cast::<visitors::ObjectVisitor>()
            .visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_young_generation_marking_visitor<const N: i32>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointers<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_custom_weak_pointers(
            obj,
            obj.raw_field(start_offset),
            obj.raw_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_ephemeron<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_ephemeron(
            obj,
            index,
            obj.raw_field(key_offset),
            obj.raw_field(value_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_custom_weak_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_trusted_pointer(
            obj,
            obj.raw_trusted_pointer_field(offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_trusted_pointer(
            obj,
            obj.raw_trusted_pointer_field(offset, tag_range),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer<ObjectVisitor: Copy, T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_trusted_pointer(obj, TrustedPointerSlot::new::<_, N>(member), mode);
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_ptr<ObjectVisitor: Copy, T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_trusted_pointer(
            obj,
            TrustedPointerSlot::from_ptr::<_, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_trusted_pointer_member<ObjectVisitor: Copy, T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_trusted_pointer(
            obj,
            TrustedPointerSlot::new::<_, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_ptr_2<ObjectVisitor: Copy, T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_trusted_pointer(
            obj,
            TrustedPointerSlot::from_ptr::<_, N>(member),
            mode,
        );
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member<T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitorForwarder>,
        mode: TrustedPointerMode,
    ) {
        v.visit_trusted_pointer(obj, TrustedPointerSlot::new::<_, N>(member), mode);
    }

    #[inline]
    pub unsafe fn iterate_trusted_pointer_object_visitor_forwarder_ptr<T: Copy, const N: u16>(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitorForwarder>,
        mode: TrustedPointerMode,
    ) {
        v.visit_trusted_pointer(obj, TrustedPointerSlot::from_ptr::<_, N>(member), mode);
    }

    #[inline]
    pub unsafe fn iterate_code_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        member: Ptr<CodePointerMember>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    ) where
        Self: IterateTrustedPointer<Code, ObjectVisitor, 13>,
    {
        <Self as IterateTrustedPointer<Code, ObjectVisitor, 13>>::iterate_trusted_pointer(obj, member, v, mode);
    }

    #[inline]
    pub unsafe fn iterate_self_trusted_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_trusted_pointer_table_entry(
            obj,
            obj.raw_trusted_pointer_field(offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32, tag_range),
        );
    }

    #[inline]
    pub unsafe fn iterate_self_trusted_pointer_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_trusted_pointer_table_entry(
            obj,
            obj.raw_trusted_pointer_field(offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32, tag_range),
        );
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        // DCHECK(is_trusted_object(obj));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        v.cast::<visitors::ObjectVisitor>().visit_protected_pointer(host, host.raw_protected_pointer_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectInstructionStreamSlot<TrustedSpaceCompressionScheme, ProtectedPointerSlot>,
    {
        // DCHECK(is_trusted_object(obj));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_protected_pointer(host, host.raw_protected_pointer_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_js_dispatch_entry<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let handle = JSDispatchHandle::new(obj.relaxed_read_field(offset as usize));
        v.cast::<visitors::ObjectVisitor>().visit_js_dispatch_table_entry(obj, handle);
    }

    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_2<ObjectVisitor: Copy>(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let handle = JSDispatchHandle::new(obj.relaxed_read_field(offset as usize));
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_js_dispatch_table_entry(obj, handle);
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            Self::iterate_pointers_object_visitor_forwarder(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer_object_visitor_forwarder(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                v.visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::iterate_pointers_object_visitor_forwarder(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn iterate_js_object_body_impl_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let header_end_offset = JSObject::get_header_size(map);
        let inobject_fields_start_offset = map.get_in_object_property_offset(0);
        // We are always requested to process header and embedder fields.
        // DCHECK_LE(inobject_fields_start_offset, end_offset);
        // Embedder fields are located between header and inobject properties.
        if header_end_offset < inobject_fields_start_offset {
            // There are embedder fields.
            // DCHECK_EQ(header_end_offset, JSObject::get_embedder_fields_start_offset(map));
            Self::iterate_pointers_record_migrated_slot_visitor(obj, start_offset, header_end_offset, v);
            let mut offset = header_end_offset;
            while offset < inobject_fields_start_offset {
                Self::iterate_pointer_record_migrated_slot_visitor(
                    obj,
                    offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                    v,
                );
                v.visit_cpp_heap_pointer(
                    obj,
                    obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
                );
                offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
            }
            // Proceed processing inobject properties.
            start_offset = inobject_fields_start_offset;
        }
        Self::iterate_pointers_record_migrated_slot_visitor(obj, start_offset, end_offset, v);
    }
}

pub trait IteratePointers<ObjectVisitor>: Sized {
    unsafe fn iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ObjectVisitor>);
}

pub trait IteratePointer<ObjectVisitor>: Sized {
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>);
}

rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ExternalPointerSlotInvalidator>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_js_object_body_impl_external_pointer_slot_invalidator);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<PromotedPageRecordMigratedSlotVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_js_object_body_impl::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<SharedHeapObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_js_object_body_impl::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ScavengerCopiedObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_js_object_body_impl::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ScavengerPromotedObjectVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_js_object_body_impl::<ScavengerPromotedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ConcurrentMarkingVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_js_object_body_impl_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<MainMarkingVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_js_object_body_impl_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<ObjectVisitorForwarder>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_js_object_body_impl_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateJsObjectBodyImpl<RecordMigratedSlotVisitor>: iterate_js_object_body_impl(map: Tagged<Map>, obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_js_object_body_impl_record_migrated_slot_visitor);

impl<const N: i32> IterateJsObjectBodyImpl<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_js_object_body_impl_young_generation_marking_visitor::<N>(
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        // Visit JSObject header.
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // Visit JSObject header.
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.cast::<visitors::ObjectVisitor>().visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // Visit JSObject header.
        BodyDescriptorBase::iterate_pointers(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_tail<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_jsapi_object_with_embedder_slots_header_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // Visit JSObject header.
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            offset_of!(JSObject, base.properties_or_hash) as i32,
            JSObject::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        // Visit JSAPIObjectWithEmbedderSlots or JSSpecialObject header.
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(JSAPIObjectWithEmbedderSlots, cpp_heap_wrappable) as i32),
        );
    }

    pub const HEADER_SIZE: i32 = JSSpecialObject::HEADER_SIZE;
}

rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ExternalPointerSlotInvalidator>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<PromotedPageRecordMigratedSlotVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<SharedHeapObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header::<SharedHeapObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerCopiedObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ScavengerPromotedObjectVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header::<ScavengerPromotedObjectVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ConcurrentMarkingVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header_2::<ConcurrentMarkingVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<MainMarkingVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header_2::<MainMarkingVisitor>);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitorForwarder>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_jsapi_object_with_embedder_slots_header_object_visitor_forwarder);
rt::forward!(JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<RecordMigratedSlotVisitor>: iterate_jsapi_object_with_embedder_slots_header(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_jsapi_object_with_embedder_slots_header_record_migrated_slot_visitor);

impl<const N: i32> IterateJsapiObjectWithEmbedderSlotsHeader<YoungGenerationMarkingVisitor<N>>
    for JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

pub trait IterateJsObjectBodyImpl<ObjectVisitor>: Sized {
    unsafe fn iterate_js_object_body_impl(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<ObjectVisitor>,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_tail(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

pub trait IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>: Sized {
    unsafe fn iterate_jsapi_object_with_embedder_slots_header(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    );
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator<ObjectVisitor>
    for JSAPIObjectWithEmbedderSlotsBodyDescriptor
where
    JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
        IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
    {
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_tail(
            map,
            obj,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator<ObjectVisitor> for JSGlobalProxyBodyDescriptor
where
    JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
        IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<visitors::ObjectVisitor>().visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        v.visit_cpp_heap_pointer(
            obj,
            obj.raw_cpp_heap_pointer_field(offset_of!(CppHeapExternalObject, cpp_heap_wrappable) as i32),
        );
        // DCHECK_EQ(object_size, HEADER_SIZE);
    }

    #[inline]
    // DCHECK_EQ(map->instance_size(), HEADER_SIZE);
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CppHeapExternalObject::HEADER_SIZE }
}

rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(CppHeapExternalObjectBodyDescriptor as IterateBody_2<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);

impl<const N: i32> IterateBody_2<YoungGenerationMarkingVisitor<N>> for CppHeapExternalObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        CppHeapExternalObjectBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_pointers_promoted_page_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_pointers_shared_heap_object_visitor(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_pointers_object_visitor(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.dyn_visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_pointers_object_visitor_forwarder(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_pointers_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        mut start_offset: i32,
        end_offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        if start_offset as usize == offset_of!(HeapObject, map) {
            v.visit_map_pointer(obj);
            start_offset = start_offset.wrapping_add(TAGGED_SIZE);
        }
        v.visit_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }
}

rt::forward!(BodyDescriptorBase as IteratePointers<PromotedPageRecordMigratedSlotVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_pointers_promoted_page_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IteratePointers<ConcurrentMarkingVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_pointers::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointers<MainMarkingVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_pointers::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointers<SharedHeapObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_pointers_shared_heap_object_visitor);
rt::forward!(BodyDescriptorBase as IteratePointers<ObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ObjectVisitor>) = Self::iterate_pointers_object_visitor);
rt::forward!(BodyDescriptorBase as IteratePointers<ObjectVisitorForwarder>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_pointers_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IteratePointers<RecordMigratedSlotVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_pointers_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IteratePointers<ScavengerCopiedObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_pointers_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(BodyDescriptorBase as IteratePointers<ScavengerPromotedObjectVisitor>: iterate_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_pointers_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IteratePointers<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor::<N>(obj, start_offset, end_offset, v)
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_pointer_promoted_page_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer_shared_heap_object_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_pointer_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer(obj, obj.raw_field(offset));
    }
}

rt::forward!(BodyDescriptorBase as IteratePointer<ExternalPointerSlotInvalidator>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_pointer::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IteratePointer<ScavengerCopiedObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_pointer::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<ScavengerPromotedObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_pointer::<ScavengerPromotedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<PromotedPageRecordMigratedSlotVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_pointer_promoted_page_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IteratePointer<ConcurrentMarkingVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_pointer_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<MainMarkingVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_pointer_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IteratePointer<SharedHeapObjectVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_pointer_shared_heap_object_visitor);
rt::forward!(BodyDescriptorBase as IteratePointer<ObjectVisitorForwarder>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_pointer_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IteratePointer<RecordMigratedSlotVisitor>: iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_pointer_record_migrated_slot_visitor);

impl<const N: i32> IteratePointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<YoungGenerationMarkingVisitor<N>>) {
        BodyDescriptorBase::iterate_pointer_young_generation_marking_visitor::<N>(obj, offset, v)
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_promoted_page_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        v.visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_shared_heap_object_visitor(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        v.visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_object_visitor_forwarder(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointers_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        v.visit_pointers_compressed_maybe_object_slot(
            obj,
            obj.raw_maybe_weak_field(start_offset),
            obj.raw_maybe_weak_field(end_offset),
        );
    }
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<PromotedPageRecordMigratedSlotVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_maybe_weak_pointers_promoted_page_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ConcurrentMarkingVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_maybe_weak_pointers::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<MainMarkingVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_maybe_weak_pointers::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<SharedHeapObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_maybe_weak_pointers_shared_heap_object_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitorForwarder>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_maybe_weak_pointers_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<RecordMigratedSlotVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_maybe_weak_pointers_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ScavengerCopiedObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_maybe_weak_pointers_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointers<ScavengerPromotedObjectVisitor>: iterate_maybe_weak_pointers(obj: TaggedHeapObject, start_offset: i32, end_offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_maybe_weak_pointers_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateMaybeWeakPointers<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointers_young_generation_marking_visitor::<N>(
            obj,
            start_offset,
            end_offset,
            v,
        )
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_promoted_page_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_shared_heap_object_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.dyn_visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_maybe_weak_pointer_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // DCHECK_NE(offset, offsetof(HeapObject, map));
        v.visit_pointer_compressed_maybe_object_slot(obj, obj.raw_maybe_weak_field(offset));
    }
}

rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ExternalPointerSlotInvalidator>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_maybe_weak_pointer::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ScavengerCopiedObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_maybe_weak_pointer::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ScavengerPromotedObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_maybe_weak_pointer::<ScavengerPromotedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_maybe_weak_pointer_promoted_page_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ConcurrentMarkingVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_maybe_weak_pointer_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<MainMarkingVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_maybe_weak_pointer_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<SharedHeapObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_maybe_weak_pointer_shared_heap_object_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>) = Self::iterate_maybe_weak_pointer_object_visitor);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<ObjectVisitorForwarder>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_maybe_weak_pointer_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateMaybeWeakPointer<RecordMigratedSlotVisitor>: iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_maybe_weak_pointer_record_migrated_slot_visitor);

impl<const N: i32> IterateMaybeWeakPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<YoungGenerationMarkingVisitor<N>>) {
        BodyDescriptorBase::iterate_maybe_weak_pointer_young_generation_marking_visitor::<N>(obj, offset, v)
    }
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_custom_weak_pointers_object_visitor_forwarder(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_custom_weak_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointers_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        v.visit_custom_weak_pointers(obj, obj.raw_field(start_offset), obj.raw_field(end_offset));
    }

    #[inline]
    pub unsafe fn iterate_ephemeron_object_visitor_forwarder(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_ephemeron(obj, index, obj.raw_field(key_offset), obj.raw_field(value_offset));
    }

    #[inline]
    pub unsafe fn iterate_ephemeron_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        v.visit_ephemeron(obj, index, obj.raw_field(key_offset), obj.raw_field(value_offset));
    }

    #[inline]
    pub unsafe fn iterate_ephemeron_scavenger_promoted_object_visitor(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: Ptr<ScavengerPromotedObjectVisitor>,
    ) {
        v.visit_ephemeron(obj, index, obj.raw_field(key_offset), obj.raw_field(value_offset));
    }
}

rt::forward!(BodyDescriptorBase as IterateEphemeron<ExternalPointerSlotInvalidator>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_ephemeron::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<SharedHeapObjectVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_ephemeron::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateEphemeron<ObjectVisitorForwarder>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_ephemeron_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateEphemeron<RecordMigratedSlotVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_ephemeron_record_migrated_slot_visitor);
rt::forward!(BodyDescriptorBase as IterateEphemeron<ScavengerPromotedObjectVisitor>: iterate_ephemeron(obj: TaggedHeapObject, index: i32, key_offset: i32, value_offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_ephemeron_scavenger_promoted_object_visitor);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_custom_weak_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_custom_weak_pointer(obj, obj.raw_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_custom_weak_pointer_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        v.visit_custom_weak_pointer(obj, obj.raw_field(offset));
    }
}

rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<ExternalPointerSlotInvalidator>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_custom_weak_pointer::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_custom_weak_pointer::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<ConcurrentMarkingVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_custom_weak_pointer::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<MainMarkingVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_custom_weak_pointer::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<SharedHeapObjectVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_custom_weak_pointer::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<ScavengerCopiedObjectVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_custom_weak_pointer::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<ScavengerPromotedObjectVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_custom_weak_pointer::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateCustomWeakPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_custom_weak_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer::<YoungGenerationMarkingVisitor<N>>(obj, offset, v)
    }
}

rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<ObjectVisitorForwarder>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_custom_weak_pointer_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateCustomWeakPointer<RecordMigratedSlotVisitor>: iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_custom_weak_pointer_record_migrated_slot_visitor);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_trusted_pointer_i32_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) {
        v.visit_trusted_pointer(obj, obj.raw_trusted_pointer_field(offset, tag_range), mode);
    }
}

rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<ExternalPointerSlotInvalidator>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<PromotedPageRecordMigratedSlotVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<SharedHeapObjectVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<ScavengerCopiedObjectVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<ScavengerPromotedObjectVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateTrustedPointerWithOffset<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32::<YoungGenerationMarkingVisitor<N>>(
            obj, offset, v, mode, tag_range,
        )
    }
}

rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<ConcurrentMarkingVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<MainMarkingVisitor>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateTrustedPointerWithOffset<ObjectVisitorForwarder>: iterate_trusted_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>, mode: TrustedPointerMode, tag_range: CppHeapPointerTagRange) = Self::iterate_trusted_pointer_i32_object_visitor_forwarder);

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, ExternalPointerSlotInvalidator, N>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ExternalPointerSlotInvalidator>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<ExternalPointerSlotInvalidator, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, PromotedPageRecordMigratedSlotVisitor, N>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<PromotedPageRecordMigratedSlotVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, SharedHeapObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<SharedHeapObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<SharedHeapObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, ScavengerCopiedObjectVisitor, N>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ScavengerCopiedObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<ScavengerCopiedObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, ScavengerPromotedObjectVisitor, N>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ScavengerPromotedObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<ScavengerPromotedObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: i32, const M: u16> IterateTrustedPointerBytecodeArray<T, YoungGenerationMarkingVisitor<N>, M>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer::<YoungGenerationMarkingVisitor<N>, T, M>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ExternalPointerSlotInvalidator, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ExternalPointerSlotInvalidator>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<ExternalPointerSlotInvalidator, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, PromotedPageRecordMigratedSlotVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<PromotedPageRecordMigratedSlotVisitor, T, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, SharedHeapObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<SharedHeapObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<SharedHeapObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ScavengerCopiedObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ScavengerCopiedObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<ScavengerCopiedObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ScavengerPromotedObjectVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ScavengerPromotedObjectVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<ScavengerPromotedObjectVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: i32, const M: u16> IterateTrustedPointer<T, YoungGenerationMarkingVisitor<N>, M>
    for BodyDescriptorBase
{
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<YoungGenerationMarkingVisitor<N>, T, M>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, ConcurrentMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ConcurrentMarkingVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_trusted_pointer_member::<ConcurrentMarkingVisitor, T, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, MainMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<MainMarkingVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_trusted_pointer_member::<MainMarkingVisitor, T, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ConcurrentMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ConcurrentMarkingVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr_2::<ConcurrentMarkingVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, MainMarkingVisitor, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<MainMarkingVisitor>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_ptr_2::<MainMarkingVisitor, T, N>(obj, member, v, mode)
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointerBytecodeArray<T, ObjectVisitorForwarder, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitorForwarder>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_object_visitor_forwarder_trusted_pointer_member::<T, N>(
            obj, member, v, mode,
        )
    }
}

impl<T: Copy, const N: u16> IterateTrustedPointer<T, ObjectVisitorForwarder, N> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitorForwarder>,
        mode: TrustedPointerMode,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_object_visitor_forwarder_ptr::<T, N>(obj, member, v, mode)
    }
}

pub trait IterateTrustedPointer<T, ObjectVisitor, const N: u16>: Sized {
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    );
}

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_self_trusted_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_trusted_pointer_table_entry(
            obj,
            obj.raw_trusted_pointer_field(offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32, tag_range),
        );
    }
}

rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ExternalPointerSlotInvalidator>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_self_trusted_pointer::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_self_trusted_pointer::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<SharedHeapObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_self_trusted_pointer::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ScavengerCopiedObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_self_trusted_pointer::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ScavengerPromotedObjectVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_self_trusted_pointer::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateSelfTrustedPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_self_trusted_pointer(
        obj: TaggedHeapObject,
        tag_range: CppHeapPointerTagRange,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer::<YoungGenerationMarkingVisitor<N>>(obj, tag_range, v)
    }
}

rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ConcurrentMarkingVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_self_trusted_pointer_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<MainMarkingVisitor>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<MainMarkingVisitor>) = Self::iterate_self_trusted_pointer_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateSelfTrustedPointer<ObjectVisitorForwarder>: iterate_self_trusted_pointer(obj: TaggedHeapObject, tag_range: CppHeapPointerTagRange, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_self_trusted_pointer_object_visitor_forwarder);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_protected_pointer_object_visitor(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>) {
        // DCHECK(is_trusted_object(obj));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        v.dyn_visit_protected_pointer(host, host.raw_protected_pointer_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // DCHECK(is_trusted_object(obj));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        v.visit_protected_pointer(host, host.raw_protected_pointer_field(offset));
    }

    #[inline]
    pub unsafe fn iterate_protected_pointer_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // DCHECK(is_trusted_object(obj));
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        v.visit_protected_pointer(host, host.raw_protected_pointer_field(offset));
    }
}

rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ExternalPointerSlotInvalidator>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_protected_pointer::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<PromotedPageRecordMigratedSlotVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_protected_pointer::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<SharedHeapObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_protected_pointer::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ScavengerCopiedObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_protected_pointer::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ScavengerPromotedObjectVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_protected_pointer::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateProtectedPointer<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<YoungGenerationMarkingVisitor<N>>) {
        BodyDescriptorBase::iterate_protected_pointer::<YoungGenerationMarkingVisitor<N>>(obj, offset, v)
    }
}

rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ConcurrentMarkingVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_protected_pointer_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<MainMarkingVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_protected_pointer_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<ObjectVisitorForwarder>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_protected_pointer_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateProtectedPointer<RecordMigratedSlotVisitor>: iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_protected_pointer_record_migrated_slot_visitor);

impl BodyDescriptorBase {
    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_object_visitor_forwarder(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let handle = JSDispatchHandle::new(obj.relaxed_read_field(offset as usize));
        v.visit_js_dispatch_table_entry(obj, handle);
    }

    #[inline]
    pub unsafe fn iterate_js_dispatch_entry_record_migrated_slot_visitor(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let handle = JSDispatchHandle::new(obj.relaxed_read_field(offset as usize));
        v.visit_js_dispatch_table_entry(obj, handle);
    }
}

rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<ExternalPointerSlotInvalidator>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_js_dispatch_entry::<ExternalPointerSlotInvalidator>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<PromotedPageRecordMigratedSlotVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_js_dispatch_entry::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<SharedHeapObjectVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_js_dispatch_entry::<SharedHeapObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<ScavengerCopiedObjectVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_js_dispatch_entry::<ScavengerCopiedObjectVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<ScavengerPromotedObjectVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_js_dispatch_entry::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateJsDispatchEntry<YoungGenerationMarkingVisitor<N>> for BodyDescriptorBase {
    #[inline(always)]
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<YoungGenerationMarkingVisitor<N>>) {
        BodyDescriptorBase::iterate_js_dispatch_entry::<YoungGenerationMarkingVisitor<N>>(obj, offset, v)
    }
}

rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<ConcurrentMarkingVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_js_dispatch_entry_2::<ConcurrentMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<MainMarkingVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_js_dispatch_entry_2::<MainMarkingVisitor>);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<ObjectVisitorForwarder>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_js_dispatch_entry_object_visitor_forwarder);
rt::forward!(BodyDescriptorBase as IterateJsDispatchEntry<RecordMigratedSlotVisitor>: iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_js_dispatch_entry_record_migrated_slot_visitor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumberBodyDescriptor {
    pub _empty: u8,
}

impl HeapNumberBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<HeapNumber>() as i32 }
}

rt::forward!(HeapNumberBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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

rt::forward!(UninitializedHeapNumberBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedWrapperBodyDescriptor {
    pub _empty: u8,
}

impl HashSeedWrapperBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<HashSeedWrapper>() as i32 }
}

rt::forward!(HashSeedWrapperBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeTypeBodyDescriptor {
    pub _empty: u8,
}

rt::forward!(TurboshaftWord32RangeTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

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

rt::forward!(TurboshaftWord64RangeTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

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

rt::forward!(TurboshaftFloat64RangeTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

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
        TurboshaftWord32SetType::size_for(
            unchecked_cast_heap_object::<Tagged<TurboshaftWord32SetType>>(obj).set_size() as i32
        )
    }
}

rt::forward!(TurboshaftWord32SetTypeBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64SetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftWord64SetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftWord64SetType::size_for(
            unchecked_cast_heap_object::<Tagged<TurboshaftWord64SetType>>(obj).set_size() as i32
        )
    }
}

rt::forward!(TurboshaftWord64SetTypeBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64SetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurboshaftFloat64SetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        TurboshaftFloat64SetType::size_for(
            unchecked_cast_heap_object::<Tagged<TurboshaftFloat64SetType>>(obj).set_size() as i32,
        )
    }
}

rt::forward!(TurboshaftFloat64SetTypeBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanBitsetTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanBitsetType>() as i32 }
}

rt::forward!(TurbofanBitsetTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeTypeBodyDescriptor {
    pub _empty: u8,
}

impl TurbofanRangeTypeBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 { size_of::<TurbofanRangeType>() as i32 }
}

rt::forward!(TurbofanRangeTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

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

rt::forward!(TurbofanOtherNumberConstantTypeBodyDescriptor as SizeOf<0, 0>: size_of_(p1: Tagged<Map>, p2: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator<ObjectVisitor> for JSObjectBodyDescriptor
where
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator<ObjectVisitor> for FastBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSDateBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSDateBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let regexp = unchecked_cast_heap_object::<Tagged<JSRegExp>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer_ptr::<_, _, 16>(
            obj,
            regexp.data.p(),
            v,
            TrustedPointerMode::Strong,
        );
        BodyDescriptorBase::iterate_pointer(obj, offset_of!(JSRegExp, flags) as i32, v);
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointer<RegExpData, ObjectVisitor, 16>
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
        <BodyDescriptorBase as IterateTrustedPointer<RegExpData, ObjectVisitor, 16>>::iterate_trusted_pointer(
            obj,
            regexp.data.p(),
            v,
            TrustedPointerMode::Strong,
        );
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(obj, offset_of!(JSRegExp, flags) as i32, v);
        BodyDescriptorBase::iterate_js_object_body_impl_record_migrated_slot_visitor(
            map,
            obj,
            JSRegExp::HEADER_SIZE,
            object_size,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSRegExpBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSRegExpBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(JSRegExpBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // If new pointers are added to RegExpData, make sure to also add them to
        // the subclasses descriptors (AtomRegExpData and IrRegExpData).
        // We don't directly call the base class IterateBody, as in the future
        // the subclasses will have a different trusted pointer tag from the base
        // class (once inheritance hierarchies are supported for indirect pointer
        // tags).
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(RegExpData, original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(RegExpData, escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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
        v: Ptr<ObjectVisitor>,
    );
}

rt::forward!(RegExpDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(RegExpDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for RegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        RegExpDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(RegExpDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(RegExpDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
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
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            offset_of!(AtomRegExpData, irregexp_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(AtomRegExpData, base.original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(AtomRegExpData, base.escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(AtomRegExpData, base.wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(AtomRegExpData, pattern) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(AtomRegExpData, irregexp_data) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<AtomRegExpData>() as i32 }
}

pub trait IterateProtectedPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_protected_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>);
}

rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for AtomRegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        AtomRegExpDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(AtomRegExpDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(AtomRegExpDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IterateTrustedPointer<Code, ObjectVisitor, 13>,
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
        BodyDescriptorBase::iterate_code_pointer::<ObjectVisitor>(
            obj,
            trusted_cast::<IrRegExpData, HeapObject, _, Tagged<IrRegExpData>>(obj).latin1_code.p(),
            v,
            TrustedPointerMode::Strong,
        );
        BodyDescriptorBase::iterate_code_pointer::<ObjectVisitor>(
            obj,
            trusted_cast::<IrRegExpData, HeapObject, _, Tagged<IrRegExpData>>(obj).uc16_code.p(),
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, base.original_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, base.escaped_source) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, base.wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, latin1_bytecode) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, uc16_bytecode) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(IrRegExpData, capture_name_map) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<IrRegExpData>() as i32 }
}

rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for IrRegExpDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        IrRegExpDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(IrRegExpDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(IrRegExpDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateTrustedPointer<RegExpData, ObjectVisitor, 16>,
    {
        <BodyDescriptorBase as IterateTrustedPointer<RegExpData, ObjectVisitor, 16>>::iterate_trusted_pointer(
            obj,
            cast::<RegExpDataWrapper, HeapObject, _, Tagged<RegExpDataWrapper>>(obj).data.p(),
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<RegExpDataWrapper>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for RegExpDataWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<RegExpData, ObjectVisitor, 16>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        RegExpDataWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(RegExpDataWrapperBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        unchecked_cast_heap_object::<Tagged<ScopeInfo>>(raw_object).allocated_size()
    }
}

rt::forward!(ScopeInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        FeedbackVector::size_for(
            *Ptr::to(&mut unchecked_cast_heap_object::<Tagged<FeedbackVector>>(obj).length()).value_move() as i32,
        )
    }
}

pub trait IterateMaybeWeakPointers<ObjectVisitor>: Sized {
    unsafe fn iterate_maybe_weak_pointers(
        obj: TaggedHeapObject,
        start_offset: i32,
        end_offset: i32,
        v: Ptr<ObjectVisitor>,
    );
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for FeedbackVectorBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        FeedbackVectorBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(FeedbackVectorBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_pointer(obj, offset_of!(DescriptorArray, enum_cache) as i32, v);
        let nof_all_descriptors =
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).number_of_all_descriptors() as i32;
        for i in 0..nof_all_descriptors {
            let entry_offset = DescriptorArray::offset_of_descriptor_at(i);
            BodyDescriptorBase::iterate_maybe_weak_pointer(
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase:
            IteratePointer<ObjectVisitor> + IteratePointers<ObjectVisitor> + IterateMaybeWeakPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(DescriptorArray, enum_cache) as i32,
            v,
        );
        let nof_all_descriptors =
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).number_of_all_descriptors() as i32;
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
        DescriptorArray::size_for(
            unchecked_cast_heap_object::<Tagged<DescriptorArray>>(obj).number_of_all_descriptors() as i32,
        )
    }
}

pub trait IterateMaybeWeakPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_maybe_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>);
}

rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(DescriptorArrayBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for DescriptorArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        DescriptorArrayBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(DescriptorArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer(obj, Self::TARGET_OFFSET, v);
        BodyDescriptorBase::iterate_custom_weak_pointer(obj, Self::UNREGISTER_TOKEN_OFFSET, v);
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

pub trait IterateCustomWeakPointer<ObjectVisitor>: Sized {
    unsafe fn iterate_custom_weak_pointer(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>);
}

rt::forward!(WeakCellBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WeakCellBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WeakCellBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WeakCellBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WeakCellBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WeakCellBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer(obj, offset_of!(JSWeakRef, target) as i32, v);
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSWeakRefBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSWeakRefBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSWeakRefBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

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
        v: Ptr<ObjectVisitor>,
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

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for JSProxyBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        JSProxyBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(JSProxyBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_custom_weak_pointer(obj, offset_of!(JSFinalizationRegistry, next_dirty) as i32, v);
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSFinalizationRegistryBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSFinalizationRegistryBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSFinalizationRegistryBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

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
        v: Ptr<ObjectVisitor>,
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

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for AllocationSiteBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        AllocationSiteBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(AllocationSiteBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        // Iterate JSFunction header fields up to dispatch handle field.
        BodyDescriptorBase::iterate_js_dispatch_entry(obj, Self::DISPATCH_HANDLE_OFFSET, v);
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

pub trait IterateJsDispatchEntry<ObjectVisitor>: Sized {
    unsafe fn iterate_js_dispatch_entry(obj: TaggedHeapObject, offset: i32, v: Ptr<ObjectVisitor>);
}

rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSFunctionBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSFunctionBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSFunctionBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_external_pointer_slot_invalidator(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IterateMaybeWeakPointers<ObjectVisitor> + IteratePointers<ObjectVisitor>,
    {
        // JSObject with wrapper field.
        <JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor as IterateJsapiObjectWithEmbedderSlotsHeader<
            ObjectVisitor,
        >>::iterate_jsapi_object_with_embedder_slots_header(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        <BodyDescriptorBase as IterateMaybeWeakPointers<ObjectVisitor>>::iterate_maybe_weak_pointers(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_2(
            map,
            obj,
            object_size,
            v,
        );
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImplCompressedMaybeObjectSlot + VisitExternalPointer,
    {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header(
            map,
            obj,
            object_size,
            v,
        );
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers_2::<_, N>(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_young_generation_marking_visitor(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers_young_generation_marking_visitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header(
            map,
            obj,
            object_size,
            v,
        );
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers_shared_heap_object_visitor(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // JSObject with wrapper field.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_with_embedder_slots_header_object_visitor_forwarder(map, obj, object_size, v);
        // Only weak field is views_or_detach_key.
        BodyDescriptorBase::iterate_maybe_weak_pointers_object_visitor_forwarder(
            obj,
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            (offset_of!(JSArrayBuffer, views_or_detach_key) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(JSArrayBuffer, extension) as i32,
                CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG),
            ),
        );
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSArrayBuffer::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

pub trait VisitExternalPointer: Sized {
    unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot);
}

rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_3::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(JSArrayBufferBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_3::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSArrayBufferBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSArrayBufferBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body(map, obj, object_size, v);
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
            _,
            { JSTypedArray::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSTypedArrayBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSTypedArrayBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
    ) where
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor:
            IterateJsapiObjectWithEmbedderSlotsHeader<ObjectVisitor>,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // JSArrayBufferView (including JSObject).
        JSArrayBufferViewBodyDescriptor::iterate_body(map, obj, object_size, v);
        // JSDataViewOrRabGsabDataView: data_pointer is raw, no tagged fields
        // beyond what JSArrayBufferView already iterates.
        // JSObject tail: possible embedder fields + in-object properties.
        JSAPIObjectWithEmbedderSlotsOrJSSpecialObjectBodyDescriptor::iterate_jsapi_object_without_embedder_slots_tail::<
            _,
            { JSDataViewOrRabGsabDataView::HEADER_SIZE },
        >(map, obj, object_size, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(JSDataViewOrRabGsabDataViewBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSDataViewOrRabGsabDataViewBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        // DCHECK_EQ(0, map->get_in_object_properties());
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        v.visit_external_pointer(
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        // DCHECK_EQ(0, map->get_in_object_properties());
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // DCHECK_EQ(0, map->get_in_object_properties());
        BodyDescriptorBase::iterate_pointers(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImpl + VisitExternalPointer,
    {
        // DCHECK_EQ(0, map->get_in_object_properties());
        BodyDescriptorBase::iterate_pointers_2::<_, N>(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        // DCHECK_EQ(0, map->get_in_object_properties());
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        v.visit_external_pointer(
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        // DCHECK_EQ(0, map->get_in_object_properties());
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        v.visit_external_pointer(
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // DCHECK_EQ(0, map->get_in_object_properties());
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            JSObject::HEADER_SIZE,
            v,
        );
        let external = unchecked_cast_heap_object::<Tagged<JSExternalObject>>(obj);
        v.visit_external_pointer(
            obj,
            ExternalPointerSlot::with_tag_range(external.value.p(), EXTERNAL_OBJECT_VALUE_TAG_RANGE),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_3::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(JSExternalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_3::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for JSExternalObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        JSExternalObjectBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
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
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        v.visit_external_pointer(obj, ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range));
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_external_pointer(obj, ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range));
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitExternalPointer,
    {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        v.visit_external_pointer(obj, ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range));
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        v.visit_external_pointer(obj, ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range));
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let foreign = unchecked_cast_heap_object::<Tagged<Foreign>>(obj);
        let tag_range: CppHeapPointerTagRange = if HeapLayout::in_writable_shared_space(obj) {
            ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE
        } else {
            ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE
        };
        v.visit_external_pointer(obj, ExternalPointerSlot::with_tag_range(foreign.foreign_address.p(), tag_range));
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<Foreign>() as i32 }
}

rt::forward!(ForeignBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(ForeignBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(ForeignBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(ForeignBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(ForeignBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(ForeignBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(ForeignBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for ForeignBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        ForeignBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(ForeignBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBaseBodyDescriptor {
    pub _empty: u8,
}

impl CppGCManagedBaseBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.cast::<visitors::ObjectVisitor>()
            .visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let managed = unchecked_cast_heap_object::<Tagged<CppGCManagedBase>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(managed.cpp_gc_wrapper.p()));
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { CppGCManagedBase::SIZE }
}

rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(CppGCManagedBaseBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for CppGCManagedBaseBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        CppGCManagedBaseBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(CppGCManagedBaseBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImplBodyDescriptor<Derived> {
    pub _empty: u8,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> SmallOrderedHashTableImplBodyDescriptor<Derived> {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy, const N: i32, const M: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        SmallOrderedHashTableImpl<Derived>: NumberOfBuckets_2,
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let table = cast::<Derived, HeapObject, _, Tagged<Derived>>(obj);
        let start_offset = SmallOrderedHashTableImpl::<Derived>::data_table_start_offset::<N>();
        let end_offset = table.arrow().cast::<SmallOrderedHashTableImpl<Derived>>().get_buckets_start_offset::<M, N>();
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of<const N: i32, const M: i32>(map: Tagged<Map>, obj: TaggedHeapObject) -> i32
    where
        SmallOrderedHashTableImpl<Derived>: NumberOfBuckets_2,
    {
        let table = cast::<Derived, HeapObject, _, Tagged<Derived>>(obj);
        SmallOrderedHashTableImpl::<Derived>::size_for::<N, M>(
            table.arrow().cast::<SmallOrderedHashTableImpl<Derived>>().capacity(),
        )
    }
}

impl<ObjectVisitor: Copy, Derived: Copy, const N: i32, const M: i32> IterateBody<ObjectVisitor, N, M>
    for SmallOrderedHashTableImplBodyDescriptor<Derived>
where
    SmallOrderedHashTableImpl<Derived>: NumberOfBuckets_2,
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        SmallOrderedHashTableImplBodyDescriptor::<Derived>::iterate_body::<ObjectVisitor, N, M>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

impl<Derived: Copy, const N: i32, const M: i32> SizeOf<N, M> for SmallOrderedHashTableImplBodyDescriptor<Derived>
where
    SmallOrderedHashTableImpl<Derived>: NumberOfBuckets_2,
{
    #[inline(always)]
    unsafe fn size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        SmallOrderedHashTableImplBodyDescriptor::<Derived>::size_of::<N, M>(map, obj)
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let table = unchecked_cast_heap_object::<Tagged<SwissNameDictionary>>(obj);
        let start_offset = SwissNameDictionary::meta_table_pointer_offset() as i32;
        let end_offset = SwissNameDictionary::data_table_end_offset(table.capacity()) as i32;
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        let table = unchecked_cast_heap_object::<Tagged<SwissNameDictionary>>(obj);
        SwissNameDictionary::size_for(table.capacity()) as i32
    }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for SwissNameDictionaryBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        SwissNameDictionaryBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(SwissNameDictionaryBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteArrayBodyDescriptor {
    pub _empty: u8,
}

impl ByteArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ByteArray>>(obj).allocated_size()
    }
}

rt::forward!(ByteArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedByteArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedByteArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<TrustedByteArray>>(obj).allocated_size()
    }
}

rt::forward!(TrustedByteArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(BytecodeArray, wrapper) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(BytecodeArray, source_position_table) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(BytecodeArray, handler_table) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(BytecodeArray, constant_pool) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: Tagged<BytecodeArray>) -> i32 {
        BytecodeArray::size_for(obj.length_with_tag(ACQUIRE_LOAD))
    }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator_2<ObjectVisitor> for BytecodeArrayBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
        + IteratePointer<ObjectVisitor>
        + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase:
            IterateTrustedPointerBytecodeArray<BytecodeArray, ObjectVisitor, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>,
    {
        let wrapper = unchecked_cast_heap_object::<Tagged<BytecodeWrapper>>(obj);
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            BytecodeArray,
            ObjectVisitor,
            { BYTECODE_ARRAY_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, wrapper.bytecode.p(), v, TrustedPointerMode::Strong);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<BytecodeWrapper>() as i32 }
}

pub trait IterateTrustedPointerBytecodeArray<T, ObjectVisitor, const N: u16>: Sized {
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        member: Ptr<TrustedPointerMember<T>>,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
    );
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for BytecodeWrapperBodyDescriptor
where
    BodyDescriptorBase:
        IterateTrustedPointerBytecodeArray<BytecodeArray, ObjectVisitor, { BYTECODE_ARRAY_TRUSTED_POINTER_TAG }>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        BytecodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(BytecodeWrapperBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntBodyDescriptor {
    pub _empty: u8,
}

impl BigIntBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        BigInt::size_for(unchecked_cast_heap_object::<Tagged<BigInt>>(obj).length_with_acquire_load_tag(ACQUIRE_LOAD))
            as i32
    }
}

rt::forward!(BigIntBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedDoubleArrayBodyDescriptor {
    pub _empty: u8,
}

impl FixedDoubleArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<FixedDoubleArray>>(obj).allocated_size()
    }
}

rt::forward!(FixedDoubleArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackMetadataBodyDescriptor {
    pub _empty: u8,
}

impl FeedbackMetadataBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<FeedbackMetadata>>(obj).allocated_size()
    }
}

rt::forward!(FeedbackMetadataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        let data = unchecked_cast_heap_object::<Tagged<PreparseData>>(obj);
        let start_offset = data.children_start_offset();
        let end_offset = start_offset.wrapping_add(data.children_length().wrapping_mul(TAGGED_SIZE));
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(obj, start_offset, end_offset, v);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 {
        let data = unchecked_cast_heap_object::<Tagged<PreparseData>>(obj);
        PreparseData::size_for(data.data_length(), data.children_length())
    }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for PreparseDataBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        PreparseDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(PreparseDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(InterpreterData, bytecode_array) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(InterpreterData, interpreter_trampoline) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 { size_of::<InterpreterData>() as i32 }
}

rt::forward!(InterpreterDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(InterpreterDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for InterpreterDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        InterpreterDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(InterpreterDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(InterpreterDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for UncompiledDataWithoutPreparseDataBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        UncompiledDataWithoutPreparseDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(UncompiledDataWithoutPreparseDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(UncompiledDataWithPreparseData, base.inferred_name) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for UncompiledDataWithPreparseDataBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        UncompiledDataWithPreparseDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(UncompiledDataWithPreparseDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for UncompiledDataWithoutPreparseDataWithJobBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        UncompiledDataWithoutPreparseDataWithJobBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(UncompiledDataWithoutPreparseDataWithJobBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(UncompiledDataWithPreparseDataAndJob, base.base.inferred_name) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0>
    for UncompiledDataWithPreparseDataAndJobBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        UncompiledDataWithPreparseDataAndJobBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(UncompiledDataWithPreparseDataAndJobBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_trusted_pointer_i32(
            obj,
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            v,
            TrustedPointerMode::Custom,
            SharedFunctionInfo::TRUSTED_DATA_TRUSTED_POINTER_RANGE,
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateTrustedPointerWithOffset<ObjectVisitor> + IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateTrustedPointerWithOffset<ObjectVisitor>>::iterate_trusted_pointer(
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
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
            SharedFunctionInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 { SharedFunctionInfo::SIZE }
}

pub trait IterateTrustedPointerWithOffset<ObjectVisitor>: Sized {
    unsafe fn iterate_trusted_pointer(
        obj: TaggedHeapObject,
        offset: i32,
        v: Ptr<ObjectVisitor>,
        mode: TrustedPointerMode,
        tag_range: CppHeapPointerTagRange,
    );
}

rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(SharedFunctionInfoBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(SharedFunctionInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer(
            obj,
            CppHeapPointerTagRange::new(DEBUG_INFO_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer(obj, offset_of!(DebugInfo, debug_bytecode_array) as i32, v);
        BodyDescriptorBase::iterate_protected_pointer(obj, offset_of!(DebugInfo, original_bytecode_array) as i32, v);
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            offset_of!(DebugInfo, shared) as i32,
            (offset_of!(DebugInfo, coverage_info) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(DebugInfo, debug_bytecode_array) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(DebugInfo, original_bytecode_array) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { obj.size_from_map(map) }
}

rt::forward!(DebugInfoBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(DebugInfoBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for DebugInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        DebugInfoBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(DebugInfoBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(DebugInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { obj.size_from_map(map) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for PrototypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        PrototypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(PrototypeInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator<ObjectVisitor> for BodyDescriptorImpl
where
    BodyDescriptorBase: IterateJsObjectBodyImpl<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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

rt::forward!(HoleBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        cast::<WasmTypeInfo, HeapObject, _, Tagged<WasmTypeInfo>>(object).allocated_size()
    }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for WasmTypeInfoBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        WasmTypeInfoBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTypeInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRefBodyDescriptor {
    pub _empty: u8,
}

impl WasmFuncRefBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateTrustedPointer<WasmInternalFunction, ObjectVisitor, 3>,
    {
        let func_ref = unchecked_cast_heap_object::<Tagged<WasmFuncRef>>(obj);
        <BodyDescriptorBase as IterateTrustedPointer<WasmInternalFunction, ObjectVisitor, 3>>::iterate_trusted_pointer(
            obj,
            func_ref.trusted_internal.p(),
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmFuncRef::SIZE }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for WasmFuncRefBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<WasmInternalFunction, ObjectVisitor, 3>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        WasmFuncRefBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmFuncRefBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>
            + IterateTrustedPointerBytecodeArray<
                WasmSuspenderObject,
                ObjectVisitor,
                { WASM_SUSPENDER_TRUSTED_POINTER_TAG },
            >,
    {
        let data = unchecked_cast_heap_object::<Tagged<WasmResumeData>>(obj);
        <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
            obj,
            offset_of!(WasmResumeData, on_resume) as i32,
            v,
        );
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmSuspenderObject,
            ObjectVisitor,
            { WASM_SUSPENDER_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, data.trusted_suspender.p(), v, TrustedPointerMode::Strong);
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmResumeData, on_resume) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmResumeData::SIZE }
}

rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmResumeDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmResumeDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmResumeDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmResumeDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObjectBodyDescriptor {
    pub _empty: u8,
}

impl WasmStackObjectBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitExternalPointer,
    {
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(WasmStackObject, stack) as i32,
                CppHeapPointerTagRange::new(WASM_STACK_MEMORY_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmStackObject::SIZE }
}

rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(WasmStackObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmStackObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmStackObjectBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(WasmStackObjectBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmSuspendingObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmSuspendingObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let instance = unchecked_cast_heap_object::<Tagged<WasmInstanceObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<_, _, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            obj,
            instance.trusted_data.p(),
            v,
            TrustedPointerMode::Strong,
        );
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointerBytecodeArray<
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
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, instance.trusted_data.p(), v, TrustedPointerMode::Strong);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            offset_of!(JSReceiver, properties_or_hash) as i32,
            offset_of!(WasmInstanceObject, trusted_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmInstanceObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmInstanceObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmInstanceObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let tag_object = unchecked_cast_heap_object::<Tagged<WasmTagObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<_, _, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            obj,
            tag_object.trusted_data.p(),
            v,
            TrustedPointerMode::Strong,
        );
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointerBytecodeArray<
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
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, tag_object.trusted_data.p(), v, TrustedPointerMode::Strong);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmTagObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmTagObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTagObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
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
        v: Ptr<ObjectVisitor>,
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

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for WasmImportDataBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor> + IteratePointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        WasmImportDataBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(WasmImportDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmInternalFunction, protected_implicit_arg) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmInternalFunction, external) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmInternalFunctionBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmInternalFunctionBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmInternalFunctionBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmInternalFunctionBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmFunctionData, func_ref) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmFunctionData, js_promise_flags) as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>
            + IterateTrustedPointer<Code, ObjectVisitor, 13>,
    {
        WasmFunctionDataBodyDescriptor::iterate_body(map, obj, object_size, v);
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
        BodyDescriptorBase::iterate_code_pointer::<ObjectVisitor>(
            obj,
            data.c_wrapper_code.p(),
            v,
            TrustedPointerMode::Strong,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        WasmFunctionDataBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v);
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmExportedFunctionData, protected_instance_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmExportedFunctionData, function_index) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmExportedFunctionData, wrapper_budget) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmExportedFunctionDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmExportedFunctionDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(WasmExportedFunctionDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmExportedFunctionDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor>
            + IteratePointer<ObjectVisitor>
            + IterateProtectedPointer<ObjectVisitor>,
    {
        WasmFunctionDataBodyDescriptor::iterate_body(map, obj, object_size, v);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        WasmFunctionDataBodyDescriptor::iterate_body_record_migrated_slot_visitor(map, obj, object_size, v);
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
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

rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmCapiFunctionDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmCapiFunctionDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmCapiFunctionDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmCapiFunctionDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmSuspenderObject, parent) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmSuspenderObject, promise) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmSuspenderObject, resume) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
            obj,
            offset_of!(WasmSuspenderObject, reject) as i32,
            v,
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { size_of::<WasmSuspenderObject>() as i32 }
}

rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmSuspenderObjectBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmSuspenderObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmSuspenderObjectBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmSuspenderObjectBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        for offset in rt::values(TAGGED_FIELD_OFFSETS.p().begin().__i, TAGGED_FIELD_OFFSETS.p().end().__i) {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(obj, offset as i32, v);
        }
        for offset in rt::values(PROTECTED_FIELD_OFFSETS.p().begin().__i, PROTECTED_FIELD_OFFSETS.p().end().__i) {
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        for offset in rt::values(TAGGED_FIELD_OFFSETS.p().begin().__i, TAGGED_FIELD_OFFSETS.p().end().__i) {
            BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(obj, offset as i32, v);
        }
        for offset in rt::values(PROTECTED_FIELD_OFFSETS.p().begin().__i, PROTECTED_FIELD_OFFSETS.p().end().__i) {
            BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(obj, offset as i32, v);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmTrustedInstanceData::SIZE as i32 }
}

rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmTrustedInstanceDataBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmTrustedInstanceDataBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(WasmTrustedInstanceDataBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(WasmTrustedInstanceDataBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let table = unchecked_cast_heap_object::<Tagged<WasmTableObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<_, _, { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG }>(
            obj,
            table.trusted_dispatch_table.p(),
            v,
            TrustedPointerMode::Strong,
        );
        BodyDescriptorBase::iterate_trusted_pointer::<_, _, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            obj,
            table.trusted_data.p(),
            v,
            TrustedPointerMode::Strong,
        );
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointerBytecodeArray<
                WasmDispatchTable,
                ObjectVisitor,
                { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG },
            > + IterateTrustedPointerBytecodeArray<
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
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmDispatchTable,
            ObjectVisitor,
            { WASM_DISPATCH_TABLE_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, table.trusted_dispatch_table.p(), v, TrustedPointerMode::Strong);
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, table.trusted_data.p(), v, TrustedPointerMode::Strong);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmTableObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmTableObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmTableObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let global = unchecked_cast_heap_object::<Tagged<WasmGlobalObject>>(obj);
        BodyDescriptorBase::iterate_trusted_pointer::<_, _, { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG }>(
            obj,
            global.trusted_data.p(),
            v,
            TrustedPointerMode::Strong,
        );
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>
            + IterateTrustedPointerBytecodeArray<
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
        <BodyDescriptorBase as IterateTrustedPointerBytecodeArray<
            WasmTrustedInstanceData,
            ObjectVisitor,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >>::iterate_trusted_pointer(obj, global.trusted_data.p(), v, TrustedPointerMode::Strong);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
            obj,
            JSObjectBodyDescriptor::START_OFFSET,
            offset_of!(WasmGlobalObject, trusted_data) as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmGlobalObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmGlobalObjectBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmGlobalObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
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
        v: Ptr<ObjectVisitor>,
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
        let length = trusted_cast::<WasmDispatchTable, HeapObject, _, Tagged<WasmDispatchTable>>(obj)
            .length_with_acquire_load_tag(ACQUIRE_LOAD);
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
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            WasmDispatchTable::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            WasmDispatchTable::PROTECTED_USES_OFFSET as i32,
            v,
        );
        let length = trusted_cast::<WasmDispatchTable, HeapObject, _, Tagged<WasmDispatchTable>>(obj)
            .length_with_acquire_load_tag(ACQUIRE_LOAD);
        for i in 0..length {
            BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
                obj,
                WasmDispatchTable::offset_of(i).wrapping_add(WasmDispatchTable::IMPLICIT_ARG_BIAS as i32),
                v,
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: Tagged<WasmDispatchTable>) -> i32 {
        let capacity = object.capacity();
        WasmDispatchTable::size_for(capacity)
    }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator_2<ObjectVisitor> for WasmDispatchTableBodyDescriptor
where
    BodyDescriptorBase: IterateSelfTrustedPointer<ObjectVisitor> + IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        <BodyDescriptorBase as IterateProtectedPointer<ObjectVisitor>>::iterate_protected_pointer(
            obj,
            WasmDispatchTableForImports::PROTECTED_OFFHEAP_DATA_OFFSET as i32,
            v,
        );
        let length =
            trusted_cast::<WasmDispatchTableForImports, HeapObject, _, Tagged<WasmDispatchTableForImports>>(obj)
                .length_with_acquire_load_tag(ACQUIRE_LOAD);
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
        let length = object.length();
        WasmDispatchTableForImports::size_for(length)
    }
}

impl<ObjectVisitor: Copy> IterateBodyExternalPointerSlotInvalidator_2<ObjectVisitor>
    for WasmDispatchTableForImportsBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        if !WasmArray::gc_safe_element_type(map).is_ref() {}
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        if !WasmArray::gc_safe_element_type(map).is_ref() {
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
        WasmArray::size_for(map, unchecked_cast_heap_object::<Tagged<WasmArray>>(object).length() as i32)
    }
}

rt::forward!(WasmArrayBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmArrayBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmArrayBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(WasmArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStructBodyDescriptor {
    pub _empty: u8,
}

impl WasmStructBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.cast::<visitors::ObjectVisitor>().visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.cast::<visitors::ObjectVisitor>().visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.cast::<MarkingVisitorBase<ObjectVisitor>>()
                    .visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_promoted_page_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmStruct>>(obj);
        let type_ = WasmStruct::gc_safe_type(map);
        if type_.is_descriptor() {
            // DCHECK(!v8_flags.wasm_merged_descriptors);
            // The associated Map is stored where the first field would otherwise be.
            // DCHECK(type->field_count() == 0 || type->field_offset(0) != 0);
            v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(0));
        }
        let mut i: u32 = 0;
        while i < type_.field_count() {
            let offset = type_.field_offset(i) as i32;
            if type_.field(i).is_ref() {
                v.visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmStruct::gc_safe_size(map) }
}

rt::forward!(WasmStructBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(WasmStructBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmStructBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(WasmStructBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body_promoted_page_record_migrated_slot_visitor);
rt::forward!(WasmStructBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(WasmStructBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(WasmStructBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(WasmStructBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(WasmStructBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for WasmStructBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        WasmStructBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(WasmStructBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNullBodyDescriptor {
    pub _empty: u8,
}

impl WasmNullBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { WasmNull::SIZE }
}

rt::forward!(WasmNullBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { map.instance_size() }
}

rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ExternalPointerSlotInvalidator>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<PromotedPageRecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ConcurrentMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<MainMarkingVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<SharedHeapObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ObjectVisitorForwarder>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<RecordMigratedSlotVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerCopiedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(WasmMemoryObjectBodyDescriptor as IterateBodyExternalPointerSlotInvalidator<ScavengerPromotedObjectVisitor>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBodyExternalPointerSlotInvalidator<YoungGenerationMarkingVisitor<N>>
    for WasmMemoryObjectBodyDescriptor
{
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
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
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        v.visit_external_pointer(obj, ExternalPointerSlot::from_1_1(string.resource_data.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_promoted_page_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {}
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_external_pointer(obj, ExternalPointerSlot::from_1_1(string.resource_data.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitExternalPointer,
    {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.cast::<visitors::ObjectVisitor>()
            .visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            ExternalPointerSlot::from_1_1(string.resource_data.p()),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        v.visit_external_pointer(obj, ExternalPointerSlot::from_1_1(string.resource_data.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        v.visit_external_pointer(obj, ExternalPointerSlot::from_1_1(string.resource_data.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {
            return;
        }
        v.visit_external_pointer(obj, ExternalPointerSlot::from_1_1(string.resource_data.p()));
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let string = unchecked_cast_heap_object::<Tagged<ExternalString>>(obj);
        v.visit_cpp_heap_pointer(obj, CppHeapPointerSlot::from_cpp_heap_pointer_member(string.resource.p()));
        if string.is_uncached() {}
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        let type_ = map.instance_type();
        let is_uncached = (type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag;
        (if is_uncached { size_of::<UncachedExternalString>() } else { size_of::<ExternalString>() }) as i32
    }
}

rt::forward!(ExternalStringBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body_promoted_page_record_migrated_slot_visitor);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_2::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(ExternalStringBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_2::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for ExternalStringBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        ExternalStringBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(ExternalStringBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoverageInfoBodyDescriptor {
    pub _empty: u8,
}

impl CoverageInfoBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        let info = cast::<CoverageInfo, HeapObject, _, Tagged<CoverageInfo>>(object);
        CoverageInfo::size_for(info.slot_count())
    }
}

rt::forward!(CoverageInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(map: Tagged<Map>, obj: TaggedHeapObject, v: Ptr<ObjectVisitor>)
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
        if istream.is_fully_initialized() {
            rt::local!(it = RelocIterator::construct_with_istream(istream, Self::RELOC_MODE_MASK));
            v.cast::<visitors::ObjectVisitor>().visit_reloc_info(istream, it);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_i32<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
    {
        Self::iterate_body(map, obj, v);
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor(map: Tagged<Map>, obj: TaggedHeapObject, v: Ptr<ObjectVisitor>) {
        BodyDescriptorBase::iterate_protected_pointer_object_visitor(obj, InstructionStream::CODE_OFFSET as i32, v);
        BodyDescriptorBase::iterate_protected_pointer_object_visitor(
            obj,
            InstructionStream::RELOCATION_INFO_OFFSET as i32,
            v,
        );
        let istream = unchecked_cast_heap_object::<Tagged<InstructionStream>>(obj);
        if istream.is_fully_initialized() {
            rt::local!(it = RelocIterator::construct_with_istream(istream, Self::RELOC_MODE_MASK));
            v.visit_reloc_info(istream, it);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<InstructionStream>>(object).size()
    }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for InstructionStreamBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        InstructionStreamBodyDescriptor::iterate_body_i32::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(InstructionStreamBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_maybe_weak_pointer(obj, offset_of!(Map, transitions_or_prototype_info) as i32, v);
        if is_extended_map(unchecked_cast_heap_object(obj)) {
            // Extended maps have additional fields after the transitions or
            // prototype info.
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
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
        if is_extended_map(unchecked_cast_heap_object(obj)) {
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
        unchecked_cast_heap_object::<Tagged<Map>>(obj).allocated_size()
    }
}

rt::forward!(MapBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(MapBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<ObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) = Self::iterate_body::<ObjectVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(MapBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(MapBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for MapBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        MapBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(MapBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMapBodyDescriptor {
    pub _empty: u8,
}

impl WasmCustomMapBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        const { assert!(Map::SIZE as usize == offset_of!(WasmCustomMap, js_wrapper)) };
        MapBodyDescriptor::iterate_body(map, obj, Map::SIZE, v);
        BodyDescriptorBase::iterate_pointers_object_visitor(
            obj,
            offset_of!(WasmCustomMap, js_wrapper) as i32,
            WasmCustomMap::HEADER_SIZE,
            v,
        );
        let wasm_struct = unchecked_cast_heap_object::<Tagged<WasmCustomMap>>(obj);
        // Not a typo: WasmCustomMap reuses some WasmStruct infrastructure.
        let type_ = WasmStruct::gc_safe_type(map);
        rt::dcheck!(StructTypeBase::is_descriptor(&*type_));
        let mut i: u32 = 0;
        while i < type_.field_count() {
            'next: {
                if !type_.field(i).is_ref() {
                    break 'next;
                }
                let offset = type_.field_offset(i) as i32;
                v.dyn_visit_pointer(wasm_struct.base, wasm_struct.raw_field(offset));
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
        v: Ptr<ObjectVisitor>,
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
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { object.size_from_map(map) }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for DataHandlerBodyDescriptor
where
    BodyDescriptorBase: IteratePointers<ObjectVisitor> + IterateMaybeWeakPointers<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        DataHandlerBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(DataHandlerBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        unchecked_cast_heap_object::<Tagged<Context>>(raw_object).allocated_size()
    }
}

rt::forward!(ContextBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_custom_weak_pointers(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        v.visit_cpp_heap_pointer(obj, obj.raw_cpp_heap_pointer_field(NativeContext::MICROTASK_QUEUE_OFFSET as i32));
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        v.cast::<MarkingVisitorBase<ObjectVisitor>>()
            .visit_cpp_heap_pointer(obj, obj.raw_cpp_heap_pointer_field(NativeContext::MICROTASK_QUEUE_OFFSET as i32));
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            Context::offset_of_data_start(),
            NativeContext::END_OF_STRONG_FIELDS_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_custom_weak_pointers(
            obj,
            NativeContext::START_OF_WEAK_FIELDS_OFFSET as i32,
            NativeContext::END_OF_WEAK_FIELDS_OFFSET as i32,
            v,
        );
        v.visit_cpp_heap_pointer(obj, obj.raw_cpp_heap_pointer_field(NativeContext::MICROTASK_QUEUE_OFFSET as i32));
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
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
        v.visit_cpp_heap_pointer(obj, obj.raw_cpp_heap_pointer_field(NativeContext::MICROTASK_QUEUE_OFFSET as i32));
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        // Strong fields start at elements[0]; length is a Smi before that and
        // doesn't need visitation.
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
        v.visit_cpp_heap_pointer(obj, obj.raw_cpp_heap_pointer_field(NativeContext::MICROTASK_QUEUE_OFFSET as i32));
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { NativeContext::SIZE as i32 }
}

rt::forward!(NativeContextBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(NativeContextBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body::<ConcurrentMarkingVisitor>);
rt::forward!(NativeContextBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body::<MainMarkingVisitor>);
rt::forward!(NativeContextBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(NativeContextBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(NativeContextBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(NativeContextBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer(obj, CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG), v);
        BodyDescriptorBase::iterate_protected_pointer(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer(obj, Code::POSITION_TABLE_OFFSET as i32, v);
        BodyDescriptorBase::iterate_js_dispatch_entry(obj, Code::DISPATCH_HANDLE_OFFSET as i32, v);
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        BodyDescriptorBase::iterate_self_trusted_pointer(obj, CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG), v);
        BodyDescriptorBase::iterate_protected_pointer(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer(obj, Code::POSITION_TABLE_OFFSET as i32, v);
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry(obj, Code::DISPATCH_HANDLE_OFFSET as i32, v);
        v.cast::<NewSpaceVisitor<ObjectVisitor>>().visit_instruction_stream_pointer(
            trusted_cast::<Code, HeapObject, _, _>(obj),
            obj.raw_instruction_stream_field(Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObjectInstructionStreamSlot<TrustedSpaceCompressionScheme, ProtectedPointerSlot>
            + ProcessStrongHeapObjectCompressedObjectSlot
            + ProcessStrongHeapObject
            + ProcessWeakHeapObject
            + ProcessStrongHeapObjectInstructionStreamSlot<ExternalCodeCompressionScheme, InstructionStreamSlot>,
    {
        BodyDescriptorBase::iterate_self_trusted_pointer_2(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_2(obj, Code::POSITION_TABLE_OFFSET as i32, v);
        BodyDescriptorBase::iterate_pointers(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry_2(obj, Code::DISPATCH_HANDLE_OFFSET as i32, v);
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_instruction_stream_pointer(
            trusted_cast::<Code, HeapObject, _, _>(obj),
            obj.raw_instruction_stream_field(Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer(obj, CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG), v);
        BodyDescriptorBase::iterate_protected_pointer(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer(obj, Code::POSITION_TABLE_OFFSET as i32, v);
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            Code::START_OF_STRONG_FIELDS_OFFSET as i32,
            Code::END_OF_STRONG_FIELDS_WITH_MAIN_CAGE_BASE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_js_dispatch_entry(obj, Code::DISPATCH_HANDLE_OFFSET as i32, v);
        v.visit_instruction_stream_pointer(
            trusted_cast::<Code, HeapObject, _, _>(obj),
            obj.raw_instruction_stream_field(Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        BodyDescriptorBase::iterate_self_trusted_pointer_object_visitor_forwarder(
            obj,
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_object_visitor_forwarder(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_object_visitor_forwarder(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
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
        v.visit_instruction_stream_pointer(
            trusted_cast::<Code, HeapObject, _, _>(obj),
            obj.raw_instruction_stream_field(Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            Code::DEOPTIMIZATION_DATA_OR_INTERPRETER_DATA_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_protected_pointer_record_migrated_slot_visitor(
            obj,
            Code::POSITION_TABLE_OFFSET as i32,
            v,
        );
        BodyDescriptorBase::iterate_pointers_record_migrated_slot_visitor(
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
        v.visit_instruction_stream_pointer(
            trusted_cast::<Code, HeapObject, _, _>(obj),
            obj.raw_instruction_stream_field(Code::INSTRUCTION_STREAM_OFFSET as i32),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { Code::SIZE as i32 }
}

rt::forward!(CodeBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(CodeBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(CodeBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(CodeBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for CodeBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        CodeBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(map, obj, object_size, v)
    }
}

rt::forward!(CodeBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(CodeBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(CodeBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(CodeBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(CodeBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(CodeBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IterateTrustedPointer<Code, ObjectVisitor, 13>,
    {
        let wrapper = unchecked_cast_heap_object::<Tagged<CodeWrapper>>(obj);
        BodyDescriptorBase::iterate_code_pointer::<ObjectVisitor>(obj, wrapper.code.p(), v, TrustedPointerMode::Strong);
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 { size_of::<CodeWrapper>() as i32 }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for CodeWrapperBodyDescriptor
where
    BodyDescriptorBase: IterateTrustedPointer<Code, ObjectVisitor, 13>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        CodeWrapperBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(CodeWrapperBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, obj: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderDataArrayBodyDescriptor {
    pub _empty: u8,
}

impl EmbedderDataArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body_external_pointer_slot_invalidator(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer(obj, offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET, v);
            v.visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointer<ObjectVisitor>,
    {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            <BodyDescriptorBase as IteratePointer<ObjectVisitor>>::iterate_pointer(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            v.cast::<visitors::ObjectVisitor>().visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer_2(obj, offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET, v);
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer_young_generation_marking_visitor(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            v.visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer_object_visitor_forwarder(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            v.visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let mut offset = EmbedderDataArray::offset_of_element_at(0);
        while offset < object_size {
            BodyDescriptorBase::iterate_pointer_record_migrated_slot_visitor(
                obj,
                offset + EmbedderDataSlot::TAGGED_PAYLOAD_OFFSET,
                v,
            );
            v.visit_cpp_heap_pointer(
                obj,
                obj.raw_cpp_heap_pointer_field(offset.wrapping_add(EmbedderDataSlot::CPP_HEAP_POINTER_OFFSET)),
            );
            offset = offset.wrapping_add(EMBEDDER_DATA_SLOT_SIZE);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { object.size_from_map(map) }
}

rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(EmbedderDataArrayBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for EmbedderDataArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        EmbedderDataArrayBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(EmbedderDataArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let table = unchecked_cast_heap_object::<Tagged<EphemeronHashTable>>(obj);
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let key_index = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                { ENTRY_SIZE },
                { ELEMENTS_START_INDEX },
            >(i);
            let value_index =
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i);
            BodyDescriptorBase::iterate_ephemeron(
                obj,
                i.as_int(),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(key_index),
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(value_index),
                v,
            );
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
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
        let range = table.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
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
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { object.size_from_map(map) }
}

pub trait IterateEphemeron<ObjectVisitor>: Sized {
    unsafe fn iterate_ephemeron(
        obj: TaggedHeapObject,
        index: i32,
        key_offset: i32,
        value_offset: i32,
        v: Ptr<ObjectVisitor>,
    );
}

rt::forward!(EphemeronHashTableBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(EphemeronHashTableBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(EphemeronHashTableBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body::<ObjectVisitorForwarder>);
rt::forward!(EphemeronHashTableBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(EphemeronHashTableBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(EphemeronHashTableBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        BodyDescriptorBase::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImpl + VisitExternalPointer,
    {
        BodyDescriptorBase::iterate_pointers_2::<_, N>(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
            obj,
            size_of::<HeapObject>() as i32,
            AccessorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, getter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_GETTER_TAG),
            ),
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(AccessorInfo, setter) as i32,
                CppHeapPointerTagRange::new(ACCESSOR_INFO_SETTER_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { AccessorInfo::SIZE }
}

rt::forward!(AccessorInfoBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_3::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(AccessorInfoBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_3::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for AccessorInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        AccessorInfoBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(AccessorInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        BodyDescriptorBase::iterate_pointers(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImpl + VisitExternalPointer,
    {
        BodyDescriptorBase::iterate_pointers_2::<_, N>(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
                &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
            obj,
            size_of::<HeapObject>() as i32,
            InterceptorInfo::END_OF_STRONG_FIELDS_OFFSET,
            v,
        );
        let is_named = cast::<InterceptorInfo, HeapObject, _, Tagged<InterceptorInfo>>(obj).is_named();
        if is_named {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
        } else {
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, getter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, setter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, query) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, descriptor) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, deleter) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, enumerator) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, definer) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, index_of) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG),
                ),
            );
            v.visit_external_pointer(
                obj,
                obj.raw_external_pointer_field(
                    offset_of!(InterceptorInfo, iterable_to_list) as i32,
                    CppHeapPointerTagRange::new(API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, object: TaggedHeapObject) -> i32 { InterceptorInfo::SIZE }
}

rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_3::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(InterceptorInfoBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_3::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for InterceptorInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        InterceptorInfoBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(InterceptorInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ExternalPointerSlotInvalidator>,
    ) {
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        BodyDescriptorBase: IteratePointers<ObjectVisitor>,
    {
        <BodyDescriptorBase as IteratePointers<ObjectVisitor>>::iterate_pointers(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectCompressedObjectSlot + ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        BodyDescriptorBase::iterate_pointers(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_3<ObjectVisitor: Copy, const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        ScavengerObjectVisitorBase<ObjectVisitor, N>: VisitPointersImpl + VisitExternalPointer,
    {
        BodyDescriptorBase::iterate_pointers_2::<_, N>(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        <ScavengerObjectVisitorBase<ObjectVisitor, N> as VisitExternalPointer>::visit_external_pointer(
            &v.cast::<ScavengerObjectVisitorBase<ObjectVisitor, N>>(),
            obj,
            obj.raw_external_pointer_field(
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        BodyDescriptorBase::iterate_pointers_young_generation_marking_visitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        BodyDescriptorBase::iterate_pointers_shared_heap_object_visitor(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
                offset_of!(FunctionTemplateInfo, callback) as i32,
                CppHeapPointerTagRange::new(FUNCTION_TEMPLATE_INFO_CALLBACK_TAG),
            ),
        );
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        BodyDescriptorBase::iterate_pointers_object_visitor_forwarder(
            obj,
            offset_of!(TemplateInfo, template_info_flags) as i32,
            (offset_of!(FunctionTemplateInfo, callback_data) as i32).wrapping_add(TAGGED_SIZE),
            v,
        );
        v.visit_external_pointer(
            obj,
            obj.raw_external_pointer_field(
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

rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body_external_pointer_slot_invalidator);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body::<RecordMigratedSlotVisitor>);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body_3::<ScavengerCopiedObjectVisitor, { ObjectAge::Young as i32 }>);
rt::forward!(FunctionTemplateInfoBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body_3::<ScavengerPromotedObjectVisitor, { ObjectAge::Old as i32 }>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for FunctionTemplateInfoBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        FunctionTemplateInfoBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(FunctionTemplateInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

/// TODO(jgruber): Combine these into generic Suffix descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl FixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<FixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(FixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<TrustedFixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(TrustedFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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
        unchecked_cast_heap_object::<Tagged<ProtectedFixedArray>>(raw_object).allocated_size()
    }
}

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for ProtectedFixedArrayBodyDescriptor
where
    BodyDescriptorBase: IterateProtectedPointer<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        ProtectedFixedArrayBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(ProtectedFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElementsBodyDescriptor {
    pub _empty: u8,
}

impl SloppyArgumentsElementsBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<SloppyArgumentsElements>>(raw_object).allocated_size()
    }
}

rt::forward!(SloppyArgumentsElementsBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfoBodyDescriptor {
    pub _empty: u8,
}

impl RegExpMatchInfoBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<RegExpMatchInfo>>(raw_object).allocated_size()
    }
}

rt::forward!(RegExpMatchInfoBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayListBodyDescriptor {
    pub _empty: u8,
}

impl ArrayListBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ArrayList>>(raw_object).allocated_size()
    }
}

rt::forward!(ArrayListBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakArrayListBodyDescriptor {
    pub _empty: u8,
}

impl WeakArrayListBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<WeakArrayList>>(raw_object).allocated_size()
    }
}

rt::forward!(WeakArrayListBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectBoilerplateDescriptionBodyDescriptor {
    pub _empty: u8,
}

impl ObjectBoilerplateDescriptionBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ObjectBoilerplateDescription>>(raw_object).allocated_size()
    }
}

rt::forward!(ObjectBoilerplateDescriptionBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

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
        v: Ptr<ObjectVisitor>,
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

impl<ObjectVisitor: Copy> IterateBody<ObjectVisitor, 0, 0> for FeedbackCellBodyDescriptor
where
    BodyDescriptorBase: IteratePointer<ObjectVisitor> + IterateJsDispatchEntry<ObjectVisitor>,
{
    #[inline(always)]
    unsafe fn iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitor>) {
        FeedbackCellBodyDescriptor::iterate_body::<ObjectVisitor>(map, obj, object_size, v)
    }
}

rt::forward!(FeedbackCellBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClosureFeedbackCellArrayBodyDescriptor {
    pub _empty: u8,
}

impl ClosureFeedbackCellArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ClosureFeedbackCellArray>>(raw_object).allocated_size()
    }
}

rt::forward!(ClosureFeedbackCellArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableBodyDescriptor {
    pub _empty: u8,
}

impl ScriptContextTableBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ScriptContextTable>>(raw_object).allocated_size()
    }
}

rt::forward!(ScriptContextTableBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<WeakFixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(WeakFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakHomomorphicFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl WeakHomomorphicFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<WeakHomomorphicFixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(WeakHomomorphicFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedWeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl TrustedWeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<TrustedWeakFixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(TrustedWeakFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtectedWeakFixedArrayBodyDescriptor {
    pub _empty: u8,
}

impl ProtectedWeakFixedArrayBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            v.cast::<visitors::ObjectVisitor>().visit_protected_pointer_protected_maybe_object_slot(
                host,
                host.raw_protected_maybe_object_field(offset),
            );
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>:
            ProcessStrongHeapObjectProtectedMaybeObjectSlot + ProcessWeakHeapObjectProtectedMaybeObjectSlot,
    {
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_protected_pointer_protected_maybe_object_slot(
                host,
                host.raw_protected_maybe_object_field(offset),
            );
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            v.visit_protected_pointer_protected_maybe_object_slot(host, host.raw_protected_maybe_object_field(offset));
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let host = trusted_cast::<TrustedObject, HeapObject, _, Tagged<TrustedObject>>(obj);
        let mut offset = ProtectedWeakFixedArray::offset_of_data_start();
        while offset < object_size {
            v.visit_protected_pointer_protected_maybe_object_slot(host, host.raw_protected_maybe_object_field(offset));
            offset = offset.wrapping_add(TAGGED_SIZE);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<ProtectedWeakFixedArray>>(raw_object).allocated_size()
    }
}

rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body::<PromotedPageRecordMigratedSlotVisitor>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body::<SharedHeapObjectVisitor>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for ProtectedWeakFixedArrayBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        ProtectedWeakFixedArrayBodyDescriptor::iterate_body::<YoungGenerationMarkingVisitor<N>>(
            map,
            obj,
            object_size,
            v,
        )
    }
}

rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);
rt::forward!(ProtectedWeakFixedArrayBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCacheBodyDescriptor {
    pub _empty: u8,
}

impl DoubleStringCacheBodyDescriptor {
    #[inline]
    pub unsafe fn iterate_body<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.cast::<visitors::ObjectVisitor>().visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_2<ObjectVisitor: Copy>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitor>,
    ) where
        MarkingVisitorBase<ObjectVisitor>: ProcessStrongHeapObject + ProcessWeakHeapObject,
    {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.cast::<MarkingVisitorBase<ObjectVisitor>>().visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_young_generation_marking_visitor<const N: i32>(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_promoted_page_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<PromotedPageRecordMigratedSlotVisitor>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_shared_heap_object_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<SharedHeapObjectVisitor>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_object_visitor_forwarder(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<ObjectVisitorForwarder>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn iterate_body_record_migrated_slot_visitor(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<RecordMigratedSlotVisitor>,
    ) {
        let host = cast::<DoubleStringCache, HeapObject, _, Tagged<DoubleStringCache>>(obj);
        let mut offset = DoubleStringCache::offset_of_data_start();
        while offset < object_size {
            // Visit tagged value of each entry.
            let slot = CompressedObjectSlot::new(
                host.address().wrapping_add(offset as usize).wrapping_add(offset_of!(DoubleStringCacheEntry, value)),
            );
            v.visit_pointer(host.base, slot);
            offset = offset.wrapping_add(size_of::<DoubleStringCacheEntry>() as i32);
        }
    }

    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<DoubleStringCache>>(raw_object).allocated_size()
    }
}

rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<ExternalPointerSlotInvalidator, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ExternalPointerSlotInvalidator>) = Self::iterate_body::<ExternalPointerSlotInvalidator>);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<ScavengerCopiedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerCopiedObjectVisitor>) = Self::iterate_body::<ScavengerCopiedObjectVisitor>);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<ScavengerPromotedObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ScavengerPromotedObjectVisitor>) = Self::iterate_body::<ScavengerPromotedObjectVisitor>);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<PromotedPageRecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<PromotedPageRecordMigratedSlotVisitor>) = Self::iterate_body_promoted_page_record_migrated_slot_visitor);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<ConcurrentMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ConcurrentMarkingVisitor>) = Self::iterate_body_2::<ConcurrentMarkingVisitor>);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<MainMarkingVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<MainMarkingVisitor>) = Self::iterate_body_2::<MainMarkingVisitor>);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<SharedHeapObjectVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<SharedHeapObjectVisitor>) = Self::iterate_body_shared_heap_object_visitor);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<ObjectVisitorForwarder, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<ObjectVisitorForwarder>) = Self::iterate_body_object_visitor_forwarder);
rt::forward!(DoubleStringCacheBodyDescriptor as IterateBody<RecordMigratedSlotVisitor, 0, 0>: iterate_body(map: Tagged<Map>, obj: TaggedHeapObject, object_size: i32, v: Ptr<RecordMigratedSlotVisitor>) = Self::iterate_body_record_migrated_slot_visitor);

impl<const N: i32> IterateBody<YoungGenerationMarkingVisitor<N>, 0, 0> for DoubleStringCacheBodyDescriptor {
    #[inline(always)]
    unsafe fn iterate_body(
        map: Tagged<Map>,
        obj: TaggedHeapObject,
        object_size: i32,
        v: Ptr<YoungGenerationMarkingVisitor<N>>,
    ) {
        DoubleStringCacheBodyDescriptor::iterate_body_young_generation_marking_visitor::<N>(map, obj, object_size, v)
    }
}

rt::forward!(DoubleStringCacheBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);
