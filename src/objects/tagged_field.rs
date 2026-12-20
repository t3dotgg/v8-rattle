// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h, src/objects/tagged-field.h

use crate::include::v8_local_handle;
use crate::lib::atomic::{
    AtomicBasePerThreadSynchState, AtomicU32, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::atomic_utils::{AsAtomicImpl, AsAtomicImplCastHelper};
use crate::src::base::memory::{ReadUnalignedValue, write_unaligned_value_i8, write_unaligned_value_i8_float64};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{HeapObjectReferenceType, RelaxedStoreTag};
use crate::src::common::ptr_compr::{
    CompressObject, DecompressTagged, ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl,
};
use crate::src::heap::heap_write_barrier;
use crate::src::heap::heap_write_barrier::{ForProtectedPointer, ForValue};
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::numbers::hash_seed::HashSeedData;
use crate::src::objects::api_callbacks;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::call_site_info::CallSiteInfoFlags;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::{CoverageInfo, DebugInfoFlags, DebuggerHints, StackFrameInfoFlags, StackTraceInfo};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, WeakArrayList,
    WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedIntegerArrayBase, TrustedByteArray, TrustedFixedAddressArray,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_date_time_format::JSDateTimeFormatFlags;
use crate::src::objects::js_display_names::JSDisplayNamesFlags;
use crate::src::objects::js_disposable_stack::JSDisposableStackBaseStatus;
use crate::src::objects::js_duration_format::{DisplayFlags, StyleFlags};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::AsyncGeneratorRequest;
use crate::src::objects::js_list_format::JSListFormatFlags;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRulesFlags;
use crate::src::objects::js_promise::{JSPromise, JSPromiseFlags};
use crate::src::objects::js_regexp::IrRegExpDataBits;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormatFlags;
use crate::src::objects::js_segment_iterator::JSSegmentIteratorFlags;
use crate::src::objects::js_segmenter::JSSegmenterFlags;
use crate::src::objects::js_segments::JSSegmentsFlags;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, JSFinalizationRegistryFlags, WeakCell};
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::managed::{CppGCManagedBase, TrustedManaged};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::promise::PromiseReaction;
use crate::src::objects::property_descriptor_object::PropertyDescriptorObjectFlags;
use crate::src::objects::prototype_info::PrototypeInfoFlags;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, ScriptFlags};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::{ModuleRequestFlags, SourceTextModule, SourceTextModuleFlags};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUndefinedReadOnly, TaggedUnion,
};
use crate::src::objects::tagged_impl::{New, TaggedImpl};
use crate::src::objects::templates::{
    FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, ObjectTemplateInfoFlags, TemplateInfoFlags,
};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionTrustedObject};
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WireBytesRef;
use crate::src::wasm::wasm_objects::{
    WasmCustomMapWrapper, WasmDispatchTable, WasmDispatchTableData, WasmDispatchTableForImports, WasmImportData,
    WasmInternalFunction, WasmStruct, WasmSuspenderObject, WasmTrustedInstanceData,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedMember<T, CompressionScheme = V8HeapCompressionSchemeImpl<MainCage>> {
    pub base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
    pub _of: std::marker::PhantomData<(T, CompressionScheme)>,
}

pub type TaggedMemberBytecodeArray = TaggedMember<BytecodeArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberCode = TaggedMember<Code, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberTrustedByteArray = TaggedMember<TrustedByteArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberTrustedFixedArray = TaggedMember<TrustedFixedArray, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberArrayList = TaggedMember<Union<ArrayList, Undefined>>;

pub type TaggedMemberAsyncGeneratorRequest = TaggedMember<Union<AsyncGeneratorRequest, Undefined>>;

pub type TaggedMemberByteArray = TaggedMember<Union<ByteArray, FixedArray>>;

pub type TaggedMemberCell = TaggedMember<Union<Cell, Undefined>>;

pub type TaggedMemberCoverageInfo = TaggedMember<Union<CoverageInfo, Undefined>>;

pub type TaggedMemberDependentCode = TaggedMember<Union<DependentCode, Map>>;

pub type TaggedMemberDescriptorArray = TaggedMember<Union<DescriptorArray, WasmStruct>>;

pub type TaggedMemberFixedArray = TaggedMember<Union<FixedArray, NumberDictionary>>;

pub type TaggedMemberFunctionTemplateInfo = TaggedMember<Union<FunctionTemplateInfo, Undefined>>;

pub type TaggedMemberFunctionTemplateRareData = TaggedMember<Union<FunctionTemplateRareData, Undefined>>;

pub type TaggedMemberJSArrayBuffer = TaggedMember<Union<JSArrayBuffer, Undefined>>;

pub type TaggedMemberJSFinalizationRegistry = TaggedMember<Union<JSFinalizationRegistry, Undefined>>;

pub type TaggedMemberJSFunctionSmi = TaggedMember<Union<JSFunction, Smi>>;

pub type TaggedMemberJSFunctionUndefined = TaggedMember<Union<JSFunction, Undefined>>;

pub type TaggedMemberJSModuleNamespace = TaggedMember<Union<JSModuleNamespace, Undefined>>;

pub type TaggedMemberJSObjectOrUndefined = TaggedMember<Union<JSObject, Undefined>>;

pub type TaggedMemberJSPromise = TaggedMember<Union<JSPromise, Undefined>>;

pub type TaggedMemberJSPrototype = TaggedMember<Union<JSReceiver, Null>>;

pub type TaggedMemberJSReceiver = TaggedMember<Union<JSReceiver, Undefined>>;

pub type TaggedMemberName = TaggedMember<Union<Name, Undefined>>;

pub type TaggedMemberObject = TaggedMember<Union<Object, Hole>>;

pub type TaggedMemberPrototypeSharedClosureInfo = TaggedMember<Union<PrototypeSharedClosureInfo, Undefined>>;

pub type TaggedMemberScopeInfo = TaggedMember<Union<ScopeInfo, Undefined>>;

pub type TaggedMemberSharedFunctionInfoScript = TaggedMember<Union<SharedFunctionInfo, Script>>;

pub type TaggedMemberSharedFunctionInfoUndefined = TaggedMember<Union<SharedFunctionInfo, Undefined>>;

pub type TaggedMemberSmiAllocationSite = TaggedMember<Union<Smi, AllocationSite>>;

pub type TaggedMemberSmiByteArray = TaggedMember<Union<Smi, ByteArray>>;

pub type TaggedMemberSmiBytecodeArray =
    TaggedMember<Union<Smi, BytecodeArray>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberSmiCell = TaggedMember<Union<Smi, Cell>>;

pub type TaggedMemberSmiCode = TaggedMember<Union<Smi, Code>>;

pub type TaggedMemberSmiCppGCManagedBase = TaggedMember<Union<Smi, CppGCManagedBase>>;

pub type TaggedMemberSmiFixedArray = TaggedMember<Union<Smi, FixedArray>>;

pub type TaggedMemberNumber = TaggedMember<Union<Smi, HeapNumber>>;

pub type TaggedMemberSmiHole = TaggedMember<Union<Smi, Hole>>;

pub type TaggedMemberSmiJSObject = TaggedMember<Union<Smi, JSObject>>;

pub type TaggedMemberSmiLoadHandler = TaggedMember<Union<Smi, LoadHandler>>;

pub type TaggedMemberSmiPromiseReaction = TaggedMember<Union<Smi, PromiseReaction>>;

pub type TaggedMemberSmiSharedFunctionInfo = TaggedMember<Union<Smi, SharedFunctionInfo>>;

pub type TaggedMemberSmiString = TaggedMember<Union<Smi, String>>;

pub type TaggedMemberSmiTrustedByteArray =
    TaggedMember<Union<Smi, TrustedByteArray>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberSmiTrustedObjectTrustedObject =
    TaggedMember<UnionTrustedObject, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberSmiTrustedObjectTrustedCage =
    TaggedMember<Union<Smi, TrustedObject>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberSmiUndefined = TaggedMember<Union<Smi, Undefined>>;

pub type TaggedMemberSmiWeakArrayList = TaggedMember<Union<Smi, WeakArrayList>>;

pub type TaggedMemberSourceTextModule = TaggedMember<Union<SourceTextModule, TheHole>>;

pub type TaggedMemberStackTraceInfo = TaggedMember<Union<StackTraceInfo, TheHole>>;

pub type TaggedMemberString = TaggedMember<Union<String, Undefined>>;

pub type TaggedMemberTheHole = TaggedMember<Union<TheHole, JSObject>>;

pub type TaggedMemberUndefinedAccessCheckInfo = TaggedMember<Union<Undefined, AccessCheckInfo>>;

pub type TaggedMemberUndefinedFunctionTemplateInfo = TaggedMember<Union<Undefined, FunctionTemplateInfo>>;

pub type TaggedMemberUndefinedInterceptorInfo = TaggedMember<Union<Undefined, InterceptorInfo>>;

pub type TaggedMemberUndefinedJSFunction = TaggedMember<Union<Undefined, JSFunction>>;

pub type TaggedMemberUndefinedObjectTemplateInfo = TaggedMember<Union<Undefined, ObjectTemplateInfo>>;

pub type TaggedMemberWasmCustomMapWrapper = TaggedMember<Union<WasmCustomMapWrapper, Null>>;

pub type TaggedMemberWasmTrustedInstanceDataUnion =
    TaggedMember<Union<WasmTrustedInstanceData, WasmImportData>, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberWeakArrayList = TaggedMember<Union<WeakArrayList, Undefined>>;

pub type TaggedMemberWeakCell = TaggedMember<Union<WeakCell, Undefined>>;

pub type TaggedMemberWeakFixedArray = TaggedMember<Union<WeakFixedArray, WeakArrayList>>;

pub type TaggedMemberWasmInternalFunction =
    TaggedMember<WasmInternalFunction, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberWasmSuspenderObject = TaggedMember<WasmSuspenderObject, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedMemberWasmTrustedInstanceData =
    TaggedMember<WasmTrustedInstanceData, V8HeapCompressionSchemeImpl<TrustedCage>>;

impl<T: Copy> TaggedMember<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, value: TaggedSmi)
    where
        Self: RelaxedStoreNoWriteBarrier<TaggedUnion<T, U>>,
        U: New<usize>,
    {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedUnion<T, U>>(this, TaggedUnion::<T, U>::from_tagged_smi(value));
    }

    #[inline]
    pub unsafe fn construct_from_read_only<U: Copy, V: Copy>(
        this: *mut Self,
        value: TaggedReadOnly<ReadOnly<U>, Tagged<U>>,
    ) where
        Self: RelaxedStoreNoWriteBarrier<V>,
        V: v8_local_handle::New<TaggedReadOnly<ReadOnly<U>, Tagged<U>>, ReadOnly<U>>,
    {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<V>(
            this,
            <V as v8_local_handle::New<TaggedReadOnly<ReadOnly<U>, Tagged<U>>, ReadOnly<U>>>::new(value),
        );
    }

    #[inline]
    pub unsafe fn load_4(self) -> TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>
    where
        TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>: New<usize>,
    {
        <TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> as New<usize>>::new(
            Self::tagged_to_full(self.base.ptr()),
        )
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr_3(
        this: *mut Self,
        host: *mut HeapObject,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier::<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(
            this, value,
        );
        Self::write_barrier::<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(
            this, host, value, mode,
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_tagged(this: *mut Self, value: Tagged<T>) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_union_tagged(this: *mut Self, value: TaggedUnion<T>) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_tagged_2(
        this: *mut Self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn write_barrier<U: Copy>(this: *mut Self, host: *mut HeapObject, value: U, mode: WriteBarrierMode)
    where
        heap_write_barrier::WriteBarrier: ForValue<U, T>,
    {
        <heap_write_barrier::WriteBarrier as ForValue<U, T>>::for_value(
            host,
            this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            value,
            mode,
        );
    }
}

/// Stores a BitFieldGroup<Group, uint32_t> as a Smi. The bits must fit in
/// 31 bits. Torque uses SmiTagged<GroupName>, where GroupName extends uint31.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiBitFieldMember<Group> {
    pub base: TaggedMember<Smi>,
    pub _of: std::marker::PhantomData<Group>,
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UnalignedValueMember<T, const N: usize> {
    pub storage: [i8; N],
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> UnalignedValueMember<T, 8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: T)
    where
        Self: SetValue<T>,
    {
        <Self as SetValue<T>>::set_value(this, value);
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> T
    where
        *const i8: ReadUnalignedValue<T>,
    {
        <*const i8 as ReadUnalignedValue<T>>::read_unaligned_value(&raw const (*this).storage as *const i8)
    }
}

impl UnalignedValueMember<usize, 8> {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: usize) {
        write_unaligned_value_i8::<usize>(&raw mut (*this).storage as *mut i8, value);
    }
}

impl UnalignedValueMember<Float64, 8> {
    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Float64) {
        write_unaligned_value_i8_float64(&raw mut (*this).storage as *mut i8, value);
    }
}

impl UnalignedValueMember<HashSeedData, 32> {
    #[inline]
    pub unsafe fn address(this: *const Self) -> *const HashSeedData {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        &raw const (*this).storage as *const HashSeedData
    }

    #[inline]
    pub unsafe fn address_mut(this: *mut Self) -> *mut HashSeedData {
        // Only safe to call when the storage was aligned after all by careful
        // heap allocation.
        &raw mut (*this).storage as *mut HashSeedData
    }
}

pub trait SetValue<T>: Sized {
    unsafe fn set_value(this: *mut Self, value: T);
}

impl SetValue<usize> for UnalignedValueMember<usize, 8> {
    #[inline(always)]
    unsafe fn set_value(this: *mut Self, value: usize) { UnalignedValueMember::<usize, 8>::set_value(this, value) }
}

impl SetValue<Float64> for UnalignedValueMember<Float64, 8> {
    #[inline(always)]
    unsafe fn set_value(this: *mut Self, value: Float64) { UnalignedValueMember::<Float64, 8>::set_value(this, value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnalignedDoubleMember {
    pub base: UnalignedValueMember<Float64, 8>,
}

impl UnalignedDoubleMember {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: Float64) {
        UnalignedValueMember::<Float64, 8>::construct(this as *mut UnalignedValueMember<Float64, 8>, value);
    }

    #[inline]
    pub unsafe fn construct_from_f64(this: *mut Self, value: f64) {
        UnalignedValueMember::<Float64, 8>::construct(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::from_maybe_nan(value),
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 {
        Float64::get_scalar(&UnalignedValueMember::<Float64, 8>::value(this as *const UnalignedValueMember<Float64, 8>))
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: f64) {
        UnalignedValueMember::<Float64, 8>::set_value(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::from_maybe_nan(value),
        );
    }

    #[inline]
    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        UnalignedValueMember::<Float64, 8>::value(this as *const UnalignedValueMember<Float64, 8>).get_bits()
    }

    #[inline]
    pub unsafe fn set_value_as_bits(this: *mut Self, value: usize) {
        UnalignedValueMember::<Float64, 8>::set_value(
            this as *mut UnalignedValueMember<Float64, 8>,
            Float64::from_bits(value),
        );
    }
}

const _: () = assert!(align_of::<UnalignedDoubleMember>() == align_of::<u32>());

const _: () = assert!(size_of::<UnalignedDoubleMember>() == size_of::<f64>());

/// JSDispatchHandleMember stores a 32-bit JSDispatchHandle as a member of a
/// HeapObject subclass. Explicit padding must be added to the containing
/// class on builds with TAGGED_SIZE == 8.
///
/// Use HeapObject::allocate_and_install_js_dispatch_handle() to install the handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchHandleMember {
    pub storage: AtomicU32,
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn new() -> Self { Self { storage: AtomicU32::from_d(0) } }
}

const _: () = assert!(size_of::<JSDispatchHandleMember>() == size_of::<u32>());

// OFFSET_OF_DATA_START(T) returns the offset of the FLEXIBLE_ARRAY_MEMBER of
// the class T.

/// This helper static class represents a tagged field of type T at offset
/// kFieldOffset inside some host HeapObject.
/// For full-pointer mode this type adds no overhead but when pointer
/// compression is enabled such class allows us to use proper decompression
/// function depending on the field type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedField<T, const FIELD_OFFSET: i32 = 0, CompressionScheme = V8HeapCompressionSchemeImpl<MainCage>> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, CompressionScheme)>,
}

pub type TaggedFieldCode = TaggedField<Code, 4, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldFixedUInt32Array = TaggedField<FixedIntegerArrayBase<u32, ByteArray>, 20>;

pub type TaggedFieldInstructionStream = TaggedField<InstructionStream, 20, ExternalCodeCompressionScheme>;

pub type TaggedFieldObject0 = TaggedField<Object, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldObject20 = TaggedField<Object, 20, ExternalCodeCompressionScheme>;

pub type TaggedFieldObject4 = TaggedField<Object, 4, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldObject8 = TaggedField<Object, 8, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldProtectedFixedArray = TaggedField<ProtectedFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldProtectedWeakFixedArray =
    TaggedField<ProtectedWeakFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldTrustedByteArray0 = TaggedField<TrustedByteArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldTrustedByteArray8 = TaggedField<TrustedByteArray, 8, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldTrustedFixedAddressArray =
    TaggedField<TrustedFixedAddressArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldTrustedFixedArray = TaggedField<TrustedFixedArray, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldWasmDispatchTableData =
    TaggedField<TrustedManaged<WasmDispatchTableData>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldNativeModule =
    TaggedField<TrustedManaged<NativeModule>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldTrustedObject = TaggedField<TrustedObject, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldWireBytesRef =
    TaggedField<TrustedPodArray<WireBytesRef>, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldWasmDispatchTable = TaggedField<WasmDispatchTable, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

pub type TaggedFieldWasmDispatchTableForImports =
    TaggedField<WasmDispatchTableForImports, 0, V8HeapCompressionSchemeImpl<TrustedCage>>;

impl<T: Copy, U: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V8HeapCompressionSchemeImpl<U> as DecompressTagged>::decompress_tagged(tagged_value)
    }

    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32 { V8HeapCompressionSchemeImpl::<U>::compress_object(value) }

    #[inline]
    pub unsafe fn construct_with_witness<V: Copy>(this: *mut Self, witness: *const AllocationWitness, value: V)
    where
        Self: Store_2<V>,
    {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        <Self as Store_2<V>>::store(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn load(self) -> Tagged<T>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <Tagged<T>>::with_ptr(Self::tagged_to_full(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn load_2(self) -> TaggedUnion<T>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <TaggedUnion<T>>::with_ptr_2(Self::tagged_to_full(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn load_3(self) -> TaggedUnion<T, TaggedObject>
    where
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        TaggedUnion::<T, TaggedObject>::with_ptr_2(Self::tagged_to_full(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged<T>, mode: WriteBarrierMode)
    where
        Self: WriteBarrier<Tagged<T>>,
    {
        Self::store_no_write_barrier::<Tagged<T>>(this, value);
        <Self as WriteBarrier<Tagged<T>>>::write_barrier(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr(
        this: *mut Self,
        host: *mut HeapObject,
        value: TaggedUnion<T>,
        mode: WriteBarrierMode,
    ) where
        Self: WriteBarrier<TaggedUnion<T>>,
    {
        Self::store_no_write_barrier::<TaggedUnion<T>>(this, value);
        <Self as WriteBarrier<TaggedUnion<T>>>::write_barrier(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_heap_object_ptr_2(
        this: *mut Self,
        host: *mut HeapObject,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) where
        Self: WriteBarrier<TaggedUnion<T, TaggedObject>>,
    {
        Self::store_no_write_barrier::<TaggedUnion<T, TaggedObject>>(this, value);
        <Self as WriteBarrier<TaggedUnion<T, TaggedObject>>>::write_barrier(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_load<V: Copy>(this: *const Self) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V as New<usize>>::new(Self::tagged_to_full(AsAtomicImpl::<i32>::relaxed_load::<u32>(TaggedImpl::<
            { HeapObjectReferenceType::WEAK as i32 },
            u32,
        >::ptr_location_const(
            this as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        ))))
    }

    #[inline]
    pub unsafe fn relaxed_store<V: Copy>(this: *mut Self, host: *mut HeapObject, value: V, mode: WriteBarrierMode)
    where
        Self: RelaxedStoreNoWriteBarrier<V> + WriteBarrier<V>,
    {
        <Self as RelaxedStoreNoWriteBarrier<V>>::relaxed_store_no_write_barrier(this, value);
        <Self as WriteBarrier<V>>::write_barrier(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn acquire_load<V: Copy>(this: *const Self) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        <V as New<usize>>::new(Self::tagged_to_full(AsAtomicImpl::<i32>::acquire_load_const::<u32>(TaggedImpl::<
            { HeapObjectReferenceType::WEAK as i32 },
            u32,
        >::ptr_location_const(
            this as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        ))))
    }

    #[inline]
    pub unsafe fn release_store<V: Copy>(this: *mut Self, host: *mut HeapObject, value: V, mode: WriteBarrierMode)
    where
        Self: ReleaseStoreNoWriteBarrier<V> + WriteBarrier<V>,
    {
        <Self as ReleaseStoreNoWriteBarrier<V>>::release_store_no_write_barrier(this, value);
        <Self as WriteBarrier<V>>::write_barrier(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn store_no_write_barrier<V: Copy>(this: *mut Self, value: V)
    where
        Self: RelaxedStoreNoWriteBarrier<V>,
    {
        <Self as RelaxedStoreNoWriteBarrier<V>>::relaxed_store_no_write_barrier(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: Tagged<T>) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged(this: *mut Self, value: TaggedUnion<T>) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged_2(this: *mut Self, value: TaggedUnion<T, TaggedObject>) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_tagged_3(
        this: *mut Self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier(this: *mut Self, value: TaggedUnion<T, TaggedObject>) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl TaggedMember<Smi> {
    #[inline]
    pub unsafe fn tagged_to_full_smi(tagged_value: u32) -> usize {
        V8HeapCompressionSchemeImpl::<MainCage>::decompress_tagged_signed(tagged_value)
    }

    #[inline]
    pub unsafe fn construct_from_smi(this: *mut Self, value: TaggedSmi) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedSmi>(this, value);
    }

    #[inline]
    pub unsafe fn load_smi(self) -> TaggedSmi { TaggedSmi::with_ptr(Self::tagged_to_full_smi(self.base.ptr())) }

    #[inline]
    pub unsafe fn store_smi(this: *mut Self, host: *mut HeapObject, value: TaggedSmi, mode: WriteBarrierMode) {
        Self::store_no_write_barrier::<TaggedSmi>(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_load_smi(this: *const Self) -> TaggedSmi {
        TaggedSmi::with_ptr(Self::tagged_to_full_smi(AsAtomicImpl::<i32>::relaxed_load::<u32>(TaggedImpl::<
            { HeapObjectReferenceType::WEAK as i32 },
            u32,
        >::ptr_location_const(
            this as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
        ))))
    }

    #[inline]
    pub unsafe fn relaxed_store_smi(this: *mut Self, host: *mut HeapObject, value: TaggedSmi, mode: WriteBarrierMode) {
        Self::relaxed_store_no_write_barrier_smi(this, value);
    }

    #[inline]
    pub unsafe fn acquire_load_smi(this: *const Self) -> TaggedSmi {
        TaggedSmi::with_ptr(Self::tagged_to_full_smi(AsAtomicImpl::<i32>::acquire_load_const::<u32>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location_const(
                this as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
        )))
    }

    #[inline]
    pub unsafe fn release_store_smi(this: *mut Self, host: *mut HeapObject, value: TaggedSmi, mode: WriteBarrierMode) {
        Self::release_store_no_write_barrier_smi(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_smi(this: *mut Self, value: TaggedSmi) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_smi(this: *mut Self, value: TaggedSmi) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember<Object> {
    #[inline]
    pub unsafe fn construct_from_object(this: *mut Self, value: TaggedSmi) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedObject>(this, TaggedObject::from_tagged_impl(value.base));
    }

    #[inline]
    pub unsafe fn construct_with_witness_object(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: TaggedObject,
        p3: RelaxedStoreTag,
    ) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::relaxed_store::<TaggedObject>(
            this,
            AllocationWitness::object(witness),
            value,
            AllocationWitness::write_barrier_mode(witness),
        );
    }

    #[inline]
    pub unsafe fn load_object(self) -> TaggedObject { TaggedObject::with_o(Self::tagged_to_full(self.base.ptr())) }

    #[inline]
    pub unsafe fn store_object(this: *mut Self, host: *mut HeapObject, value: TaggedObject, mode: WriteBarrierMode) {
        Self::store_no_write_barrier::<TaggedObject>(this, value);
        Self::write_barrier::<TaggedObject>(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_object(this: *mut Self, value: TaggedObject) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_object(this: *mut Self, value: TaggedObject) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember<HeapObject> {
    #[inline]
    pub unsafe fn construct_from_read_only_undefined(this: *mut Self, value: TaggedUndefinedReadOnly) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedHeapObject>(this, value.base.base);
    }

    #[inline]
    pub unsafe fn load_heap_object(self) -> TaggedHeapObject {
        TaggedHeapObject::with_ptr(Self::tagged_to_full(self.base.ptr()))
    }

    #[inline]
    pub unsafe fn store_heap_object(
        this: *mut Self,
        host: *mut HeapObject,
        value: TaggedHeapObject,
        mode: WriteBarrierMode,
    ) {
        Self::store_no_write_barrier::<TaggedHeapObject>(this, value);
        Self::write_barrier::<TaggedHeapObject>(this, host, value, mode);
    }

    #[inline]
    pub unsafe fn relaxed_store_no_write_barrier_heap_object(this: *mut Self, value: TaggedHeapObject) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }

    #[inline]
    pub unsafe fn release_store_no_write_barrier_heap_object(this: *mut Self, value: TaggedHeapObject) {
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::ptr_location(
                this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            Self::full_to_tagged(value.base.ptr()),
        );
    }
}

impl TaggedMember<Object> {
    #[inline]
    pub unsafe fn construct_from_read_only_2<U: Copy>(this: *mut Self, value: TaggedReadOnly<ReadOnly<U>, Tagged<U>>) {
        *(this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>) =
            TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new();
        Self::store_no_write_barrier::<TaggedObject>(this, TaggedObject::from_tagged_impl(value.base.base.base));
    }
}

pub trait Store_2<T>: Sized {
    unsafe fn store(this: *mut Self, host: *mut HeapObject, value: T, mode: WriteBarrierMode);
}

impl<T: Copy, U: Copy> Store_2<Tagged<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<Tagged<T>>,
{
    #[inline(always)]
    unsafe fn store(this: *mut Self, host: *mut HeapObject, value: Tagged<T>, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store(this, host, value, mode)
    }
}

impl Store_2<TaggedObject> for TaggedMember<Object> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, host: *mut HeapObject, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(this, host, value, mode)
    }
}

impl<T: Copy, U: Copy> Store_2<TaggedUnion<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<TaggedUnion<T>>,
{
    #[inline(always)]
    unsafe fn store(this: *mut Self, host: *mut HeapObject, value: TaggedUnion<T>, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store_heap_object_ptr(this, host, value, mode)
    }
}

impl<T: Copy, U: Copy> Store_2<TaggedUnion<T, TaggedObject>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
where
    Self: WriteBarrier<TaggedUnion<T, TaggedObject>>,
{
    #[inline(always)]
    unsafe fn store(
        this: *mut Self,
        host: *mut HeapObject,
        value: TaggedUnion<T, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::store_heap_object_ptr_2(this, host, value, mode)
    }
}

pub trait RelaxedStoreNoWriteBarrier<T>: Sized {
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: T);
}

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<Tagged<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: Tagged<T>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier(this, value)
    }
}

impl RelaxedStoreNoWriteBarrier<TaggedHeapObject> for TaggedMember<HeapObject> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: TaggedHeapObject) {
        <TaggedMember<HeapObject>>::relaxed_store_no_write_barrier_heap_object(this, value)
    }
}

impl RelaxedStoreNoWriteBarrier<TaggedObject> for TaggedMember<Object> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: TaggedObject) {
        <TaggedMember<Object>>::relaxed_store_no_write_barrier_object(this, value)
    }
}

impl RelaxedStoreNoWriteBarrier<TaggedSmi> for TaggedMember<Smi> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: TaggedSmi) {
        <TaggedMember<Smi>>::relaxed_store_no_write_barrier_smi(this, value)
    }
}

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<TaggedUnion<T>> for TaggedMember<T, V8HeapCompressionSchemeImpl<U>> {
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: TaggedUnion<T>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged(this, value)
    }
}

impl<T: Copy, U: Copy> RelaxedStoreNoWriteBarrier<TaggedUnion<T, TaggedObject>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(this: *mut Self, value: TaggedUnion<T, TaggedObject>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged_2(this, value)
    }
}

impl<T: Copy, U: Copy>
    RelaxedStoreNoWriteBarrier<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store_no_write_barrier(
        this: *mut Self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::relaxed_store_no_write_barrier_tagged_3(this, value)
    }
}

pub trait ReleaseStoreNoWriteBarrier<T>: Sized {
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: T);
}

impl<T: Copy> ReleaseStoreNoWriteBarrier<Tagged<T>> for TaggedMember<T> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: Tagged<T>) {
        <TaggedMember<T>>::release_store_no_write_barrier_tagged(this, value)
    }
}

impl ReleaseStoreNoWriteBarrier<TaggedHeapObject> for TaggedMember<HeapObject> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: TaggedHeapObject) {
        <TaggedMember<HeapObject>>::release_store_no_write_barrier_heap_object(this, value)
    }
}

impl ReleaseStoreNoWriteBarrier<TaggedObject> for TaggedMember<Object> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: TaggedObject) {
        <TaggedMember<Object>>::release_store_no_write_barrier_object(this, value)
    }
}

impl<T: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T>> for TaggedMember<T> {
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: TaggedUnion<T>) {
        <TaggedMember<T>>::release_store_no_write_barrier_union_tagged(this, value)
    }
}

impl<T: Copy, U: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T, TaggedObject>>
    for TaggedMember<T, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(this: *mut Self, value: TaggedUnion<T, TaggedObject>) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<U>>::release_store_no_write_barrier(this, value)
    }
}

impl<T: Copy> ReleaseStoreNoWriteBarrier<TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>
    for TaggedMember<T>
{
    #[inline(always)]
    unsafe fn release_store_no_write_barrier(
        this: *mut Self,
        value: TaggedUnion<T, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        <TaggedMember<T>>::release_store_no_write_barrier_tagged_2(this, value)
    }
}

pub trait WriteBarrier<T>: Sized {
    unsafe fn write_barrier(this: *mut Self, host: *mut HeapObject, value: T, mode: WriteBarrierMode);
}

impl<T: Copy> TaggedMember<T, V8HeapCompressionSchemeImpl<TrustedCage>> {
    #[inline]
    pub unsafe fn write_barrier_2<U: Copy>(this: *mut Self, host: *mut HeapObject, value: U, mode: WriteBarrierMode)
    where
        heap_write_barrier::WriteBarrier: ForProtectedPointer<U, T>,
    {
        // Trusted-space TaggedMembers are always trusted->trusted (or trusted->
        // shared-trusted). The dedicated barrier records TRUSTED_TO_SHARED_-
        // TRUSTED entries that the generational ForValue barrier would miss;
        // it is required without the sandbox as well, since the verifier checks
        // the remembered set regardless of the sandbox flag.
        <heap_write_barrier::WriteBarrier as ForProtectedPointer<U, T>>::for_protected_pointer(
            host,
            this as *mut TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            value,
            mode,
        );
    }
}

impl<U: Copy, T: Copy> WriteBarrier<U> for TaggedMember<T>
where
    heap_write_barrier::WriteBarrier: ForValue<U, T>,
{
    #[inline(always)]
    unsafe fn write_barrier(this: *mut Self, host: *mut HeapObject, value: U, mode: WriteBarrierMode) {
        <TaggedMember<T>>::write_barrier::<U>(this, host, value, mode)
    }
}

impl<U: Copy, T: Copy> WriteBarrier<U> for TaggedMember<T, V8HeapCompressionSchemeImpl<TrustedCage>>
where
    heap_write_barrier::WriteBarrier: ForProtectedPointer<U, T>,
{
    #[inline(always)]
    unsafe fn write_barrier(this: *mut Self, host: *mut HeapObject, value: U, mode: WriteBarrierMode) {
        TaggedMember::<T, V8HeapCompressionSchemeImpl<TrustedCage>>::write_barrier_2::<U>(this, host, value, mode)
    }
}

impl<Group: Copy> SmiBitFieldMember<Group> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, value: Group)
    where
        Self: Store<Group>,
    {
        *(this as *mut TaggedMember<Smi>) = <TaggedMember<Smi>>::new();
        <Self as Store<Group>>::store(this, value);
    }

    #[inline]
    pub unsafe fn load(self) -> Group
    where
        Group: api_callbacks::New<u32>,
    {
        <Group as api_callbacks::New<u32>>::new(Smi::to31_bit_pattern(TaggedObject::from_tagged_impl(
            self.base.load_smi().base,
        )))
    }

    #[inline]
    pub unsafe fn relaxed_load(this: *const Self) -> Group
    where
        Group: api_callbacks::New<u32>,
    {
        <Group as api_callbacks::New<u32>>::new(Smi::to31_bit_pattern(TaggedObject::from_tagged_impl(
            <TaggedMember<Smi>>::relaxed_load_smi(this as *const TaggedMember<Smi>).base,
        )))
    }
}

impl SmiBitFieldMember<ScriptFlags> {
    #[inline]
    pub unsafe fn construct_script_flags(this: *mut Self, value: ScriptFlags, p2: RelaxedStoreTag) {
        *(this as *mut TaggedMember<Smi>) = <TaggedMember<Smi>>::new();
        Self::relaxed_store(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_store(this: *mut Self, value: ScriptFlags) {
        <TaggedMember<Smi>>::relaxed_store_no_write_barrier_smi(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

pub trait Store<Group>: Sized {
    unsafe fn store(this: *mut Self, value: Group);
}

impl SmiBitFieldMember<CallSiteInfoFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: CallSiteInfoFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<DebuggerHints> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: DebuggerHints) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<IrRegExpDataBits> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: IrRegExpDataBits) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDateTimeFormatFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDateTimeFormatFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDisplayNamesFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDisplayNamesFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSDisposableStackBaseStatus> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSDisposableStackBaseStatus) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<DisplayFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: DisplayFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<StyleFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: StyleFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSFinalizationRegistryFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSFinalizationRegistryFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSListFormatFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSListFormatFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSPluralRulesFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSPluralRulesFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSPromiseFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSPromiseFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSRelativeTimeFormatFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSRelativeTimeFormatFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegmentIteratorFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegmentIteratorFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegmenterFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegmenterFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<JSSegmentsFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: JSSegmentsFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<ModuleRequestFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: ModuleRequestFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<ObjectTemplateInfoFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: ObjectTemplateInfoFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<PropertyDescriptorObjectFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: PropertyDescriptorObjectFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<PrototypeInfoFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: PrototypeInfoFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<SourceTextModuleFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: SourceTextModuleFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<StackFrameInfoFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: StackFrameInfoFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl SmiBitFieldMember<TemplateInfoFlags> {
    #[inline]
    pub unsafe fn store(this: *mut Self, value: TemplateInfoFlags) {
        <TaggedMember<Smi>>::store_no_write_barrier::<TaggedSmi>(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl Store<CallSiteInfoFlags> for SmiBitFieldMember<CallSiteInfoFlags> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, value: CallSiteInfoFlags) {
        SmiBitFieldMember::<CallSiteInfoFlags>::store(this, value)
    }
}

impl Store<ModuleRequestFlags> for SmiBitFieldMember<ModuleRequestFlags> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, value: ModuleRequestFlags) {
        SmiBitFieldMember::<ModuleRequestFlags>::store(this, value)
    }
}

impl Store<PropertyDescriptorObjectFlags> for SmiBitFieldMember<PropertyDescriptorObjectFlags> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, value: PropertyDescriptorObjectFlags) {
        SmiBitFieldMember::<PropertyDescriptorObjectFlags>::store(this, value)
    }
}

impl Store<PrototypeInfoFlags> for SmiBitFieldMember<PrototypeInfoFlags> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, value: PrototypeInfoFlags) {
        SmiBitFieldMember::<PrototypeInfoFlags>::store(this, value)
    }
}

impl Store<StackFrameInfoFlags> for SmiBitFieldMember<StackFrameInfoFlags> {
    #[inline(always)]
    unsafe fn store(this: *mut Self, value: StackFrameInfoFlags) {
        SmiBitFieldMember::<StackFrameInfoFlags>::store(this, value)
    }
}

impl SmiBitFieldMember<DebugInfoFlags> {
    #[inline]
    pub unsafe fn relaxed_store(this: *mut Self, value: DebugInfoFlags) {
        <TaggedMember<Smi>>::relaxed_store_no_write_barrier_smi(
            this as *mut TaggedMember<Smi>,
            Smi::from31_bit_pattern(value.base.value() as i32),
        );
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, CompressionScheme: Copy> TaggedField<T, FIELD_OFFSET, CompressionScheme> {
    #[inline]
    pub unsafe fn address_2<const N: usize>(host: TaggedHeapObject, offset: i32) -> usize {
        host.address().wrapping_add(N).wrapping_add(offset as usize)
    }

    #[inline]
    pub unsafe fn location_2<const N: usize>(host: TaggedHeapObject, offset: i32) -> *mut u32 {
        Self::address_2::<N>(host, offset) as *mut u32
    }

    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize
    where
        CompressionScheme: DecompressTagged,
    {
        <CompressionScheme as DecompressTagged>::decompress_tagged(tagged_value)
    }

    #[inline]
    pub unsafe fn full_to_tagged(value: usize) -> u32
    where
        CompressionScheme: CompressObject,
    {
        <CompressionScheme as CompressObject>::compress_object(value)
    }

    #[inline]
    pub unsafe fn load<U: Copy, const N: usize>(host: TaggedHeapObject, offset: i32) -> U
    where
        U: New<usize>,
        CompressionScheme: DecompressTagged,
    {
        let value = *Self::location_2::<N>(host, offset);
        <U as New<usize>>::new(Self::tagged_to_full(value))
    }
}

impl<T: Copy, U: Copy> TaggedField<T, 0, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn address(host: TaggedHeapObject, offset: i32) -> usize { host.address().wrapping_add(offset as usize) }

    #[inline]
    pub unsafe fn location(host: TaggedHeapObject, offset: i32) -> *mut u32 { Self::address(host, offset) as *mut u32 }

    #[inline]
    pub unsafe fn load_2<V: Copy>(host: TaggedHeapObject, offset: i32) -> V
    where
        V: New<usize>,
        V8HeapCompressionSchemeImpl<U>: DecompressTagged,
    {
        let value = *Self::location(host, offset);
        <V as New<usize>>::new(Self::tagged_to_full(value))
    }

    #[inline]
    pub unsafe fn store_i32<V: Copy>(host: TaggedHeapObject, offset: i32, value: V)
    where
        Self: RelaxedStore_2<V>,
    {
        <Self as RelaxedStore_2<V>>::relaxed_store(host, offset, value);
    }
}

impl<T: Copy, const FIELD_OFFSET: i32> TaggedField<T, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn store<const N: usize>(host: TaggedHeapObject, value: Tagged<T>) {
        Self::relaxed_store::<N>(host, value);
    }
}

impl<const FIELD_OFFSET: i32> TaggedField<Object, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn store_object<const N: usize>(host: TaggedHeapObject, value: TaggedObject) {
        Self::relaxed_store_object::<N>(host, value);
    }
}

impl TaggedFieldInstructionStream {
    #[inline]
    pub unsafe fn relaxed_load_instruction_stream(host: TaggedHeapObject, offset: i32) -> Tagged<InstructionStream> {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(Self::location_2::<20>(host, offset)) as i32;
        <Tagged<InstructionStream>>::with_ptr(Self::tagged_to_full(value as u32))
    }
}

impl<T: Copy> TaggedField<T> {
    #[inline]
    pub unsafe fn relaxed_load<U: Copy>(host: TaggedHeapObject, offset: i32) -> U
    where
        U: New<usize>,
    {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(Self::location(host, offset)) as i32;
        <U as New<usize>>::new(Self::tagged_to_full(value as u32))
    }
}

impl TaggedField<MapWord> {
    /// Note: Use these *_Map_Word methods only when loading a MapWord from a
    /// MapField.
    #[inline]
    pub unsafe fn relaxed_load_map_word(host: TaggedHeapObject) -> MapWord {
        let value = AsAtomicImpl::<i32>::relaxed_load_u32(Self::location(host, 0)) as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn relaxed_store_map_word(host: TaggedHeapObject, value: MapWord) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(value.ptr()),
        );
    }

    #[inline]
    pub unsafe fn acquire_load_no_unpack(host: TaggedHeapObject, offset: i32) -> MapWord {
        let value =
            AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(Self::location(host, offset))
                as i32;
        MapWord::new(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn release_store_map_word(host: TaggedHeapObject, value: MapWord) {
        let ptr = value.ptr();
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(ptr),
        );
    }

    #[inline]
    pub unsafe fn relaxed_compare_and_swap(host: TaggedHeapObject, old: MapWord, value: MapWord) -> u32 {
        let old_value = Self::full_to_tagged(old.ptr());
        let new_value = Self::full_to_tagged(value.ptr());
        let result =
            AsAtomicImpl::<i32>::relaxed_compare_and_swap::<u32>(Self::location(host, 0), old_value, new_value);
        result
    }
}

impl TaggedField<Map> {
    #[inline]
    pub unsafe fn relaxed_store_map_word(host: TaggedHeapObject, value: Tagged<Map>) {
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, 0),
            Self::full_to_tagged(value.base.base.ptr()),
        );
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, U: Copy> TaggedField<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>> {
    #[inline]
    pub unsafe fn relaxed_store<const N: usize>(host: TaggedHeapObject, value: Tagged<T>) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

pub trait RelaxedStore<T, const N: usize>: Sized {
    unsafe fn relaxed_store(host: TaggedHeapObject, value: T);
}

impl<const FIELD_OFFSET: i32, T: Copy> TaggedField<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn relaxed_store_object<const N: usize>(host: TaggedHeapObject, value: TaggedObject) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<const FIELD_OFFSET: i32> TaggedField<Smi, FIELD_OFFSET> {
    #[inline]
    pub unsafe fn relaxed_store_smi<const N: usize>(host: TaggedHeapObject, value: TaggedSmi) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<N>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<T: Copy, const FIELD_OFFSET: i32, U: Copy, const N: usize> RelaxedStore<Tagged<T>, N>
    for TaggedField<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>>
{
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, value: Tagged<T>) {
        TaggedField::<T, FIELD_OFFSET, V8HeapCompressionSchemeImpl<U>>::relaxed_store::<N>(host, value)
    }
}

impl<const FIELD_OFFSET: i32, T: Copy, const N: usize> RelaxedStore<TaggedObject, N>
    for TaggedField<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>>
{
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, value: TaggedObject) {
        TaggedField::<Object, FIELD_OFFSET, V8HeapCompressionSchemeImpl<T>>::relaxed_store_object::<N>(host, value)
    }
}

impl<T: Copy> TaggedField<Object, 0, V8HeapCompressionSchemeImpl<T>> {
    #[inline]
    pub unsafe fn relaxed_store_i32(host: TaggedHeapObject, offset: i32, value: TaggedObject) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, offset),
            Self::full_to_tagged(ptr),
        );
    }
}

pub trait RelaxedStore_2<T>: Sized {
    unsafe fn relaxed_store(host: TaggedHeapObject, offset: i32, value: T);
}

impl TaggedFieldTrustedObject {
    #[inline]
    pub unsafe fn relaxed_store_i32_trusted_object(host: TaggedHeapObject, offset: i32, value: Tagged<TrustedObject>) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::relaxed_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location(host, offset),
            Self::full_to_tagged(ptr),
        );
    }
}

impl<T: Copy> RelaxedStore_2<TaggedObject> for TaggedField<Object, 0, V8HeapCompressionSchemeImpl<T>> {
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, offset: i32, value: TaggedObject) {
        TaggedField::<Object, 0, V8HeapCompressionSchemeImpl<T>>::relaxed_store_i32(host, offset, value)
    }
}

impl RelaxedStore_2<Tagged<TrustedObject>> for TaggedFieldTrustedObject {
    #[inline(always)]
    unsafe fn relaxed_store(host: TaggedHeapObject, offset: i32, value: Tagged<TrustedObject>) {
        TaggedFieldTrustedObject::relaxed_store_i32_trusted_object(host, offset, value)
    }
}

impl TaggedField<Object> {
    #[inline]
    pub unsafe fn acquire_load(host: TaggedHeapObject, offset: i32) -> TaggedObject {
        let value =
            AsAtomicImpl::<i32>::acquire_load::<u32, AsAtomicImplCastHelper<i32, u32>>(Self::location(host, offset))
                as i32;
        TaggedObject::with_o(Self::tagged_to_full(value as u32))
    }

    #[inline]
    pub unsafe fn seq_cst_load(host: TaggedHeapObject, offset: i32) -> TaggedObject {
        let value = AsAtomicImpl::<i32>::seq_cst_load(Self::location(host, offset)) as i32;
        TaggedObject::with_o(Self::tagged_to_full(value as u32))
    }
}

impl TaggedFieldCode {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: Tagged<Code>) {
        let ptr = value.base.base.ptr();
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<4>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl TaggedFieldObject20 {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: TaggedObject) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<20>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl TaggedField<Smi, 4> {
    #[inline]
    pub unsafe fn release_store(host: TaggedHeapObject, value: TaggedSmi) {
        let ptr = value.base.ptr();
        AsAtomicImpl::<i32>::release_store::<u32, AsAtomicImplCastHelper<i32, u32>>(
            Self::location_2::<4>(host, 0),
            Self::full_to_tagged(ptr),
        );
    }
}

impl JSDispatchHandleMember {
    #[inline]
    pub unsafe fn relaxed_load(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(AtomicBasePerThreadSynchState::load(
            &raw const (*this).storage.base.base,
            MEMORY_ORDER_RELAXED,
        ))
    }

    #[inline]
    pub unsafe fn acquire_load(this: *const Self) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(AtomicBasePerThreadSynchState::load(
            &raw const (*this).storage.base.base,
            MEMORY_ORDER_ACQUIRE,
        ))
    }

    /// Resets the handle to NULL_JS_DISPATCH_HANDLE. No write barrier (matches the
    /// semantics of clearing a dispatch handle on a dying object).
    #[inline]
    pub unsafe fn relaxed_clear(this: *mut Self) {
        AtomicBasePerThreadSynchState::store(&raw mut (*this).storage.base.base, 0, MEMORY_ORDER_RELAXED);
    }

    /// Stores a new handle and emits the JSDispatchHandle write barrier.
    #[inline]
    pub unsafe fn release_store(
        this: *mut Self,
        host: *mut HeapObject,
        mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        mode: WriteBarrierMode,
    ) {
        AtomicBasePerThreadSynchState::store(
            &raw mut (*this).storage.base.base,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::value(&raw mut handle),
            MEMORY_ORDER_RELEASE,
        );
        heap_write_barrier::WriteBarrier::for_js_dispatch_handle_ptr(host, handle, mode);
    }
}
