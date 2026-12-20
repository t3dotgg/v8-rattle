// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2016 the V8 project authors. All rights reserved.  Use of
// this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-objects-inl.h, src/wasm/wasm-objects.cc, src/wasm/wasm-objects.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, PlatformSmiTagging, kHeapObjectTag, kNullAddress};
use crate::include::v8_maybe::Nothing_ShouldThrow;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__algorithm::min::min_usize;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, atomic_u32, atomic_usize};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, op_eq_BackingStore, shared_ptr_NativeModule, shared_ptr_WasmWrapperHandle,
};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string_view::string_view;
use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32};
use crate::src::base::bit_field::{BitField_Promise_1_1, BitField_Suspend_0_1};
use crate::src::base::bounds::{IsInBounds_u32, IsInBounds_usize};
use crate::src::base::logging::{
    CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, CmpNEImpl_usize_usize,
    FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage,
};
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::base::memory::{
    Memory_f32, Memory_i16, Memory_i32, Memory_i8, Memory_u16, ReadUnalignedValue_Simd128, ReadUnalignedValue_f32,
    ReadUnalignedValue_f64, ReadUnalignedValue_i16, ReadUnalignedValue_i32, ReadUnalignedValue_i8,
    ReadUnalignedValue_isize, ReadUnalignedValue_u16, WriteUnalignedValue_f32, WriteUnalignedValue_f64,
    WriteUnalignedValue_i32, WriteUnalignedValue_isize,
};
use crate::src::base::strong_alias::{
    HasGuardRegions, ResizableFlag, SafeHeapObjectSize, SharedFlag, op_eq_ResizableFlag_ref,
};
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::{Vector_const_u8, Vector_i8};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::signature::{FunctionSig, Signature_CanonicalValueType};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, PtrComprCageBase, WasmCodePointer, allocation_type, kAdapt,
    kDontThrow, kDoubleSize, kMaxInt, kObjectAlignmentBits, kPointerAlignmentMask, kReleaseStore, kSystemPointerSize,
    kTaggedAligned, kTaggedSize, kUInt32Size, kUInt8Size, new_js_object_type, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::{
    ReadMaybeUnalignedValue_atomic_u32_ptr, WriteMaybeUnalignedValue_atomic_u32_ptr, WriteMaybeUnalignedValue_u8,
    WriteMaybeUnalignedValue_u8_ptr, WriteMaybeUnalignedValue_usize,
};
use crate::src::copies::base::logging::{
    CmpEQImpl_SharedFlag_ref_SharedFlag_ref, CmpEQImpl_u32_i32, CmpEQImpl_u32_u32, CmpLEImpl_u32_u32,
    CmpLTImpl_u32_u32, CmpLTImpl_u32_usize,
};
use crate::src::copies::base::macros::{RoundDown_u32, RoundUp_i32};
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__algorithm::any_of::any_of_b349;
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_MessageTemplate, optional_ResizableFlag,
    optional_shared_ptr_WasmWrapperHandle,
};
use crate::src::copies::lib::__utility::pair::{get_0_760f, get_1_fe2c};
use crate::src::copies::lib::__vector::vector::{vector_WasmDataSegment, vector_WasmFunction, vector_WasmMemory};
use crate::src::copies::lib::array::{array_const_i8_ptr_13, array_const_i8_ptr_8, array_u16_13, array_u16_8};
use crate::src::copies::lib::unordered_map::{
    __hash_map_iterator_cde8, op_eq___hash_map_const_iterator_38d2_ref, unordered_map_i32_shared_ptr_WasmWrapperHandle,
};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_ByteArray, DirectHandle_Code, DirectHandle_Context,
    DirectHandle_CppGCManagedBase, DirectHandle_CppGCManaged_BackingStore, DirectHandle_FixedArray,
    DirectHandle_FixedUInt32Array, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSArrayBuffer,
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSReceiver,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_ProtectedFixedArray, DirectHandle_ProtectedWeakFixedArray, DirectHandle_Script, DirectHandle_String_,
    DirectHandle_Symbol, DirectHandle_TrustedObject, DirectHandle_Union_ByteArray_FixedArray, DirectHandle_WasmArray,
    DirectHandle_WasmCapiFunction, DirectHandle_WasmCapiFunctionData, DirectHandle_WasmCustomMap,
    DirectHandle_WasmCustomMapWrapper, DirectHandle_WasmDispatchTable, DirectHandle_WasmExceptionPackage,
    DirectHandle_WasmExceptionTag, DirectHandle_WasmExportedFunction, DirectHandle_WasmExportedFunctionData,
    DirectHandle_WasmFuncRef, DirectHandle_WasmInternalFunction, DirectHandle_WasmMemoryObject,
    DirectHandle_WasmModuleObject, DirectHandle_WasmStruct, DirectHandle_WasmSuspendingObject,
    DirectHandle_WasmTableObject, DirectHandle_WasmTagObject, DirectHandle_WasmTrustedInstanceData,
    DirectHandle_WeakArrayList, DirectHandle_c100, direct_handle_Code, direct_handle_FixedArray,
    direct_handle_JSFunction, direct_handle_JSReceiver, direct_handle_Map, direct_handle_Object,
    direct_handle_ReadOnly_Null, direct_handle_Smi, direct_handle_TrustedObject,
    direct_handle_Union_JSArrayBuffer_Undefined, direct_handle_WasmCustomMap,
    direct_handle_WasmFuncRef_Tagged_WasmFuncRef, direct_handle_WasmInstanceObject, direct_handle_WasmTableObject,
    handle_JSArrayBuffer,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSArrayBuffer, MaybeDirectHandle_Map, MaybeDirectHandle_Object,
    MaybeDirectHandle_String_, MaybeDirectHandle_Union_ByteArray_FixedArray, MaybeDirectHandle_WasmGlobalObject,
    MaybeDirectHandle_WasmMemoryObject, MaybeDirectHandle_WasmTrustedInstanceData, MaybeObjectDirectHandle,
    kNullMaybeHandle,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{FastD2I, FastI2D, IsMinusZero};
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry, GrowMode, grow_mode, wasm_memory_flag};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_08a9, Cast_245a, Cast_45a6, Cast_5e8f, Cast_8497, Cast_8521, Cast_91e9, Cast_BigInt_5bbd,
    Cast_FixedArray_Object_Tagged, Cast_HeapNumber_Object_DirectHandle, Cast_HeapObject_Object_Tagged,
    Cast_JSArrayBuffer_f5ef, Cast_JSFunction_2be9, Cast_JSFunction_Object_Tagged, Cast_JSObject_79e8,
    Cast_JSReceiver_0816, Cast_JSReceiver_Object_Tagged, Cast_Map_Object_Tagged, Cast_NativeContext_ffa3,
    Cast_Smi_206b, Cast_Smi_Object_Tagged, Cast_String__Object_DirectHandle, Cast_Tuple2_Object_DirectHandle,
    Cast_WasmCapiFunction_4a35, Cast_WasmCapiFunction_55ed, Cast_WasmCapiFunction_Object_Tagged,
    Cast_WasmCustomMap_7917, Cast_WasmFuncRef_Object_DirectHandle, Cast_WasmFuncRef_Object_Tagged,
    Cast_WasmGlobalObject_7a96, Cast_WasmMemoryObject_Object_Tagged, Cast_WasmMemoryObject_bff3,
    Cast_WasmModuleObject_b091, Cast_WasmObject_Object_DirectHandle, Cast_WasmTableObject_20ca,
    Cast_WasmTableObject_Object_Tagged, Cast_WasmTagObject_03c3, Cast_ac58, Cast_c5d4, Cast_cabd, Cast_d9d1,
    CheckedCast_1ea2, CheckedCast_Smi_Object_Tagged, CheckedCast_WasmFuncRef_Object_Tagged,
    CheckedCast_WasmImportData_a3c9, CheckedCast_WasmInstanceObject_Object_Tagged, Is_WasmImportData_Object,
    TrustedCast_3233, TrustedCast_5447, TrustedCast_94da, TrustedCast_TrustedObject_2c66,
    TrustedCast_TrustedObject_369a, TrustedCast_TrustedObject_Object_Tagged, TrustedCast_WasmImportData_Object_Tagged,
    TrustedCast_WasmImportData_bf6c, TrustedCast_WasmImportData_c2ed, TrustedCast_e47e, TrustedCast_f4ab,
    TryCast_JSArrayBuffer_b885, TryCast_WasmImportData_f5a7, TryCast_d8c6,
    UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{
    FixedArray, TaggedArrayBase_0a70, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_a8fc, WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    FixedIntegerArrayBase_usize_TrustedByteArray, FixedUInt32Array, PrimitiveArrayBase_ByteArray_u8,
    TrustedFixedAddressArray,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsHeapNumber, IsJSFunction, IsJSReceiver_Tagged_HeapObject, IsString, IsTuple2,
    IsWasmArray, IsWasmCustomMap, IsWasmCustomMapWrapper, IsWasmFuncRef, IsWasmStruct, IsWasmTrustedInstanceData,
};
use crate::src::objects::instance_type::{
    InstanceType, WASM_ARRAY_TYPE, WASM_CONTINUATION_OBJECT_TYPE, WASM_CUSTOM_MAP_TYPE, WASM_CUSTOM_MAP_WRAPPER_TYPE,
    WASM_FUNC_REF_TYPE, WASM_STRUCT_TYPE,
};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{
    CppGCManagedBase, CppGCManaged_BackingStore, CppGCManaged_BackingStore_Ptr, CppGCManaged_NativeModule,
    CppGCManaged_NativeModule_Ptr, TrustedManaged_BackingStore, TrustedManaged_NativeModule,
    TrustedManaged_WasmDispatchTableData,
};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SharedObjectConditionalSafePublishGuard, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    kVariableSizeSentinel,
};
use crate::src::objects::oddball_predicates::{
    IsNull, IsNull_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject, IsWasmNull,
};
use crate::src::objects::pod_array::{PodArrayBase_WireBytesRef_TrustedByteArray, TrustedPodArray_WireBytesRef};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::{Struct, Tuple2};
use crate::src::objects::tagged::{
    MakeWeak_WasmTrustedInstanceData, Tagged_7ba8, Tagged_8a87, Tagged_8d14, Tagged_8d97, Tagged_ByteArray,
    Tagged_Cell, Tagged_Code, Tagged_CppGCManagedBase, Tagged_CppGCManaged_BackingStore,
    Tagged_CppGCManaged_NativeModule, Tagged_FixedArray, Tagged_FixedUInt32Array, Tagged_HeapObject,
    Tagged_JSArrayBuffer, Tagged_JSFunction, Tagged_JSObject, Tagged_JSObjectOrUndefined, Tagged_JSReceiver,
    Tagged_Map, Tagged_MaybeObject, Tagged_NativeContext, Tagged_Object, Tagged_ProtectedFixedArray,
    Tagged_ProtectedWeakFixedArray, Tagged_Script, Tagged_TrustedFixedAddressArray, Tagged_TrustedFixedArray,
    Tagged_TrustedManaged_NativeModule, Tagged_TrustedObject, Tagged_TrustedPodArray_WireBytesRef,
    Tagged_Union_ByteArray_FixedArray, Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_JSFunction_Undefined,
    Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Null_Weak_Map,
    Tagged_Union_Smi_TrustedObject, Tagged_Union_WasmCustomMapWrapper_Null, Tagged_WasmArray, Tagged_WasmCustomMap,
    Tagged_WasmDispatchTable, Tagged_WasmDispatchTableForImports, Tagged_WasmExportedFunctionData, Tagged_WasmFuncRef,
    Tagged_WasmImportData, Tagged_WasmInstanceObject, Tagged_WasmInternalFunction, Tagged_WasmMemoryObject,
    Tagged_WasmModuleObject, Tagged_WasmStackObject, Tagged_WasmStruct, Tagged_WasmSuspenderObject,
    Tagged_WasmTrustedInstanceData, Tagged_WeakArrayList,
};
use crate::src::objects::tagged_field::{
    TaggedField_ByteArray_92, TaggedField_FixedArray_100, TaggedField_FixedArray_112, TaggedField_FixedArray_116,
    TaggedField_FixedArray_120, TaggedField_FixedArray_124, TaggedField_FixedArray_16, TaggedField_FixedArray_76,
    TaggedField_FixedArray_88, TaggedField_FixedArray_96, TaggedField_FixedUInt32Array_20, TaggedField_Map_8,
    TaggedField_NativeContext_84, TaggedField_Object, TaggedField_Object_80, TaggedField_WasmInstanceObject_80,
    TaggedMember_1eb5, TaggedMember_2772, TaggedMember_2e87, TaggedMember_39a5, TaggedMember_Cell,
    TaggedMember_CppGCManagedBase, TaggedMember_CppGCManaged_BackingStore, TaggedMember_CppGCManaged_NativeModule,
    TaggedMember_FixedArray, TaggedMember_HeapObject, TaggedMember_JSObject, TaggedMember_JSObjectOrUndefined,
    TaggedMember_JSReceiver, TaggedMember_NativeContext, TaggedMember_Object, TaggedMember_Script, TaggedMember_Smi,
    TaggedMember_String_, TaggedMember_Union_ByteArray_FixedArray, TaggedMember_Union_JSArrayBuffer_Undefined,
    TaggedMember_Union_JSFunction_Undefined, TaggedMember_Union_JSPromise_Undefined,
    TaggedMember_Union_JSReceiver_Undefined, TaggedMember_Union_Null_Weak_Map,
    TaggedMember_Union_WasmCustomMapWrapper_Null, TaggedMember_WasmCustomMap, TaggedMember_WasmFuncRef,
    TaggedMember_WasmModuleObject, TaggedMember_WasmStackObject, TaggedMember_WeakArrayList, TaggedMember_c9c0,
    UnalignedValueMember_usize,
};
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::external_pointer::ExternalPointerMember_96_96;
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::src::sandbox::trusted_pointer::{
    CodePointerMember, TrustedPointerMember_WasmDispatchTable_5_5, TrustedPointerMember_WasmInternalFunction_3_3,
    TrustedPointerMember_WasmSuspenderObject_6_6, TrustedPointerMember_WasmTrustedInstanceData_4_4,
};
use crate::src::sandbox::trusted_pointer_tag::kWasmTrustedInstanceDataTrustedPointerTag;
use crate::src::strings::unicode::{UnicodeConfig, utf8_variant};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::function_compiler::{CanUseGenericJsToWasmWrapper, JSToWasmWrapperCompilationUnit};
use crate::src::wasm::module_instantiate::{
    ImportCallKind, InitializeElementSegment, PrecreateExternal, Promise, Suspend, import_call_kind, kNoPromise,
    kNoSuspend, kOnlyInternalFunction, kPrecreateExternal, kPromise,
};
use crate::src::wasm::stacks::StackMemory;
use crate::src::wasm::struct_types::{ArrayType, CanonicalStructType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, ModuleTypeIndex, TypeIndex, ValueType, generic_kind, kBottom,
    kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid, kWasmBottom, kWasmFuncRef,
    ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, kInvalidWasmCodePointer};
use crate::src::wasm::wasm_constants::{kAnonymousFuncIndex, kInt31MaxValue, kInt31MinValue, kWasmPageSize};
use crate::src::wasm::wasm_engine::{
    GetWasmEngine, GetWasmImportWrapperCache, WasmEngine, max_mem32_pages, max_mem64_pages, max_table_size,
};
use crate::src::wasm::wasm_export_wrapper_cache::WasmExportWrapperCache;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_limits::{max_mem32_bytes, max_mem64_bytes};
use crate::src::wasm::wasm_module::{
    AddressType, LazilyGeneratedNames, ModuleWireBytes, PrintSignature, TypeDefinition, WasmDataSegment, WasmFunction,
    WasmGlobal, WasmMemory, WasmModule, WasmTag, WireBytesRef, address_type, kTrapHandler,
};
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache_ImportWrapperCacheKey, WasmWrapperHandle};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use std::mem::offset_of;

impl WasmModuleObject {
    // WasmModuleObject
    #[inline]
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged_CppGCManaged_NativeModule {
        (*this).managed_native_module_.load()
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        this: *mut Self,
        value: Tagged_CppGCManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_NativeModule::store(
            &raw mut (*this).managed_native_module_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> Tagged_Script { (*this).script_.load() }

    #[inline]
    pub unsafe fn set_script(this: *mut Self, value: Tagged_Script, mode: WriteBarrierMode) {
        TaggedMember_Script::store(&raw mut (*this).script_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> CppGCManaged_NativeModule_Ptr {
        CppGCManaged_NativeModule::ptr(Self::managed_native_module(this).op_arrow())
    }
}

impl WasmMemoryObject {
    // WasmMemoryObject
    #[inline]
    pub unsafe fn array_buffer(this: *const Self) -> Tagged_Union_JSArrayBuffer_Undefined {
        (*this).array_buffer_.load()
    }

    #[inline]
    pub unsafe fn set_array_buffer(
        this: *mut Self,
        value: Tagged_Union_JSArrayBuffer_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_JSArrayBuffer_Undefined::store(
            &raw mut (*this).array_buffer_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_backing_store(this: *const Self) -> Tagged_CppGCManaged_BackingStore {
        (*this).managed_backing_store_.load()
    }

    #[inline]
    pub unsafe fn set_managed_backing_store(
        this: *mut Self,
        value: Tagged_CppGCManaged_BackingStore,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_BackingStore::store(
            &raw mut (*this).managed_backing_store_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn maximum_pages(this: *const Self) -> i32 { (*this).maximum_pages_.load().value() }

    #[inline]
    pub unsafe fn set_maximum_pages(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).maximum_pages_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn instances(this: *const Self) -> Tagged_WeakArrayList { (*this).instances_.load() }

    #[inline]
    pub unsafe fn set_instances(this: *mut Self, value: Tagged_WeakArrayList, mode: WriteBarrierMode) {
        TaggedMember_WeakArrayList::store(&raw mut (*this).instances_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn address_type(this: *const Self) -> AddressType { (*this).address_type_ }

    #[inline]
    pub unsafe fn set_address_type(this: *mut Self, value: AddressType) { (*this).address_type_ = value; }

    #[inline]
    pub unsafe fn backing_store(this: *const Self) -> CppGCManaged_BackingStore_Ptr {
        CppGCManaged_BackingStore::ptr(Self::managed_backing_store(this).op_arrow())
    }
}

impl WasmGlobalObject {
    // WasmGlobalObject
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> Tagged_Union_ByteArray_FixedArray { (*this).buffer_.load() }

    #[inline]
    pub unsafe fn set_buffer(this: *mut Self, value: Tagged_Union_ByteArray_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_Union_ByteArray_FixedArray::store(
            &raw mut (*this).buffer_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type_.load().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).raw_type_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset_.load().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).offset_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_mutable(this: *const Self) -> i32 { (*this).is_mutable_.load().value() }

    #[inline]
    pub unsafe fn set_is_mutable(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).is_mutable_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmTrustedInstanceData {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::load(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged_WasmTrustedInstanceData, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::store(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember_WasmTrustedInstanceData_4_4::is_empty(&raw const (*this).trusted_data_)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::clear(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
        );
    }

    #[inline]
    pub unsafe fn unsafe_type(this: *const Self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::FromRawBitField(Self::raw_type(this) as u32);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(type_.base.is_valid(), V8_Fatal, c"type.is_valid()");
        type_
    }

    #[inline]
    pub unsafe fn set_unsafe_type(this: *mut Self, value: ValueType) {
        Self::set_raw_type(this, value.base.raw_bit_field() as i32);
    }

    #[inline]
    pub unsafe fn GetI32(this: *const Self) -> i32 { ReadUnalignedValue_i32(Self::storage(this)) }

    #[inline]
    pub unsafe fn GetI64(this: *const Self) -> isize { ReadUnalignedValue_isize(Self::storage(this)) }

    #[inline]
    pub unsafe fn GetF32(this: *const Self) -> f32 { ReadUnalignedValue_f32(Self::storage(this)) }

    #[inline]
    pub unsafe fn GetF64(this: *const Self) -> f64 { ReadUnalignedValue_f64(Self::storage(this)) }

    #[inline]
    pub unsafe fn GetS128RawBytes(this: *const Self) -> *mut u8 { Self::storage(this) as *mut u8 }

    #[inline]
    pub unsafe fn GetRef(this: *const Self) -> DirectHandle_Object {
        direct_handle_Object(CompressedObjectSlot::new(Self::storage(this)).load(), Isolate::Current())
    }

    #[inline]
    pub unsafe fn SetI32(this: *mut Self, value: i32) { WriteUnalignedValue_i32(Self::storage(this), value); }

    #[inline]
    pub unsafe fn SetI64(this: *mut Self, value: isize) { WriteUnalignedValue_isize(Self::storage(this), value); }

    #[inline]
    pub unsafe fn SetF32(this: *mut Self, value: f32) { WriteUnalignedValue_f32(Self::storage(this), value); }

    #[inline]
    pub unsafe fn SetF64(this: *mut Self, value: f64) { WriteUnalignedValue_f64(Self::storage(this), value); }

    #[inline]
    pub unsafe fn SetRef(this: *mut Self, value: DirectHandle_Object) {
        let slot = CompressedMaybeObjectSlot::new(Self::storage(this));
        // Use relaxed store (like `FixedArray::set`) to avoid races with concurrent
        // marking.
        slot.Relaxed_Store(Tagged_MaybeObject::new_Object(value.op_deref()));
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            Self::buffer(this).base,
            slot,
            value.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn storage(this: *const Self) -> usize {
        HeapObject::ptr(Self::buffer(this).base.op_arrow()).wrapping_add(Self::offset(this) as usize)
    }
}

impl WasmTrustedInstanceData {
    #[inline]
    pub unsafe fn set_memory0_start(this: *mut Self, value: *mut u8) {
        WriteMaybeUnalignedValue_u8_ptr(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kMemory0StartOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_memory0_size_or_address(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue_usize(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kMemory0SizeOrAddressOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged_TrustedManaged_NativeModule {
        TrustedObject::ReadProtectedPointerField_TrustedManaged_NativeModule(
            &raw const (*this).base.base,
            Self::kProtectedManagedNativeModuleOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        this: *mut Self,
        value: Tagged_TrustedManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedManagedNativeModuleOffset as i32,
            Tagged_TrustedObject::new_TrustedManaged_NativeModule(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedManagedNativeModuleOffset as i32,
            ),
            Tagged_TrustedObject::new_TrustedManaged_NativeModule(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn imported_mutable_globals_buffers(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_16::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_buffers(
        this: *mut Self,
        value: Tagged_FixedArray,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_16::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kImportedMutableGlobalsBuffersOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn imported_mutable_globals_offsets(this: *const Self) -> Tagged_FixedUInt32Array {
        TaggedField_FixedUInt32Array_20::load(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_offsets(
        this: *mut Self,
        value: Tagged_FixedUInt32Array,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedUInt32Array_20::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedUInt32Array(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kImportedMutableGlobalsOffsetsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_jump_table_start(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue_usize(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kJumpTableStartOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_hook_on_function_call_address(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue_usize(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kHookOnFunctionCallAddressOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_tiering_budget_array(this: *mut Self, value: *mut atomic_u32) {
        WriteMaybeUnalignedValue_atomic_u32_ptr(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kTieringBudgetArrayOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn tiering_budget_array(this: *const Self) -> *mut atomic_u32 {
        ReadMaybeUnalignedValue_atomic_u32_ptr(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kTieringBudgetArrayOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
        )
    }

    #[inline]
    pub unsafe fn memory_bases_and_sizes(this: *const Self) -> Tagged_TrustedFixedAddressArray {
        TrustedObject::ReadProtectedPointerField_TrustedFixedAddressArray(
            &raw const (*this).base.base,
            Self::kProtectedMemoryBasesAndSizesOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_memory_bases_and_sizes(
        this: *mut Self,
        value: Tagged_TrustedFixedAddressArray,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedMemoryBasesAndSizesOffset as i32,
            Tagged_TrustedObject::new_TrustedFixedAddressArray(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedMemoryBasesAndSizesOffset as i32,
            ),
            Tagged_TrustedObject::new_TrustedFixedAddressArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_shared_memory_backing_stores(
        this: *mut Self,
        value: Tagged_ProtectedFixedArray,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedSharedMemoryBackingStoresOffset as i32,
            Tagged_TrustedObject::new_ProtectedFixedArray(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedSharedMemoryBackingStoresOffset as i32,
            ),
            Tagged_TrustedObject::new_ProtectedFixedArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn shared_memory_backing_stores(this: *const Self) -> Tagged_ProtectedFixedArray {
        TrustedObject::ReadProtectedPointerField_ProtectedFixedArray(
            &raw const (*this).base.base,
            Self::kProtectedSharedMemoryBackingStoresOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn data_segments(this: *const Self) -> Tagged_TrustedPodArray_WireBytesRef {
        TrustedObject::ReadProtectedPointerField_TrustedPodArray_WireBytesRef(
            &raw const (*this).base.base,
            Self::kProtectedDataSegmentsOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_data_segments(
        this: *mut Self,
        value: Tagged_TrustedPodArray_WireBytesRef,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDataSegmentsOffset as i32,
            Tagged_TrustedObject::new_TrustedPodArray_WireBytesRef(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDataSegmentsOffset as i32,
            ),
            Tagged_TrustedObject::new_TrustedPodArray_WireBytesRef(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn element_segments(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_76::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_element_segments(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_76::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kElementSegmentsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_break_on_entry(this: *mut Self, value: u8) {
        WriteMaybeUnalignedValue_u8(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kBreakOnEntryOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn has_instance_object(this: *const Self) -> bool {
        let value =
            TaggedField_Object_80::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0);
        !IsUndefined(value)
    }

    #[inline]
    pub unsafe fn instance_object(this: *const Self) -> Tagged_WasmInstanceObject {
        TaggedField_WasmInstanceObject_80::load(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_instance_object(this: *mut Self, value: Tagged_WasmInstanceObject, mode: WriteBarrierMode) {
        TaggedField_WasmInstanceObject_80::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_WasmInstanceObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kInstanceObjectOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged_NativeContext {
        TaggedField_NativeContext_84::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedField_NativeContext_84::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_NativeContext_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kNativeContextOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn memory_objects(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_88::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_memory_objects(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_88::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kMemoryObjectsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_untagged_globals_buffer(this: *mut Self, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        TaggedField_ByteArray_92::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_ByteArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kUntaggedGlobalsBufferOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn untagged_globals_buffer(this: *const Self) -> Tagged_ByteArray {
        TaggedField_ByteArray_92::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_tagged_globals_buffer(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_96::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kTaggedGlobalsBufferOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tagged_globals_buffer(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_96::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_tables(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_100::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kTablesOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tables(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_100::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn dispatch_table0(this: *const Self) -> Tagged_WasmDispatchTable {
        TrustedObject::ReadProtectedPointerField_WasmDispatchTable(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTable0Offset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table0(this: *mut Self, value: Tagged_WasmDispatchTable, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTable0Offset as i32,
            Tagged_TrustedObject::new_WasmDispatchTable(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTable0Offset as i32,
            ),
            Tagged_TrustedObject::new_WasmDispatchTable(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_tables(this: *const Self) -> Tagged_ProtectedFixedArray {
        TrustedObject::ReadProtectedPointerField_ProtectedFixedArray(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTablesOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_tables(this: *mut Self, value: Tagged_ProtectedFixedArray, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTablesOffset as i32,
            Tagged_TrustedObject::new_ProtectedFixedArray(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTablesOffset as i32,
            ),
            Tagged_TrustedObject::new_ProtectedFixedArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_table_for_imports(this: *const Self) -> Tagged_WasmDispatchTableForImports {
        TrustedObject::ReadProtectedPointerField_WasmDispatchTableForImports(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTableForImportsOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table_for_imports(
        this: *mut Self,
        value: Tagged_WasmDispatchTableForImports,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTableForImportsOffset as i32,
            Tagged_TrustedObject::new_WasmDispatchTableForImports(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTableForImportsOffset as i32,
            ),
            Tagged_TrustedObject::new_WasmDispatchTableForImports(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_tags_table(this: *const Self) -> bool {
        !TrustedObject::IsProtectedPointerFieldEmpty(
            &raw const (*this).base.base,
            Self::kProtectedTagsTableOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_tags_table(this: *mut Self, value: Tagged_TrustedFixedArray, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedTagsTableOffset as i32,
            Tagged_TrustedObject::new_TrustedFixedArray(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedTagsTableOffset as i32,
            ),
            Tagged_TrustedObject::new_TrustedFixedArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn tags_table(this: *const Self) -> Tagged_TrustedFixedArray {
        TrustedObject::ReadProtectedPointerField_TrustedFixedArray(
            &raw const (*this).base.base,
            Self::kProtectedTagsTableOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn func_refs(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_112::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_func_refs(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_112::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kFuncRefsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_object_maps(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_116::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_managed_object_maps(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_116::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kManagedObjectMapsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn feedback_vectors(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_120::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn set_feedback_vectors(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_120::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kFeedbackVectorsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_well_known_imports(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedField_FixedArray_124::store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_FixedArray_Tagged_HeapObject(
            Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).base,
            HeapObject::RawMaybeWeakField(
                &raw const (*Tagged_WasmTrustedInstanceData::new_WasmTrustedInstanceData_ptr(this).op_arrow())
                    .base
                    .base
                    .base,
                Self::kWellKnownImportsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn well_known_imports(this: *const Self) -> Tagged_FixedArray {
        TaggedField_FixedArray_124::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base), 0)
    }

    #[inline]
    pub unsafe fn memory_object(this: *const Self, memory_index: i32) -> Tagged_WasmMemoryObject {
        Cast_WasmMemoryObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                Self::memory_objects(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                memory_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn memory_base(this: *const Self, memory_index: u32) -> *mut u8 {
        let bases_and_sizes_length =
            *SafeHeapObjectSize::base_value_a903e(&mut FixedIntegerArrayBase_usize_TrustedByteArray::length(
                Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase_usize_TrustedByteArray,
            ));
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_u32_u32(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, V8_Fatal, c"bases_and_sizes_length % 2u == 0u");
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, V8_Fatal, c"memory_index < bases_and_sizes_length / 2u");
        FixedIntegerArrayBase_usize_TrustedByteArray::get(
            Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase_usize_TrustedByteArray,
            2u32.wrapping_mul(memory_index),
        ) as *mut u8
    }

    #[inline]
    pub unsafe fn memory_size(this: *const Self, memory_index: u32) -> usize {
        let bases_and_sizes_length =
            *SafeHeapObjectSize::base_value_a903e(&mut FixedIntegerArrayBase_usize_TrustedByteArray::length(
                Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase_usize_TrustedByteArray,
            ));
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpEQImpl_u32_u32(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, V8_Fatal, c"bases_and_sizes_length % 2u == 0u");
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, V8_Fatal, c"memory_index < bases_and_sizes_length / 2u");
        let size_or_address = FixedIntegerArrayBase_usize_TrustedByteArray::get(
            Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase_usize_TrustedByteArray,
            2u32.wrapping_mul(memory_index).wrapping_add(1),
        );
        if *SharedFlag::to_bool_ref(
            &raw const (*vector_WasmMemory::op_index_const(
                &raw const (*Self::module(this)).memories,
                memory_index as usize,
            ))
            .is_shared,
        ) {
            if size_or_address == kNullAddress {
                return 0;
            }
            return __atomic_base_usize_0::load(
                &raw const (*(size_or_address as *const atomic_usize)).base.base,
                memory_order_seq_cst,
            );
        }
        size_or_address
    }

    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule {
        TrustedManaged_NativeModule::unsafe_raw(Self::managed_native_module(this).op_arrow())
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> Tagged_WasmModuleObject {
        WasmInstanceObject::module_object(Self::instance_object(this).op_arrow())
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *const WasmModule { NativeModule::module(Self::native_module(this)) }

    #[inline]
    pub unsafe fn dispatch_table(this: *const Self, i: u32) -> Tagged_WasmDispatchTable {
        if i == 0 {
            return Self::dispatch_table0(this);
        }
        TrustedCast_3233(
            TaggedArrayBase_a8fc::get(Self::dispatch_tables(this).op_arrow() as *const TaggedArrayBase_a8fc, i),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl WasmInstanceObject {
    // WasmInstanceObject
    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmTrustedInstanceData {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::load(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged_WasmTrustedInstanceData, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::store(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn trusted_data_allow_unpublished(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> Tagged_WasmTrustedInstanceData {
        let obj = TrustedPointerSlot::Relaxed_Load_AllowUnpublished(
            &HeapObject::RawTrustedPointerField(
                &raw const (*this).base.base.base,
                offset_of!(Self, trusted_data_) as i32,
                TrustedPointerTagRange::new(kWasmTrustedInstanceDataTrustedPointerTag),
            ),
            isolate,
        );
        TrustedCast_94da(obj, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> Tagged_WasmModuleObject { (*this).module_object_.load() }

    #[inline]
    pub unsafe fn set_module_object(this: *mut Self, value: Tagged_WasmModuleObject, mode: WriteBarrierMode) {
        TaggedMember_WasmModuleObject::store(
            &raw mut (*this).module_object_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn exports_object(this: *const Self) -> Tagged_JSObject { (*this).exports_object_.load() }

    #[inline]
    pub unsafe fn set_exports_object(this: *mut Self, value: Tagged_JSObject, mode: WriteBarrierMode) {
        TaggedMember_JSObject::store(&raw mut (*this).exports_object_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl ImportedFunctionEntry {
    #[inline]
    pub unsafe fn new(importing_instance_data: DirectHandle_WasmTrustedInstanceData, index: i32) -> Self {
        Self { importing_instance_data_: importing_instance_data, index_: index }
    }
}

impl WasmDispatchTable {
    // TODO(jgruber): Spelled out (not PROTECTED_POINTER_ACCESSORS) because the
    // macro expands to CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...),
    // which is not valid on a V8_OBJECT / HeapObject holder. The macro
    // needs a Tagged<T>-wrapped self; spell the accessors out until the barrier
    // macro is updated.
    #[inline]
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged_7ba8 {
        TrustedObject::ReadProtectedPointerField_c1f7(
            &raw const (*this).base.base,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(this: *mut Self, value: Tagged_7ba8, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedOffheapDataOffset as i32,
            Tagged_TrustedObject::new_7147(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedOffheapDataOffset as i32,
            ),
            Tagged_TrustedObject::new_7147(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(this: *const Self) -> bool {
        !TrustedObject::IsProtectedPointerFieldEmpty(
            &raw const (*this).base.base,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn clear_protected_offheap_data(this: *mut Self) {
        TrustedObject::ClearProtectedPointerField(&raw mut (*this).base.base, Self::kProtectedOffheapDataOffset as i32);
    }
}

impl WasmDispatchTableForImports {
    // TODO(jgruber): See the WasmDispatchTable block above:
    // PROTECTED_POINTER_ACCESSORS expands to
    // CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...) which does not
    // work on a V8_OBJECT holder; spell the accessors out until the barrier
    // macro is updated.
    #[inline]
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged_7ba8 {
        TrustedObject::ReadProtectedPointerField_c1f7(
            this as *const TrustedObject,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(this: *mut Self, value: Tagged_7ba8, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            this as *mut TrustedObject,
            Self::kProtectedOffheapDataOffset as i32,
            Tagged_TrustedObject::new_7147(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(this as *const TrustedObject),
            TrustedObject::RawProtectedPointerField(
                this as *const TrustedObject,
                Self::kProtectedOffheapDataOffset as i32,
            ),
            Tagged_TrustedObject::new_7147(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_protected_offheap_data(this: *const Self) -> bool {
        !TrustedObject::IsProtectedPointerFieldEmpty(
            this as *const TrustedObject,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn offheap_data(this: *const Self) -> *mut WasmDispatchTableData {
        if !Self::has_protected_offheap_data(this) {
            return std::ptr::null_mut::<WasmDispatchTableData>();
        }
        TrustedManaged_WasmDispatchTableData::unsafe_raw(Self::protected_offheap_data(this).op_arrow())
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn offheap_data(this: *const Self) -> *mut WasmDispatchTableData {
        if !Self::has_protected_offheap_data(this) {
            return std::ptr::null_mut::<WasmDispatchTableData>();
        }
        TrustedManaged_WasmDispatchTableData::unsafe_raw(Self::protected_offheap_data(this).op_arrow())
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn protected_uses(this: *const Self) -> Tagged_ProtectedWeakFixedArray {
        TrustedObject::ReadProtectedPointerField_ProtectedWeakFixedArray(
            &raw const (*this).base.base,
            Self::kProtectedUsesOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_uses(this: *mut Self, value: Tagged_ProtectedWeakFixedArray, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedUsesOffset as i32,
            Tagged_TrustedObject::new_ProtectedWeakFixedArray(value),
        );
        WriteBarrier::ForProtectedPointer(
            Tagged_TrustedObject::new_TrustedObject_ptr(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(&raw const (*this).base.base, Self::kProtectedUsesOffset as i32),
            Tagged_TrustedObject::new_ProtectedWeakFixedArray(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn table_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::FromRawBitField(HeapObject::ReadField_u32(
            &raw const (*this).base.base.base,
            Self::kTableTypeOffset,
        ))
    }

    #[inline]
    pub unsafe fn set_table_type(this: *mut Self, type_: CanonicalValueType) {
        HeapObject::WriteField_u32(
            &raw const (*this).base.base.base,
            Self::kTableTypeOffset,
            type_.base.raw_bit_field(),
        );
    }

    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        Acquire_Load_i32(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kLengthOffset)
                .wrapping_sub(kHeapObjectTag as usize) as *const i32,
        )
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn length_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        Acquire_Load_i32(
            HeapObject::ptr(&raw const (*this).base.base)
                .wrapping_add(Self::kLengthOffset)
                .wrapping_sub(kHeapObjectTag as usize) as *const i32,
        )
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::ReadField_i32(&raw const (*this).base.base.base, Self::kLengthOffset)
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::ReadField_i32(&raw const (*this).base.base, Self::kLengthOffset)
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 {
        HeapObject::ReadField_i32(&raw const (*this).base.base.base, Self::kCapacityOffset)
    }

    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> Tagged_Object {
        let implicit_arg = Tagged_Object::new_TaggedImpl_1_usize(
            TrustedObject::ReadProtectedPointerField_TrustedObject(
                &raw const (*this).base.base,
                Self::OffsetOf(index).wrapping_add(Self::kImplicitArgBias as i32),
            )
            .base
            .base,
        );
        implicit_arg
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> Tagged_Object {
        let implicit_arg = Tagged_Object::new_TaggedImpl_1_usize(
            TrustedObject::ReadProtectedPointerField_TrustedObject(
                this as *const TrustedObject,
                Self::OffsetOf(index).wrapping_add(Self::kImplicitArgBias as i32),
            )
            .base
            .base,
        );
        implicit_arg
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn target(this: *const Self, index: i32) -> WasmCodePointer {
        if FlagValues::wasm_jitless.to_bool() {
            return kInvalidWasmCodePointer;
        }
        WasmCodePointer::new_u32(HeapObject::ReadField_u32(
            &raw const (*this).base.base.base,
            (Self::OffsetOf(index) as usize).wrapping_add(Self::kTargetBias),
        ))
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn target(this: *const Self, index: i32) -> WasmCodePointer {
        if FlagValues::wasm_jitless.to_bool() {
            return kInvalidWasmCodePointer;
        }
        WasmCodePointer::new_u32(HeapObject::ReadField_u32(
            &raw const (*this).base.base,
            (Self::OffsetOf(index) as usize).wrapping_add(Self::kTargetBias),
        ))
    }
}

impl WasmDispatchTable {
    #[inline]
    pub unsafe fn sig(this: *const Self, index: i32) -> CanonicalTypeIndex {
        CanonicalTypeIndex {
            base: TypeIndex {
                index: HeapObject::ReadField_u32(
                    &raw const (*this).base.base.base,
                    (Self::OffsetOf(index) as usize).wrapping_add(Self::kSigBias),
                ),
            },
        }
    }
}

impl WasmImportData {
    #[inline]
    pub unsafe fn importing_instance_data(this: *const Self) -> Tagged_WasmTrustedInstanceData {
        (*this).protected_importing_instance_data_.load()
    }

    #[inline]
    pub unsafe fn set_importing_instance_data(
        this: *mut Self,
        value: Tagged_WasmTrustedInstanceData,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_39a5::store(
            &raw mut (*this).protected_importing_instance_data_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_importing_instance_data(this: *const Self) -> bool {
        !(*this).protected_importing_instance_data_.load().base.is_null()
    }

    #[inline]
    pub unsafe fn clear_importing_instance_data(this: *mut Self) {
        TaggedMember_39a5::store(
            &raw mut (*this).protected_importing_instance_data_,
            &raw mut (*this).base.base,
            Tagged_WasmTrustedInstanceData::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged_NativeContext { (*this).native_context_.load() }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedMember_NativeContext::store(&raw mut (*this).native_context_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged_Union_JSReceiver_Undefined { (*this).callable_.load() }

    #[inline]
    pub unsafe fn set_callable(this: *mut Self, value: Tagged_Union_JSReceiver_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSReceiver_Undefined::store(
            &raw mut (*this).callable_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_wrapper_budget(this: *mut Self, value: Tagged_Cell, mode: WriteBarrierMode) {
        TaggedMember_Cell::store(&raw mut (*this).wrapper_budget_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember_usize::value(&raw const (*this).sig_) as *const CanonicalSig
    }

    #[inline]
    pub unsafe fn set_sig(this: *mut Self, value: *const CanonicalSig) {
        UnalignedValueMember_usize::set_value(&raw mut (*this).sig_, value as usize);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> u32 { (*this).bit_field_ }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: u32) { (*this).bit_field_ = value; }

    #[inline]
    pub unsafe fn suspend(this: *const Self) -> Suspend { BitField_Suspend_0_1::decode(Self::bit_field(this)) }

    #[inline]
    pub unsafe fn set_suspend(this: *mut Self, value: Suspend) {
        Self::set_bit_field(this, BitField_Suspend_0_1::update(Self::bit_field(this), value));
    }
}

impl WasmInternalFunction {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        isolate: *mut Isolate,
        implicit_arg: Tagged_8a87,
        function_index: i32,
        call_target: WasmCodePointer,
        sig: *const CanonicalSig,
    ) {
        ExposedTrustedObject::ctor(
            this as *mut ExposedTrustedObject,
            AllocationWitness::roots(witness).wasm_internal_function_map(),
        );
        TaggedMember_2772::ctor(&raw mut (*this).protected_implicit_arg_, witness, implicit_arg);
        TaggedMember_Union_JSFunction_Undefined::ctor_Undefined(
            &raw mut (*this).external_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Smi::ctor(&raw mut (*this).function_index_, Smi::FromInt(function_index));
        (*this).call_target_ = call_target;
        UnalignedValueMember_usize::ctor(&raw mut (*this).sig_, sig as usize);
        ExposedTrustedObject::InitAndPublish(this as *mut ExposedTrustedObject, isolate);
    }

    // {implicit_arg} will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self) -> Tagged_8a87 { (*this).protected_implicit_arg_.load() }

    #[inline]
    pub unsafe fn instance_data(this: *const Self) -> Tagged_WasmTrustedInstanceData {
        let arg = Tagged_TrustedObject::new_9dc0(Self::implicit_arg(this));
        if IsWasmTrustedInstanceData(arg.base) {
            return TrustedCast_5447(arg, SourceLocation::CurrentIfDebug());
        }
        WasmImportData::importing_instance_data(
            TrustedCast_WasmImportData_bf6c(arg, SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn external(this: *const Self) -> Tagged_Union_JSFunction_Undefined { (*this).external_.load() }

    #[inline]
    pub unsafe fn set_external(this: *mut Self, value: Tagged_Union_JSFunction_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSFunction_Undefined::store(
            &raw mut (*this).external_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index_.load().value() }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember_usize::value(&raw const (*this).sig_) as *const CanonicalSig
    }

    #[inline]
    pub unsafe fn call_target(this: *const Self) -> WasmCodePointer { (*this).call_target_ }
}

impl WasmFuncRef {
    // WasmFuncRef
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        internal: Tagged_WasmInternalFunction,
        rtt: Tagged_Map,
    ) {
        HeapObject::ctor_AllocationWitness_ref(this as *mut HeapObject, witness, rtt);
        TrustedPointerMember_WasmInternalFunction_3_3::ctor(&raw mut (*this).trusted_internal_, witness, internal);
    }

    #[inline]
    pub unsafe fn internal(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmInternalFunction {
        TrustedPointerMember_WasmInternalFunction_3_3::load(&raw const (*this).trusted_internal_, isolate)
    }
}

impl WasmFunctionData {
    // WasmFunctionData
    #[inline]
    pub unsafe fn internal(this: *const Self) -> Tagged_WasmInternalFunction { (*this).protected_internal_.load() }

    #[inline]
    pub unsafe fn set_internal(this: *mut Self, value: Tagged_WasmInternalFunction, mode: WriteBarrierMode) {
        TaggedMember_c9c0::store(&raw mut (*this).protected_internal_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> Tagged_WasmFuncRef { (*this).func_ref_.load() }

    #[inline]
    pub unsafe fn set_func_ref(this: *mut Self, value: Tagged_WasmFuncRef, mode: WriteBarrierMode) {
        TaggedMember_WasmFuncRef::store(&raw mut (*this).func_ref_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn js_promise_flags(this: *const Self) -> i32 { (*this).js_promise_flags_.load().value() }

    #[inline]
    pub unsafe fn set_js_promise_flags(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier(&raw mut (*this).js_promise_flags_, Smi::FromInt(value));
    }
}

impl WasmExportedFunctionData {
    // WasmExportedFunctionData
    #[inline]
    pub unsafe fn instance_data(this: *const Self) -> Tagged_WasmTrustedInstanceData {
        (*this).protected_instance_data_.load()
    }

    #[inline]
    pub unsafe fn set_instance_data(this: *mut Self, value: Tagged_WasmTrustedInstanceData, mode: WriteBarrierMode) {
        TaggedMember_39a5::store(
            &raw mut (*this).protected_instance_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_wrapper_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged_Code {
        CodePointerMember::load(&raw const (*this).c_wrapper_code_, isolate)
    }

    #[inline]
    pub unsafe fn set_c_wrapper_code(this: *mut Self, value: Tagged_Code, mode: WriteBarrierMode) {
        CodePointerMember::store(&raw mut (*this).c_wrapper_code_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index_.load().value() }

    #[inline]
    pub unsafe fn set_function_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier(&raw mut (*this).function_index_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn wrapper_budget(this: *const Self) -> Tagged_Cell { (*this).wrapper_budget_.load() }

    #[inline]
    pub unsafe fn set_wrapper_budget(this: *mut Self, value: Tagged_Cell, mode: WriteBarrierMode) {
        TaggedMember_Cell::store(&raw mut (*this).wrapper_budget_, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn packed_args_size(this: *const Self) -> i32 { (*this).packed_args_size_.load().value() }

    #[inline]
    pub unsafe fn set_packed_args_size(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier(&raw mut (*this).packed_args_size_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn is_promising(this: *const Self) -> bool {
        BitField_Promise_1_1::decode(WasmFunctionData::js_promise_flags(this as *const WasmFunctionData) as u32)
            == kPromise
    }
}

impl WasmCapiFunctionData {
    // WasmCapiFunctionData
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn embedder_data(this: *const Self) -> Tagged_CppGCManagedBase { (*this).embedder_data_.load() }

    #[inline]
    pub unsafe fn set_embedder_data(this: *mut Self, value: Tagged_CppGCManagedBase, mode: WriteBarrierMode) {
        TaggedMember_CppGCManagedBase::store(
            &raw mut (*this).embedder_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl WasmExternalFunction {
    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> Tagged_WasmFuncRef {
        WasmFunctionData::func_ref(
            SharedFunctionInfo::wasm_function_data(JSFunction::shared(this as *const JSFunction).op_arrow()).op_arrow(),
        )
    }
}

impl WasmTypeInfo {
    // WasmTypeInfo
    #[inline]
    pub unsafe fn canonical_type(this: *const Self) -> u32 { (*this).canonical_type_ }

    #[inline]
    pub unsafe fn set_canonical_type(this: *mut Self, value: u32) { (*this).canonical_type_ = value; }

    #[inline]
    pub unsafe fn canonical_element_type(this: *const Self) -> u32 { (*this).canonical_element_type_ }

    #[inline]
    pub unsafe fn set_canonical_element_type(this: *mut Self, value: u32) { (*this).canonical_element_type_ = value; }

    #[inline]
    pub unsafe fn supertypes_length(this: *const Self) -> i32 { (*this).supertypes_length_.load().value() }

    #[inline]
    pub unsafe fn set_supertypes_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).supertypes_length_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn supertypes_i32(this: *const Self, i: i32) -> Tagged_Object {
        (*(Self::supertypes_const(this) as *const TaggedMember_Object).offset(i as isize)).load()
    }

    #[inline]
    pub unsafe fn set_supertypes(this: *mut Self, i: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(
            (Self::supertypes(this) as *mut TaggedMember_Object).offset(i as isize),
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 { Self::SizeFor(Self::supertypes_length(this)) }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::FromRawBitField(Self::canonical_type(this))
    }

    #[inline]
    pub unsafe fn type_index(this: *const Self) -> CanonicalTypeIndex { Self::type_(this).ref_index() }

    #[inline]
    pub unsafe fn element_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::FromRawBitField(Self::canonical_element_type(this))
    }
}

impl WasmContinuationObject {
    #[inline]
    pub unsafe fn set_stack_obj(this: *mut Self, value: Tagged_WasmStackObject, mode: WriteBarrierMode) {
        TaggedMember_WasmStackObject::store(&raw mut (*this).stack_obj_, this as *mut HeapObject, value, mode);
    }
}

impl WasmTableObject {
    // WasmTableObject
    #[inline]
    pub unsafe fn entries(this: *const Self) -> Tagged_FixedArray { (*this).entries_.load() }

    #[inline]
    pub unsafe fn set_entries(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).entries_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn current_length(this: *const Self) -> i32 { (*this).current_length_.load().value() }

    #[inline]
    pub unsafe fn set_current_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).current_length_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn maximum_length(this: *const Self) -> Tagged_8d97 { (*this).maximum_length_.load() }

    #[inline]
    pub unsafe fn set_maximum_length(this: *mut Self, value: Tagged_8d97, mode: WriteBarrierMode) {
        TaggedMember_1eb5::store(&raw mut (*this).maximum_length_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type_.load().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).raw_type_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn address_type(this: *const Self) -> AddressType { (*this).address_type_ }

    #[inline]
    pub unsafe fn set_address_type(this: *mut Self, value: AddressType) { (*this).address_type_ = value; }

    #[inline]
    pub unsafe fn trusted_data(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmTrustedInstanceData {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::load(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged_WasmTrustedInstanceData, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::store(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember_WasmTrustedInstanceData_4_4::is_empty(&raw const (*this).trusted_data_)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::clear(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
        );
    }

    #[inline]
    pub unsafe fn trusted_dispatch_table(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmDispatchTable {
        TrustedPointerMember_WasmDispatchTable_5_5::load(&raw const (*this).trusted_dispatch_table_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_dispatch_table(this: *mut Self, value: Tagged_WasmDispatchTable, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmDispatchTable_5_5::store(
            &raw mut (*this).trusted_dispatch_table_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl WasmResumeData {
    // WasmResumeData
    #[inline]
    pub unsafe fn trusted_suspender(this: *const Self, isolate: IsolateForSandbox) -> Tagged_WasmSuspenderObject {
        TrustedPointerMember_WasmSuspenderObject_6_6::load(&raw const (*this).trusted_suspender_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_suspender(this: *mut Self, value: Tagged_WasmSuspenderObject, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmSuspenderObject_6_6::store(
            &raw mut (*this).trusted_suspender_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn on_resume(this: *const Self) -> i32 { (*this).on_resume_.load().value() }

    #[inline]
    pub unsafe fn set_on_resume(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).on_resume_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> Tagged_WasmSuspenderObject { (*this).parent_.load() }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, value: Tagged_WasmSuspenderObject, mode: WriteBarrierMode) {
        TaggedMember_2e87::store(&raw mut (*this).parent_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_parent(this: *const Self) -> bool { !(*this).parent_.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_parent(this: *mut Self) {
        TaggedMember_2e87::store(
            &raw mut (*this).parent_,
            &raw mut (*this).base.base.base,
            Tagged_WasmSuspenderObject::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged_Union_JSPromise_Undefined { (*this).promise_.load() }

    #[inline]
    pub unsafe fn set_promise(this: *mut Self, value: Tagged_Union_JSPromise_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSPromise_Undefined::store(
            &raw mut (*this).promise_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn resume(this: *const Self) -> Tagged_JSObjectOrUndefined { (*this).resume_.load() }

    #[inline]
    pub unsafe fn set_resume(this: *mut Self, value: Tagged_JSObjectOrUndefined, mode: WriteBarrierMode) {
        TaggedMember_JSObjectOrUndefined::store(&raw mut (*this).resume_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_reject(this: *mut Self, value: Tagged_JSObjectOrUndefined, mode: WriteBarrierMode) {
        TaggedMember_JSObjectOrUndefined::store(&raw mut (*this).reject_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl WasmTableObject {
    #[inline]
    pub unsafe fn type_(this: *mut Self, module: *const WasmModule) -> ValueType {
        let type_ = Self::unsafe_type(this);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !type_.base.has_index() || (!module.is_null() && WasmModule::has_type(module, type_.ref_index())),
            V8_Fatal,
            c"!type.has_index() || (module != nullptr && module->has_type(type.ref_index()))"
        );
        type_
    }

    #[inline]
    pub unsafe fn canonical_type(this: *mut Self, module: *const WasmModule) -> CanonicalValueType {
        let unsafe_ = Self::unsafe_type(this);
        if !unsafe_.base.has_index() {
            return CanonicalValueType { base: unsafe_.base };
        }
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !module.is_null() && WasmModule::has_type(module, unsafe_.ref_index()),
            V8_Fatal,
            c"module != nullptr && module->has_type(unsafe.ref_index())"
        );
        WasmModule::canonical_type(module, unsafe_)
    }

    #[inline]
    pub unsafe fn unsafe_type(this: *mut Self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::FromRawBitField(Self::raw_type(this) as u32);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(type_.base.is_valid() && type_.base.is_ref(), V8_Fatal, c"type.is_valid() && type.is_ref()");
        type_
    }

    #[inline]
    pub unsafe fn is_in_bounds(this: *mut Self, entry_index: u32) -> bool {
        entry_index < Self::current_length(this) as u32
    }

    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { Self::address_type(this) == address_type::kI64 }

    #[inline]
    pub unsafe fn maximum_length_u64(this: *const Self) -> optional_usize {
        let max = Self::maximum_length(this).base;
        if IsUndefined(max) {
            return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        }
        if Self::is_table64(this) {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(BigInt::AsUint64(
                Cast_BigInt_5bbd(Self::maximum_length(this), SourceLocation::CurrentIfDebug()).op_arrow(),
                std::ptr::null_mut::<bool>(),
            ));
        }
        let value = Object::NumberValue_Tagged_Object(max);
        optional_usize::new_f64_0(value)
    }
}

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn has_maximum_pages(this: *mut Self) -> bool { Self::maximum_pages(this) >= 0 }

    #[inline]
    pub unsafe fn is_memory64(this: *const Self) -> bool { Self::address_type(this) == address_type::kI64 }
}

impl WasmObject {
    // static
    #[inline]
    pub unsafe fn ReadValueAt(
        isolate: *mut Isolate,
        obj: DirectHandle_HeapObject,
        type_: CanonicalValueType,
        offset: u32,
    ) -> DirectHandle_Object {
        let field_address = HeapObject::GetFieldAddress(obj.op_arrow().op_arrow().op_arrow(), offset as i32);
        match type_.base.kind() {
            kI8 => {
                let value = *Memory_i8(field_address);
                return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                    Smi::FromInt(value as i32),
                    isolate,
                ));
            }
            kI16 => {
                let value = *Memory_i16(field_address);
                return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
                    Smi::FromInt(value as i32),
                    isolate,
                ));
            }
            kI32 => {
                let value = *Memory_i32(field_address);
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromInt_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    value,
                ));
            }
            kI64 => {
                let value = ReadUnalignedValue_isize(field_address);
                return DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
                    isolate,
                    value,
                    allocation_type::kYoung,
                ));
            }
            kF16 => {
                let value = *Memory_u16(field_address);
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    fp16_ieee_to_fp32_value(value) as f64,
                ));
            }
            kF32 => {
                let value = *Memory_f32(field_address);
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    value as f64,
                ));
            }
            kF64 => {
                let value = ReadUnalignedValue_f64(field_address);
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    value,
                ));
            }
            kS128 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            kRef | kRefNull => {
                let slot = CompressedObjectSlot::new(field_address);
                return direct_handle_Object(
                    slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr(isolate)),
                    isolate,
                );
            }
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl WasmStruct {
    // static
    #[inline]
    pub unsafe fn EncodeInstanceSizeInMap(instance_size: i32, map: Tagged_Map) {
        // WasmStructs can be bigger than the {map.instance_size_in_words} field
        // can describe; yet we have to store the instance size somewhere on the
        // map so that the GC can read it without relying on any other objects
        // still being around. To solve this problem, we store the instance size
        // in two other fields that are otherwise unused for WasmStructs.
        Map::SetWasmByte1(map.op_arrow(), (instance_size.wrapping_shr(kObjectAlignmentBits as u32) & 0xff) as u8);
        Map::SetWasmByte2(map.op_arrow(), instance_size.wrapping_shr((8 + kObjectAlignmentBits) as u32) as u8);
    }

    // static
    #[inline]
    pub unsafe fn DecodeInstanceSizeFromMap(map: Tagged_Map) -> i32 {
        (Map::WasmByte2(map.op_arrow()) as i32).wrapping_shl((8 + kObjectAlignmentBits) as u32)
            | (Map::WasmByte1(map.op_arrow()) as i32).wrapping_shl(kObjectAlignmentBits as u32)
    }

    #[inline]
    pub unsafe fn GcSafeSize(map: Tagged_Map) -> i32 { Self::DecodeInstanceSizeFromMap(map) }

    #[inline]
    pub unsafe fn RawFieldAddress(this: *mut Self, raw_offset: i32) -> usize {
        let offset: i32 = Self::kHeaderSize.wrapping_add(raw_offset);
        HeapObject::ptr(&raw const (*Tagged_WasmStruct::new_WasmStruct_ptr(this).op_arrow()).base.base.base)
            .wrapping_add(offset as usize)
            .wrapping_sub(kHeapObjectTag as usize)
    }

    // TODO(jkummerow): Stop shadowing {HeapObject::RawField} maybe?
    #[inline]
    pub unsafe fn RawField(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::RawFieldAddress(this, raw_offset))
    }

    #[inline]
    pub unsafe fn described_rtt(this: *const Self) -> Tagged_Map {
        let value = TaggedField_Map_8::load(Tagged_WasmStruct::new_WasmStruct_ptr(this).base, 0);
        value
    }

    #[inline]
    pub unsafe fn set_described_rtt(this: *mut Self, value: Tagged_Map, mode: WriteBarrierMode) {
        TaggedField_Map_8::store(Tagged_WasmStruct::new_WasmStruct_ptr(this).base, value);
        WriteBarrier::ForValue_Map_Tagged_HeapObject(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            HeapObject::RawMaybeWeakField(
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base).op_arrow(),
                Self::kHeaderSize,
            ),
            value,
            mode,
        );
    }
}

impl WasmCustomMap {
    #[inline]
    pub unsafe fn RawFieldAddress(this: *mut Self, raw_offset: i32) -> usize {
        let offset: i32 = Self::kHeaderSize.wrapping_add(raw_offset);
        HeapObject::ptr(&raw const (*Tagged_WasmCustomMap::new_WasmCustomMap_ptr(this).op_arrow()).base.base)
            .wrapping_add(offset as usize)
            .wrapping_sub(kHeapObjectTag as usize)
    }

    // TODO(jkummerow): Stop shadowing {HeapObject::RawField} maybe?
    #[inline]
    pub unsafe fn RawField(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::RawFieldAddress(this, raw_offset))
    }

    #[inline]
    pub unsafe fn js_wrapper(this: *const Self) -> Tagged_Union_WasmCustomMapWrapper_Null { (*this).js_wrapper_.load() }

    #[inline]
    pub unsafe fn set_js_wrapper(
        this: *mut Self,
        wrapper: Tagged_Union_WasmCustomMapWrapper_Null,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_WasmCustomMapWrapper_Null::store(
            &raw mut (*this).js_wrapper_,
            &raw mut (*this).base.base,
            wrapper,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_for_wrapper(this: *const Self) -> Tagged_NativeContext {
        (*this).native_context_for_wrapper_.load()
    }

    #[inline]
    pub unsafe fn set_native_context_for_wrapper(
        this: *mut Self,
        context: Tagged_NativeContext,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NativeContext::store(
            &raw mut (*this).native_context_for_wrapper_,
            &raw mut (*this).base.base,
            context,
            mode,
        );
    }
}

impl WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn wrapped(this: *const Self) -> Tagged_WasmCustomMap { (*this).wrapped_.load() }

    #[inline]
    pub unsafe fn set_wrapped(this: *mut Self, custom_map: Tagged_WasmCustomMap, mode: WriteBarrierMode) {
        TaggedMember_WasmCustomMap::store(&raw mut (*this).wrapped_, &raw mut (*this).base.base.base, custom_map, mode);
    }
}

impl WasmArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn GcSafeElementType(map: Tagged_Map) -> CanonicalValueType {
        let raw = Cast_HeapObject_Object_Tagged(
            Map::constructor_or_back_pointer(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject(raw);
        WasmTypeInfo::element_type(type_info.op_arrow())
    }

    #[inline]
    pub unsafe fn HeaderSize_Tagged_Map(map: Tagged_Map) -> i32 {
        Self::HeaderSize(SharedFlag::base_new_bool_ref_758fd(HeapLayout::InWritableSharedSpace(map.base)))
    }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> i32 {
        Self::HeaderSize(SharedFlag::base_new_bool_ref_758fd(HeapLayout::InWritableSharedSpace(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
        )))
    }

    #[inline]
    pub unsafe fn SizeFor(map: Tagged_Map, length: i32) -> i32 {
        let element_size = Self::DecodeElementSizeFromMap(map);
        Self::HeaderSize_Tagged_Map(map)
            .wrapping_add(RoundUp_i32(element_size.wrapping_mul(length), kTaggedSize as isize))
    }

    #[inline]
    pub unsafe fn SizeFor_i32(element_size: i32, length: i32, is_shared: SharedFlag) -> i32 {
        Self::HeaderSize(is_shared).wrapping_add(RoundUp_i32(element_size.wrapping_mul(length), kTaggedSize as isize))
    }

    #[inline]
    pub unsafe fn element_offset(this: *mut Self, index: u32) -> u32 {
        let element_size = Self::DecodeElementSizeFromMap(HeapObject::map(&raw const (*this).base.base.base));
        (Self::header_size(this) as u32).wrapping_add(index.wrapping_mul(element_size as u32))
    }

    #[inline]
    pub unsafe fn ElementAddress(this: *mut Self, index: u32) -> usize {
        HeapObject::ptr(&raw const (*this).base.base.base)
            .wrapping_add(Self::element_offset(this, index) as usize)
            .wrapping_sub(kHeapObjectTag as usize)
    }

    #[inline]
    pub unsafe fn ElementSlot(this: *mut Self, index: u32) -> CompressedObjectSlot {
        HeapObject::RawField(
            &raw const (*this).base.base.base,
            (Self::header_size(this) as u32).wrapping_add((kTaggedSize as u32).wrapping_mul(index)) as i32,
        )
    }

    // static
    #[inline]
    pub unsafe fn GetElement_Isolate_ptr(
        isolate: *mut Isolate,
        array: DirectHandle_WasmArray,
        index: u32,
    ) -> DirectHandle_Object {
        if index >= Self::length(array.op_arrow().op_arrow().op_arrow()) {
            return DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ));
        }
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(
                HeapObject::map(&raw const (*array.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
            )
            .op_arrow(),
        );
        WasmObject::ReadValueAt(
            isolate,
            DirectHandle_HeapObject::new_WasmArray(array),
            element_type,
            Self::element_offset(array.op_arrow().op_arrow().op_arrow(), index),
        )
    }

    // static
    #[inline]
    pub unsafe fn EncodeElementSizeInMap(element_size: i32, map: Tagged_Map) {
        Map::SetWasmByte1(map.op_arrow(), element_size as u8);
    }

    // static
    #[inline]
    pub unsafe fn DecodeElementSizeFromMap(map: Tagged_Map) -> i32 { Map::WasmByte1(map.op_arrow()) as i32 }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn stack(this: *const Self) -> *mut StackMemory {
        UnalignedValueMember_usize::value(&raw const (*this).stack_) as *mut StackMemory
    }

    #[inline]
    pub unsafe fn set_stack(this: *mut Self, value: *mut StackMemory) {
        UnalignedValueMember_usize::set_value(&raw mut (*this).stack_, value as usize);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObject_init_stack_C2440 {
    pub _empty: u8,
}

impl WasmStackObject {
    #[inline]
    pub unsafe fn init_stack(this: *mut Self, isolate: IsolateForSandbox, initial_value: *const StackMemory) {
        let the_value = initial_value as *const WasmStackObject_init_stack_C2440 as usize;
        HeapObject::InitExternalPointerField_96(
            this as *mut HeapObject,
            offset_of!(Self, stack_),
            isolate,
            the_value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl WasmTagObject {
    // WasmTagObject
    #[inline]
    pub unsafe fn tag(this: *const Self) -> Tagged_HeapObject { (*this).tag_.load() }

    #[inline]
    pub unsafe fn set_tag(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::store(&raw mut (*this).tag_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn canonical_type_index(this: *const Self) -> i32 { (*this).canonical_type_index_.load().value() }

    #[inline]
    pub unsafe fn set_canonical_type_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).canonical_type_index_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_trusted_data(this: *mut Self, value: Tagged_WasmTrustedInstanceData, mode: WriteBarrierMode) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::store(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember_WasmTrustedInstanceData_4_4::clear(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
        );
    }
}

impl WasmExceptionTag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, index: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).wasm_exception_tag_map());
        TaggedMember_Smi::ctor(&raw mut (*this).index_, Smi::FromInt(index));
    }
}

impl WasmSuspendingObject {
    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged_JSReceiver { (*this).callable_.load() }

    #[inline]
    pub unsafe fn set_callable(this: *mut Self, value: Tagged_JSReceiver, mode: WriteBarrierMode) {
        TaggedMember_JSReceiver::store(&raw mut (*this).callable_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::store(&raw mut (*this).signature_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_callback_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).callback_data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_cached_map(this: *mut Self, value: Tagged_Union_Null_Weak_Map, mode: WriteBarrierMode) {
        TaggedMember_Union_Null_Weak_Map::store(&raw mut (*this).cached_map_, this as *mut HeapObject, value, mode);
    }
}

// Utilities for handling "uses" lists. We reserve one slot for the
// used length, then store pairs of (instance, table_index).
pub const kReservedSlotOffset: i32 = 1;

pub unsafe fn SetUsedLength(uses: Tagged_ProtectedWeakFixedArray, length: i32) {
    // {set} includes a DCHECK for sufficient capacity.
    TaggedArrayBase_0a70::set_536f(uses.op_arrow() as *mut TaggedArrayBase_0a70, 0, Smi::FromInt(length));
}

pub unsafe fn GetUsedLength(uses: Tagged_ProtectedWeakFixedArray) -> i32 {
    if *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
        &raw const (*uses.op_arrow()).base.base,
    )) == 0
    {
        return 0;
    }
    Cast_Smi_206b(
        TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, 0),
        SourceLocation::CurrentIfDebug(),
    )
    .value()
}

pub unsafe fn SetEntry(
    uses: Tagged_ProtectedWeakFixedArray,
    slot_index: i32,
    user: Tagged_WasmTrustedInstanceData,
    table_index: i32,
) {
    TaggedArrayBase_0a70::set(
        uses.op_arrow() as *mut TaggedArrayBase_0a70,
        slot_index as u32,
        Tagged_8d14::new_Weak_WasmTrustedInstanceData(MakeWeak_WasmTrustedInstanceData(user)),
        TaggedArrayBase_0a70::kDefaultMode,
    );
    TaggedArrayBase_0a70::set_536f(
        uses.op_arrow() as *mut TaggedArrayBase_0a70,
        slot_index.wrapping_add(1) as u32,
        Smi::FromInt(table_index),
    );
}

// These are two separate functions because GCMole produces bogus warnings
// when we return a std::pair<A, B> and call it as `auto [a, b] = ...`.
pub unsafe fn GetInstance(uses: Tagged_ProtectedWeakFixedArray, slot_index: i32) -> Tagged_WasmTrustedInstanceData {
    TrustedCast_e47e(
        TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, slot_index as u32)
            .base
            .GetHeapObjectAssumeWeak(),
        SourceLocation::CurrentIfDebug(),
    )
}

pub unsafe fn GetTableIndex(uses: Tagged_ProtectedWeakFixedArray, slot_index: i32) -> i32 {
    Cast_Smi_206b(
        TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, slot_index.wrapping_add(1) as u32),
        SourceLocation::CurrentIfDebug(),
    )
    .value()
}

pub unsafe fn CopyEntry(
    dst: Tagged_ProtectedWeakFixedArray,
    dst_index: i32,
    src: Tagged_ProtectedWeakFixedArray,
    src_index: i32,
) {
    TaggedArrayBase_0a70::set(
        dst.op_arrow() as *mut TaggedArrayBase_0a70,
        dst_index as u32,
        TaggedArrayBase_0a70::get(src.op_arrow() as *const TaggedArrayBase_0a70, src_index as u32),
        TaggedArrayBase_0a70::kDefaultMode,
    );
    TaggedArrayBase_0a70::set(
        dst.op_arrow() as *mut TaggedArrayBase_0a70,
        dst_index.wrapping_add(1) as u32,
        TaggedArrayBase_0a70::get(src.op_arrow() as *const TaggedArrayBase_0a70, src_index.wrapping_add(1) as u32),
        TaggedArrayBase_0a70::kDefaultMode,
    );
}

// Allocates a Wasm JS wrapper object using `maybe_map` (e.g. a derived map
// when constructed via `new` in JS), or falls back to `default_constructor`'s
// initial map for internal allocations.
pub unsafe fn NewWasmJSObject(
    isolate: *mut Isolate,
    maybe_map: MaybeDirectHandle_Map,
    default_constructor: DirectHandle_JSFunction,
    allocation: AllocationType,
) -> DirectHandle_JSObject {
    let mut map = DirectHandle_Map::new();
    if !maybe_map.ToHandle_Map(&raw mut map) {
        map = direct_handle_Map(JSFunction::initial_map(default_constructor.op_arrow().op_arrow().op_arrow()), isolate);
    }
    DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
        Isolate::factory(isolate),
        map,
        allocation,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

impl WasmModuleObject {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        script: DirectHandle_Script,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmModuleObject {
        let module_object = Cast_WasmModuleObject_b091(
            NewWasmJSObject(
                isolate,
                maybe_map,
                DirectHandle_JSFunction::new_JSFunction(Isolate::wasm_module_constructor(isolate)),
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_managed_native_module(
            module_object.op_arrow().op_arrow().op_arrow(),
            Cast_245a(
                Script::wasm_managed_native_module(script.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_script(module_object.op_arrow().op_arrow().op_arrow(), script.op_deref(), UPDATE_WRITE_BARRIER);
        module_object
    }

    pub unsafe fn ExtractUtf8StringFromModuleBytes(
        isolate: *mut Isolate,
        wire_bytes: Vector_const_u8,
        ref_: WireBytesRef,
        internalize: InternalizeString,
        shared: SharedFlag,
    ) -> DirectHandle_String_ {
        let name_vec: Vector_const_u8 = wire_bytes.SubVector(ref_.offset() as usize, ref_.end_offset() as usize);
        let factory = Isolate::factory(isolate);
        DirectHandle_String_::new_String_(if internalize {
            Factory::InternalizeUtf8String(
                factory,
                string_view::new_i8_ptr_usize(name_vec.begin() as *const i8, name_vec.size()),
            )
        } else {
            Factory::NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
                factory,
                name_vec,
                UnicodeConfig::new_Utf8Variant_SharedFlag_SharedFlag(
                    utf8_variant::kLossyUtf8,
                    SharedFlag::base_new_bool_ref_758fd(false),
                    shared,
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked()
        })
    }

    pub unsafe fn GetModuleNameOrNull(
        isolate: *mut Isolate,
        module_object: DirectHandle_WasmModuleObject,
    ) -> MaybeDirectHandle_String_ {
        let mut native_module = Self::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        if !(*module).name.is_set() {
            return MaybeDirectHandle_String_::new();
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(Self::ExtractUtf8StringFromModuleBytes(
            isolate,
            NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
            (*module).name,
            kNoInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        ))
    }

    pub unsafe fn GetFunctionNameOrNull(
        isolate: *mut Isolate,
        module_object: DirectHandle_WasmModuleObject,
        func_index: u32,
    ) -> MaybeDirectHandle_String_ {
        let mut native_module = Self::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
        let name = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
                &raw mut native_module,
            ))),
            func_index,
        );
        if !name.is_set() {
            return MaybeDirectHandle_String_::new();
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(Self::ExtractUtf8StringFromModuleBytes(
            isolate,
            NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
            name,
            kNoInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        ))
    }

    pub unsafe fn GetRawFunctionName(this: *mut Self, func_index: i32) -> Vector_const_u8 {
        if func_index == kAnonymousFuncIndex {
            return Vector_const_u8::new_u8_ptr(std::ptr::null::<u8>(), 0);
        }
        let mut native_mod = Self::native_module(this);
        let _native_mod = rt::guard(&raw mut native_mod);
        let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_mod));
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(
            &raw mut native_mod,
        )));
        let name_ref = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            wire_bytes,
            func_index as u32,
        );
        let name = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, name_ref);
        Vector_const_u8::base_cast_const_i8_Vector_const_i8_189_3c959(name)
    }
}

pub unsafe fn UpdateDispatchTableMultiple(
    isolate: *mut Isolate,
    dispatch_table: DirectHandle_WasmDispatchTable,
    start_index: i32,
    count: i32,
    internal: DirectHandle_WasmInternalFunction,
) {
    let func_index = WasmInternalFunction::function_index(internal.op_arrow().op_arrow().op_arrow());
    if func_index >= 0 {
        let target_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            WasmInternalFunction::instance_data(internal.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let module = WasmTrustedInstanceData::module(target_instance_data.op_arrow().op_arrow().op_arrow());
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(func_index as u32, vector_WasmFunction::size(&raw const (*module).functions));
        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(module->functions.size())>>(module->functions.size())");
        let wasm_function: *const WasmFunction =
            vector_WasmFunction::data(&raw const (*module).functions).offset(func_index as isize);
        for i in 0..count {
            WasmTableObject::UpdateDispatchTable_WasmFunction_ptr(
                isolate,
                dispatch_table,
                start_index.wrapping_add(i),
                wasm_function,
                target_instance_data,
            );
        }
    } else {
        let capi_function = DirectHandle_WasmCapiFunction::new(
            Cast_WasmCapiFunction_55ed(
                WasmInternalFunction::external(internal.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        for i in 0..count {
            WasmTableObject::UpdateDispatchTable(isolate, dispatch_table, start_index.wrapping_add(i), capi_function);
        }
    }
}

impl WasmTableObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        trusted_data: DirectHandle_WasmTrustedInstanceData,
        type_: ValueType,
        canonical_type: CanonicalValueType,
        initial: u32,
        has_maximum: bool,
        maximum: usize,
        initial_value: DirectHandle_Object,
        address_type: AddressType,
        out_dispatch_table: *mut DirectHandle_WasmDispatchTable,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmTableObject {
        rt::check!(type_.base.is_ref(), V8_Fatal, c"type.is_ref()");
        let entries = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            initial,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        for i in 0..initial {
            TaggedArrayBase_FixedArray_Object::set(
                entries.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                initial_value.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let is_function_table: bool = canonical_type.IsFunctionType();
        let dispatch_table: DirectHandle_WasmDispatchTable = if is_function_table {
            Factory::NewWasmDispatchTable(Isolate::factory(isolate), initial as i32, canonical_type)
        } else {
            DirectHandle_WasmDispatchTable::new_WasmDispatchTable(Factory::empty_wasm_dispatch_table(Isolate::factory(
                isolate,
            )))
        };
        if is_function_table
            && initial > 0
            && !IsWasmNull(initial_value.op_deref())
            && IsWasmFuncRef(initial_value.op_deref())
        {
            let internal = DirectHandle_WasmInternalFunction::new(
                WasmFuncRef::internal(
                    Cast_WasmFuncRef_Object_Tagged(initial_value.op_deref(), SourceLocation::CurrentIfDebug())
                        .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            );
            // The entries array was filled with *initial_value above, so this loop
            // only has to do the dispatch-table half.
            UpdateDispatchTableMultiple(isolate, dispatch_table, 0, initial as i32, internal);
        }
        let mut max = DirectHandle_c100::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        if has_maximum {
            if address_type == address_type::kI32 {
                max = DirectHandle_c100::new_Number(FactoryBase_Factory::NewNumber_0(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    maximum as f64,
                ));
            } else {
                max = DirectHandle_c100::new_BigInt(BigInt::FromUint64_Isolate(
                    isolate,
                    maximum,
                    allocation_type::kYoung,
                ));
            }
        }
        let table_ctor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_table_constructor(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let table_obj = Cast_WasmTableObject_20ca(
            NewWasmJSObject(isolate, maybe_map, table_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                table_obj.op_arrow().op_arrow().op_arrow(),
                trusted_data.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(table_obj.op_arrow().op_arrow().op_arrow());
        }
        Self::set_entries(table_obj.op_arrow().op_arrow().op_arrow(), entries.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_current_length(table_obj.op_arrow().op_arrow().op_arrow(), initial as i32);
        Self::set_maximum_length(
            table_obj.op_arrow().op_arrow().op_arrow(),
            Tagged_8d97::new_98bb(max.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_type(table_obj.op_arrow().op_arrow().op_arrow(), type_.base.raw_bit_field() as i32);
        Self::set_address_type(table_obj.op_arrow().op_arrow().op_arrow(), address_type);
        Self::set_padding_for_address_type_0(table_obj.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_padding_for_address_type_1(table_obj.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_trusted_dispatch_table(
            table_obj.op_arrow().op_arrow().op_arrow(),
            dispatch_table.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        if !out_dispatch_table.is_null() {
            *out_dispatch_table = dispatch_table;
        }
        table_obj
    }

    pub unsafe fn Grow(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        mut dispatch_table: DirectHandle_WasmDispatchTable,
        count: u32,
        init_value: DirectHandle_Object,
    ) -> i32 {
        let old_size = Self::current_length(table.op_arrow().op_arrow().op_arrow()) as u32;
        if count == 0 {
            return old_size as i32;
        }
        // Check if growing by {count} is valid.
        let mut static_max_size = max_table_size() as usize;
        let max_size = *min_usize(
            &raw const static_max_size,
            &optional_usize::value_or_usize_ref(
                &mut Self::maximum_length_u64(table.op_arrow().op_arrow().op_arrow()),
                &raw mut static_max_size,
            ),
        ) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(old_size, max_size);
        rt::check!(_cmp, V8_Fatal, c"old_size <= max_size");
        if count > max_size.wrapping_sub(old_size) {
            return -1;
        }
        let new_size: u32 = old_size.wrapping_add(count);
        // Even with 2x over-allocation, there should not be an integer overflow.
        let old_capacity = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::entries(table.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        if new_size > old_capacity {
            let mut grow: u32 = new_size.wrapping_sub(old_capacity);
            // Grow at least by the old capacity, to implement exponential growing.
            grow = grow.max(old_capacity);
            // Never grow larger than the max size.
            grow = grow.min(max_size.wrapping_sub(old_capacity));
            let new_store = Factory::CopyFixedArrayAndGrow(
                Isolate::factory(isolate),
                direct_handle_FixedArray(Self::entries(table.op_arrow().op_arrow().op_arrow()), isolate),
                grow,
                allocation_type::kYoung,
            );
            Self::set_entries(table.op_arrow().op_arrow().op_arrow(), new_store.op_deref(), UPDATE_WRITE_BARRIER);
        }
        let has_dispatch_table: bool = !dispatch_table
            .is_identical_to_WasmDispatchTable(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp =
                CmpEQImpl_u32_i32(old_size, WasmDispatchTable::length(dispatch_table.op_arrow().op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"old_size == dispatch_table->length()");
            dispatch_table = WasmDispatchTable::Grow(isolate, dispatch_table, new_size);
            Self::set_trusted_dispatch_table(
                table.op_arrow().op_arrow().op_arrow(),
                dispatch_table.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Only update the current length after all allocations of sub-objects
        // (in particular: the new dispatch table) are done, so that heap verification
        // can assert that the dispatch table's length matches the table's length.
        Self::set_current_length(table.op_arrow().op_arrow().op_arrow(), new_size as i32);
        for entry in old_size..new_size {
            Self::Set(isolate, table, dispatch_table, entry, init_value);
        }
        old_size as i32
    }

    pub unsafe fn JSToWasmElement(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        entry: DirectHandle_Object,
        error_message: *mut *const i8,
    ) -> MaybeDirectHandle_Object {
        let module: *const WasmModule = if !Self::has_trusted_data(table.op_arrow().op_arrow().op_arrow()) {
            std::ptr::null::<WasmModule>()
        } else {
            WasmTrustedInstanceData::module(
                Self::trusted_data(table.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                    .op_arrow(),
            )
        };
        JSToWasmObject_WasmModule_ptr(
            isolate,
            module,
            entry,
            Self::type_(table.op_arrow().op_arrow().op_arrow(), module),
            error_message,
        )
    }

    pub unsafe fn SetFunctionTableEntry(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        dispatch_table: DirectHandle_WasmDispatchTable,
        entry_index: i32,
        entry: DirectHandle_Object,
    ) {
        if IsWasmNull(entry.op_deref()) {
            WasmDispatchTable::Clear(
                dispatch_table.op_arrow().op_arrow().op_arrow(),
                entry_index,
                WasmDispatchTable::kExistingEntry,
            );
            TaggedArrayBase_FixedArray_Object::set(
                Self::entries(table.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            return;
        }
        let internal = DirectHandle_WasmInternalFunction::new(
            WasmFuncRef::internal(
                CheckedCast_WasmFuncRef_Object_Tagged(entry.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        UpdateDispatchTableMultiple(isolate, dispatch_table, entry_index, 1, internal);
        TaggedArrayBase_FixedArray_Object::set(
            Self::entries(table.op_arrow().op_arrow().op_arrow()).op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            entry.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    // Note: This needs to be handlified because it can call {NewWasmImportData}.
    pub unsafe fn Set(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        dispatch_table: DirectHandle_WasmDispatchTable,
        index: u32,
        entry: DirectHandle_Object,
    ) {
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let has_dispatch_table: bool = !dispatch_table
            .is_identical_to_WasmDispatchTable(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            Self::SetFunctionTableEntry(isolate, table, dispatch_table, entry_index, entry);
        } else {
            TaggedArrayBase_FixedArray_Object::set(
                Self::entries(table.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
                entry.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
    }

    pub unsafe fn Get(isolate: *mut Isolate, table: DirectHandle_WasmTableObject, index: u32) -> DirectHandle_Object {
        let entries = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::entries(table.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let entry = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                entries.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
            ),
            isolate,
        );
        if IsWasmNull(entry.op_deref()) {
            return entry;
        }
        if IsWasmFuncRef(entry.op_deref()) {
            return entry;
        }
        if !IsTuple2(entry.op_deref()) {
            return entry;
        }
        // {entry} is a placeholder for lazy initialization.
        let tuple = Cast_Tuple2_Object_DirectHandle(entry, SourceLocation::CurrentIfDebug());
        let trusted_instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            WasmInstanceObject::trusted_data(
                CheckedCast_WasmInstanceObject_Object_Tagged(
                    Tuple2::value1(tuple.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let function_index: i32 = CheckedCast_Smi_Object_Tagged(
            Tuple2::value2(tuple.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .value();
        // Create a WasmInternalFunction and WasmFuncRef for the function if it does
        // not exist yet, and store it in the table.
        let func_ref = WasmTrustedInstanceData::GetOrCreateFuncRef(
            isolate,
            trusted_instance_data,
            function_index,
            kOnlyInternalFunction,
        );
        TaggedArrayBase_FixedArray_Object::set(
            entries.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(func_ref.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        DirectHandle_Object::new_WasmFuncRef(func_ref)
    }

    pub unsafe fn Fill(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        dispatch_table: DirectHandle_WasmDispatchTable,
        start: u32,
        entry: DirectHandle_Object,
        count: u32,
    ) {
        for i in 0..count {
            Self::Set(isolate, table, dispatch_table, start.wrapping_add(i), entry);
        }
    }
}

pub unsafe fn FunctionSigMatchesTable(sig_id: CanonicalTypeIndex, table_type: CanonicalValueType) -> bool {
    // When in-sandbox data is corrupted, we can't trust the statically
    // checked types; to prevent sandbox escapes, we have to verify actual
    // types before installing the dispatch table entry. There are three
    // alternative success conditions:
    // (1) Generic "funcref" tables can hold any function entry.
    if !table_type.base.has_index() {
        return table_type.base.generic_kind() == generic_kind::kFunc;
    }
    // (2) Most function types are expected to be final, so they can be compared
    //     cheaply by canonicalized index equality.
    let canonical_index: CanonicalTypeIndex = table_type.ref_index();
    if sig_id.op_eq(canonical_index) {
        return true;
    }
    // (3) In the remaining cases, perform the full subtype check.
    TypeCanonicalizer::IsCanonicalSubtype(WasmEngine::type_canonicalizer(GetWasmEngine()), sig_id, table_type)
}

impl WasmTableObject {
    // static
    pub unsafe fn UpdateDispatchTable_WasmFunction_ptr(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle_WasmDispatchTable,
        entry_index: i32,
        func: *const WasmFunction,
        target_instance_data: DirectHandle_WasmTrustedInstanceData,
    ) {
        let implicit_arg: DirectHandle_TrustedObject = if (*func).imported {
            direct_handle_TrustedObject(
                TrustedCast_TrustedObject_Object_Tagged(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            target_instance_data.op_arrow().op_arrow().op_arrow(),
                        )
                        .op_arrow(),
                        (*func).func_index as i32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else {
            DirectHandle_TrustedObject::new_WasmTrustedInstanceData(target_instance_data)
        };
        let target_module = WasmTrustedInstanceData::module(target_instance_data.op_arrow().op_arrow().op_arrow());
        let sig_id = WasmModule::canonical_sig_id(target_module, (*func).sig_index);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            FunctionSigMatchesTable(
                sig_id,
                WasmDispatchTable::table_type(dispatch_table.op_arrow().op_arrow().op_arrow())
            ),
            V8_Fatal,
            c"FunctionSigMatchesTable(sig_id, dispatch_table->table_type())"
        );
        let mut maybe_wrapper = rt::room!(optional_shared_ptr_WasmWrapperHandle);
        WasmDispatchTableForImports::MaybeGetWrapperHandle(
            &raw mut maybe_wrapper,
            WasmTrustedInstanceData::dispatch_table_for_imports(target_instance_data.op_arrow().op_arrow().op_arrow())
                .op_arrow(),
            (*func).func_index as i32,
        );
        let _maybe_wrapper = rt::guard(&raw mut maybe_wrapper);
        if optional_shared_ptr_WasmWrapperHandle::to_bool(&raw const maybe_wrapper) {
            WasmDispatchTable::SetForWrapper(
                dispatch_table.op_arrow().op_arrow().op_arrow(),
                entry_index,
                CheckedCast_WasmImportData_a3c9(implicit_arg.op_deref(), SourceLocation::CurrentIfDebug()),
                shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(
                    *optional_shared_ptr_WasmWrapperHandle::__Cr_op_deref_97e31(&raw mut maybe_wrapper),
                ),
                sig_id,
                WasmDispatchTable::kExistingEntry,
            );
        } else {
            WasmDispatchTable::SetForNonWrapper(
                dispatch_table.op_arrow().op_arrow().op_arrow(),
                entry_index,
                CheckedCast_1ea2(implicit_arg.op_deref(), SourceLocation::CurrentIfDebug()),
                WasmTrustedInstanceData::GetCallTarget(
                    target_instance_data.op_arrow().op_arrow().op_arrow(),
                    (*func).func_index,
                ),
                sig_id,
                WasmDispatchTable::kExistingEntry,
            );
        }
    }

    // static
    pub unsafe fn UpdateDispatchTable(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle_WasmDispatchTable,
        entry_index: i32,
        capi_function: DirectHandle_WasmCapiFunction,
    ) {
        let func_data = DirectHandle_WasmCapiFunctionData::new(
            SharedFunctionInfo::wasm_capi_function_data(
                JSFunction::shared(capi_function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
            ),
            isolate,
        );
        let sig = WasmInternalFunction::sig(
            WasmFunctionData::internal(func_data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData)
                .op_arrow(),
        );
        let cache = GetWasmImportWrapperCache();
        let kind: ImportCallKind = import_call_kind::kWasmToCapi;
        let param_count =
            Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32;
        let mut wrapper_handle = WasmWrapperCache_ImportWrapperCacheKey::GetCompiled(
            cache as *mut WasmWrapperCache_ImportWrapperCacheKey,
            isolate,
            ImportWrapperCacheKey::new(kind, sig, param_count, kNoSuspend),
        );
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let implicit_arg = TrustedCast_WasmImportData_c2ed(
            WasmInternalFunction::implicit_arg(
                WasmFunctionData::internal(func_data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData)
                    .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            FunctionSigMatchesTable(
                CanonicalSig::index(sig),
                WasmDispatchTable::table_type(dispatch_table.op_arrow().op_arrow().op_arrow())
            ),
            V8_Fatal,
            c"FunctionSigMatchesTable(sig->index(), dispatch_table->table_type())"
        );
        WasmDispatchTable::SetForWrapper(
            dispatch_table.op_arrow().op_arrow().op_arrow(),
            entry_index,
            implicit_arg,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
            CanonicalSig::index(sig),
            WasmDispatchTable::kExistingEntry,
        );
    }

    // static
    pub unsafe fn SetFunctionTablePlaceholder(
        isolate: *mut Isolate,
        table: DirectHandle_WasmTableObject,
        entry_index: i32,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        func_index: i32,
    ) {
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(trusted_instance_data.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"trusted_instance_data->has_instance_object()"
        );
        let tuple = Factory::NewTuple2(
            Isolate::factory(isolate),
            DirectHandle_Object::new_WasmInstanceObject(direct_handle_WasmInstanceObject(
                WasmTrustedInstanceData::instance_object(trusted_instance_data.op_arrow().op_arrow().op_arrow()),
                isolate,
            )),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(Smi::FromInt(func_index), isolate)),
            allocation_type::kOld,
        );
        TaggedArrayBase_FixedArray_Object::set(
            Self::entries(table.op_arrow().op_arrow().op_arrow()).op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(tuple.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl WasmSuspendingObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        callable: DirectHandle_JSReceiver,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmSuspendingObject {
        let suspending_ctor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_suspending_constructor(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
            ),
            isolate,
        );
        let suspending_obj = Cast_8497(
            NewWasmJSObject(isolate, maybe_map, suspending_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_callable(suspending_obj.op_arrow().op_arrow().op_arrow(), callable.op_deref(), UPDATE_WRITE_BARRIER);
        suspending_obj
    }
}

pub unsafe fn SetInstanceMemory(
    trusted_instance_data: Tagged_WasmTrustedInstanceData,
    mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
    memory_index: u32,
) {
    let _backing_store = rt::guard(&raw mut backing_store);
    let module = WasmTrustedInstanceData::module(trusted_instance_data.op_arrow());
    let memory: *const WasmMemory =
        vector_WasmMemory::op_index_const(&raw const (*module).memories, memory_index as usize);
    let use_trap_handler: bool = (*memory).bounds_checks == kTrapHandler;
    rt::check!(
        !op_eq_BackingStore(backing_store, std::ptr::null_mut::<rt::c_void>()),
        V8_Fatal,
        c"(backing_store) != nullptr"
    );
    rt::check!(BackingStore::is_wasm_memory(backing_store.op_arrow()), V8_Fatal, c"backing_store->is_wasm_memory()");
    rt::check!(
        !use_trap_handler || *HasGuardRegions::to_bool_ref(&BackingStore::has_guard_regions(backing_store.op_arrow())),
        V8_Fatal,
        c"use_trap_handler implies backing_store->has_guard_regions()"
    );
    // For Wasm memories, use the actual BackingStore's start and length.
    // This allows us to use this method even when {buffer} hasn't been
    // updated yet after a {memory.grow} instruction on another thread.
    let byte_length = BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed);
    let base_address = BackingStore::buffer_start(backing_store.op_arrow()) as *mut u8;
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpGEImpl_usize_usize(byte_length, (*memory).min_memory_size);
    rt::check!(_cmp, V8_Fatal, c"byte_length >= memory.min_memory_size");
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let p_1 = &raw const (*memory).is_shared;
    let a_2 = BackingStore::is_shared(backing_store.op_arrow());
    let _cmp: bool = CmpEQImpl_SharedFlag_ref_SharedFlag_ref(*p_1, a_2);
    rt::check!(_cmp, V8_Fatal, c"memory.is_shared == backing_store->is_shared()");
    // For shared memories, store the address of the atomic byte_length_ so that
    // JIT bounds checks and memory.size can observe dynamic growth atomically.
    let size_or_address: usize = if *SharedFlag::to_bool_ref(&raw const (*memory).is_shared) {
        BackingStore::byte_length_address(backing_store.op_arrow()) as usize
    } else {
        byte_length
    };
    WasmTrustedInstanceData::SetRawMemory(
        trusted_instance_data.op_arrow(),
        memory_index,
        base_address,
        size_or_address,
    );
}

impl WasmMemoryObject {
    pub unsafe fn New_MaybeDirectHandle_JSArrayBuffer(
        isolate: *mut Isolate,
        maybe_buffer: MaybeDirectHandle_JSArrayBuffer,
        mut backing_store: __Cr_shared_ptr_BackingStore_908c5,
        maximum: i32,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmMemoryObject {
        let _backing_store = rt::guard(&raw mut backing_store);
        // Note: On serialization, we set up a `WasmMemoryObject` without AB and
        // without backing store; they are created and linked later.
        let byte_size: usize = if backing_store.to_bool() {
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed)
        } else if !maybe_buffer.IsEmpty() {
            JSArrayBuffer::GetByteLength(maybe_buffer.ToHandleChecked().op_arrow().op_arrow().op_arrow())
        } else {
            0
        };
        let managed_backing_store =
            DirectHandle_CppGCManaged_BackingStore::new_CppGCManaged_BackingStore(CppGCManaged_BackingStore::Create(
                isolate,
                byte_size,
                __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(backing_store),
                allocation_type::kOld,
            ));
        let memory_ctor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_memory_constructor(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let memory_object = Cast_WasmMemoryObject_bff3(
            NewWasmJSObject(isolate, maybe_map, memory_ctor, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_array_buffer(
            memory_object.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_JSArrayBuffer_Undefined::new_ReadOnly_Undefined(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_backing_store(
            memory_object.op_arrow().op_arrow().op_arrow(),
            managed_backing_store.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_maximum_pages(memory_object.op_arrow().op_arrow().op_arrow(), maximum);
        Self::set_address_type(memory_object.op_arrow().op_arrow().op_arrow(), address_type);
        Self::set_padding_for_flags_0(memory_object.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_padding_for_flags_1(memory_object.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_instances(
            memory_object.op_arrow().op_arrow().op_arrow(),
            Tagged_WeakArrayList::new_ReadOnly_WeakArrayList(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_weak_array_list(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let mut buffer = DirectHandle_JSArrayBuffer::new();
        if maybe_buffer.ToHandle_JSArrayBuffer(&raw mut buffer) {
            Self::SetNewBuffer(isolate, memory_object, buffer);
        } else if backing_store.to_bool()
            && *SharedFlag::to_bool_ref(&BackingStore::is_shared(backing_store.op_arrow()))
        {
            GlobalBackingStoreRegistry::AddSharedWasmMemoryObject(
                isolate,
                __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(backing_store),
                memory_object,
            );
        }
        memory_object
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        initial: i32,
        maximum: i32,
        shared: SharedFlag,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle_Map,
    ) -> MaybeDirectHandle_WasmMemoryObject {
        let has_maximum: bool = maximum != Self::kNoMaximum;
        let engine_maximum: i32 =
            if address_type == address_type::kI64 { max_mem64_pages() as i32 } else { max_mem32_pages() as i32 };
        if initial > engine_maximum {
            return MaybeDirectHandle_WasmMemoryObject::new();
        }
        let heuristic_maximum: i32 = if has_maximum { engine_maximum.min(maximum) } else { engine_maximum };
        let mut backing_store = BackingStore::AllocateWasmMemory(
            isolate,
            initial as usize,
            heuristic_maximum as usize,
            if address_type == address_type::kI32 {
                wasm_memory_flag::kWasmMemory32
            } else {
                wasm_memory_flag::kWasmMemory64
            },
            shared,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if !backing_store.to_bool() {
            return MaybeDirectHandle_WasmMemoryObject::new();
        }
        MaybeDirectHandle_WasmMemoryObject::new_WasmMemoryObject(Self::New_MaybeDirectHandle_JSArrayBuffer(
            isolate,
            MaybeDirectHandle_JSArrayBuffer::new(),
            __Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut backing_store),
            maximum,
            address_type,
            maybe_map,
        ))
    }

    pub unsafe fn UseInInstance(
        isolate: *mut Isolate,
        memory: DirectHandle_WasmMemoryObject,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        memory_index_in_instance: u32,
    ) {
        let mut backing_store = CppGCManaged_BackingStore_Ptr::internal_as_shared_ptr_84054(
            &mut rt::scoped(Self::backing_store(memory.op_arrow().op_arrow().op_arrow())).0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if *SharedFlag::to_bool_ref(
            &raw const (*vector_WasmMemory::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow()))
                    .memories,
                memory_index_in_instance as usize,
            ))
            .is_shared,
        ) {
            // Keep the shared BackingStore alive in trusted space so that
            // WasmTrustedInstanceData's raw pointer to BackingStore::byte_length_
            // cannot dangle if in-sandbox references are overwritten.
            // Pass 0 as estimated_size because the WasmMemoryObject's
            // CppGCManaged<BackingStore> already accounts for external memory.
            let managed_backing_store = TrustedManaged_BackingStore::From(
                isolate,
                0,
                __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(backing_store),
            );
            TaggedArrayBase_a8fc::set(
                WasmTrustedInstanceData::shared_memory_backing_stores(
                    trusted_instance_data.op_arrow().op_arrow().op_arrow(),
                )
                .op_arrow() as *mut TaggedArrayBase_a8fc,
                memory_index_in_instance,
                Tagged_Union_Smi_TrustedObject::new_TrustedManaged_BackingStore(managed_backing_store.op_deref()),
                TaggedArrayBase_a8fc::kDefaultMode,
            );
        } else {
            // Shared memories always grow in place, so only non-shared memories need to
            // track their using instances for updating on grow.
            let mut instances = DirectHandle_WeakArrayList::new_Tagged_WeakArrayList(
                Self::instances(memory.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let weak_instance_object = MaybeObjectDirectHandle::Weak_Tagged_Object(
                Tagged_Object::new_TaggedImpl_1_usize(
                    WasmTrustedInstanceData::instance_object(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .base
                        .base,
                ),
                isolate,
            );
            instances = WeakArrayList::Append(isolate, instances, weak_instance_object, allocation_type::kYoung);
            Self::set_instances(memory.op_arrow().op_arrow().op_arrow(), instances.op_deref(), UPDATE_WRITE_BARRIER);
        }
        SetInstanceMemory(
            trusted_instance_data.op_deref(),
            __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut backing_store),
            memory_index_in_instance,
        );
    }

    // static
    pub unsafe fn SetNewBuffer(
        isolate: *mut Isolate,
        memory: DirectHandle_WasmMemoryObject,
        new_buffer: DirectHandle_JSArrayBuffer,
    ) {
        let is_shared = JSArrayBuffer::is_shared(new_buffer.op_arrow().op_arrow().op_arrow());
        let is_resizable = JSArrayBuffer::is_resizable_by_js(new_buffer.op_arrow().op_arrow().op_arrow());
        if *SharedFlag::to_bool_ref(&raw const is_shared) {
            if *ResizableFlag::to_bool_ref(&raw const is_resizable) {
                // GSABs read the byte length from the backing store. Fix this before
                // doing any allocation, as allocations can trigger GC and GC will fail
                // with a DCHECK if a byte length is still set.
                JSArrayBuffer::set_byte_length(new_buffer.op_arrow().op_arrow().op_arrow(), 0);
            }
            // Per spec, freeze the buffer. This cannot fail.
            JSReceiver::SetIntegrityLevel(
                isolate,
                DirectHandle_JSReceiver::new_JSArrayBuffer(new_buffer),
                FROZEN,
                kDontThrow,
            )
            .Check();
            // Only Wasm memory can be shared, and it always has a backing store.
            let mut backing_store = JSArrayBuffer::GetBackingStore(new_buffer.op_arrow().op_arrow().op_arrow());
            let _backing_store = rt::guard(&raw mut backing_store);
            GlobalBackingStoreRegistry::AddSharedWasmMemoryObject(
                isolate,
                __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(backing_store),
                memory,
            );
        }
        if *ResizableFlag::to_bool_ref(&raw const is_resizable) {
            Self::FixUpResizableArrayBuffer(memory.op_arrow().op_arrow().op_arrow(), new_buffer.op_deref());
        }
        Self::set_array_buffer(
            memory.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_JSArrayBuffer_Undefined::new_JSArrayBuffer(new_buffer.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        // Memorize a link from the JSArrayBuffer to its owning WasmMemoryObject
        // instance.
        let symbol = DirectHandle_Symbol::new_Symbol(FactoryBase_Factory::array_buffer_wasm_memory_symbol(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSArrayBuffer_DirectHandle_JSArrayBuffer(new_buffer),
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(symbol),
            DirectHandle_Object::new_WasmMemoryObject(memory),
            store_origin::kMaybeKeyed,
            Nothing_ShouldThrow(),
        )
        .Check();
    }

    pub unsafe fn UpdateInstances(this: *mut Self, isolate: *mut Isolate) {
        let instances = Self::instances(this);
        let instances_len = *SafeHeapObjectSize::base_value_a903e(&mut WeakArrayList::length(instances.op_arrow()));
        for i in 0..instances_len {
            let elem = WeakArrayList::Get(instances.op_arrow(), i);
            if elem.base.IsCleared() {
                continue;
            }
            let instance_object = Cast_08a9(elem.base.GetHeapObjectAssumeWeak(), SourceLocation::CurrentIfDebug());
            let trusted_data =
                WasmInstanceObject::trusted_data(instance_object.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
            // TODO(clemensb): Avoid the iteration by also remembering the memory index
            // if we ever see larger numbers of memories.
            let memory_objects = WasmTrustedInstanceData::memory_objects(trusted_data.op_arrow());
            let num_memories = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*memory_objects.op_arrow()).base.base,
            ));
            for mem_idx in 0..num_memories {
                if TaggedArrayBase_FixedArray_Object::get(
                    memory_objects.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    mem_idx,
                )
                .base
                .op_eq_1_usize(Tagged_WasmMemoryObject::new_WasmMemoryObject_ptr(this).base.base)
                {
                    SetInstanceMemory(
                        trusted_data,
                        CppGCManaged_BackingStore_Ptr::internal_as_shared_ptr_84054(
                            &mut rt::scoped(Self::backing_store(this)).0,
                        ),
                        mem_idx,
                    );
                }
            }
        }
    }

    pub unsafe fn FixUpResizableArrayBuffer(this: *mut Self, new_buffer: Tagged_JSArrayBuffer) {
        // Unlike JS-created resizable buffers, Wasm memories' backing store maximum
        // may differ from the exposed maximum.
        let max_byte_length: usize = (Self::maximum_pages(this) as usize).wrapping_mul(kWasmPageSize);
        JSArrayBuffer::set_max_byte_length(new_buffer.op_arrow(), max_byte_length);
    }

    // static
    pub unsafe fn RefreshBuffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle_WasmMemoryObject,
        mut backing_store: CppGCManaged_BackingStore_Ptr,
        mut override_resizable: optional_ResizableFlag,
    ) -> DirectHandle_JSArrayBuffer {
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut new_buffer = DirectHandle_JSArrayBuffer::new();
        let bs_shared = BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store));
        if *SharedFlag::to_bool_ref(&raw const bs_shared) {
            new_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(Factory::NewJSSharedArrayBuffer(
                Isolate::factory(isolate),
                CppGCManaged_BackingStore_Ptr::internal_as_shared_ptr_4ef24(&raw mut backing_store),
            ));
            if override_resizable.base.base.base.base.base.has_value() {
                JSArrayBuffer::set_is_resizable_by_js(
                    new_buffer.op_arrow().op_arrow().op_arrow(),
                    *optional_ResizableFlag::op_deref(&raw mut override_resizable),
                );
            }
        } else {
            new_buffer = DirectHandle_JSArrayBuffer::new_JSArrayBuffer(Factory::NewJSArrayBuffer(
                Isolate::factory(isolate),
                CppGCManaged_BackingStore_Ptr::internal_as_shared_ptr_84054(&raw mut backing_store),
                allocation_type::kYoung,
            ));
        }
        Self::SetNewBuffer(isolate, memory_object, new_buffer);
        new_buffer
    }

    // static
    pub unsafe fn Grow(
        isolate: *mut Isolate,
        memory_object: DirectHandle_WasmMemoryObject,
        mut pages: u32,
        mode: GrowMode,
    ) -> i32 {
        let mut backing_store = Self::backing_store(memory_object.op_arrow().op_arrow().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut maybe_old_buffer = DirectHandle_JSArrayBuffer::new();
        let has_old_buffer = TryCast_JSArrayBuffer_b885(
            direct_handle_Union_JSArrayBuffer_Undefined(
                Self::array_buffer(memory_object.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
            &raw mut maybe_old_buffer,
        );
        if has_old_buffer {}
        // Check for maximum memory size.
        // Note: The {wasm::max_mem_pages()} limit is already checked in
        // {BackingStore::CopyWasmMemory}, and is irrelevant for
        // {GrowWasmMemoryInPlace} because memory is never allocated with more
        // capacity than that limit.
        let old_size = BackingStore::byte_length(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
            memory_order_seq_cst,
        );
        let mut old_pages: usize = old_size / kWasmPageSize;
        let mut max_pages = if Self::is_memory64(memory_object.op_arrow().op_arrow().op_arrow()) {
            max_mem64_pages()
        } else {
            max_mem32_pages()
        } as usize;
        if Self::has_maximum_pages(memory_object.op_arrow().op_arrow().op_arrow()) {
            max_pages = max_pages.min(Self::maximum_pages(memory_object.op_arrow().op_arrow().op_arrow()) as usize);
        }
        if if mode == grow_mode::kGrowTo {
            pages as usize > max_pages
        } else {
            pages as usize > max_pages.wrapping_sub(old_pages)
        } {
            return -1;
        }
        let must_grow_in_place: bool = *SharedFlag::to_bool_ref(&BackingStore::is_shared(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
        )) || *HasGuardRegions::to_bool_ref(&BackingStore::has_guard_regions(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
        )) || *ResizableFlag::to_bool_ref(&BackingStore::is_resizable_by_js(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
        )) || pages == 0;
        // Disallow growing unshared memories during API interrupts (such as
        // inspector pauses or debugger stepping). Growing and relocating the memory
        // backing store at this point would invalidate cached memory base pointers in
        // compiled loop code, leading to a Use-after-Free, and even in-place growth
        // of unshared memories would invalidate cached memory sizes in compiled loop
        // code.
        if Isolate::is_executing_api_interrupt(isolate)
            && !*SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
                &raw mut backing_store,
            )))
            && if mode == grow_mode::kGrowTo { pages as usize > old_pages } else { pages != 0 }
        {
            return -1;
        }
        let try_grow_in_place: bool = must_grow_in_place || !(*v8_flags.p()).stress_wasm_memory_moving.to_bool();
        let mut result_inplace: optional_usize = if try_grow_in_place {
            BackingStore::GrowWasmMemoryInPlace(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                isolate,
                pages as usize,
                max_pages,
                mode,
            )
        } else {
            optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt)
        };
        if must_grow_in_place && !result_inplace.base.base.base.base.base.__Cr_has_value_const_914d6() {
            // There are different limits per platform, thus crash if the correctness
            // fuzzer is running.
            if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                FatalNoSecurityImpact(c"could not grow wasm memory".as_ptr(), rt::va!());
            }
            return -1;
        }
        if mode == grow_mode::kGrowTo {
            old_pages = *optional_usize::value(&raw mut result_inplace);
            if old_pages > pages as usize {
                return old_pages as i32;
            }
            pages = pages.wrapping_sub(old_pages as u32);
        }
        // Handle shared memory first.
        if *SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
            &raw mut backing_store,
        ))) {
            BackingStore::BroadcastSharedWasmMemoryGrow(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                isolate,
            );
            if pages > 0 {
                if has_old_buffer
                    && !*ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                        maybe_old_buffer.op_arrow().op_arrow().op_arrow(),
                    ))
                {
                    rt::check!(
                        IsUndefined_Tagged_HeapObject(
                            Self::array_buffer(memory_object.op_arrow().op_arrow().op_arrow()).base
                        ),
                        V8_Fatal,
                        c"IsUndefined(memory_object->array_buffer())"
                    );
                }
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged_BackingStore::UpdateEstimatedSize(
                    Self::managed_backing_store(memory_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    bit_ceil_usize(BackingStore::byte_length(
                        CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                        memory_order_relaxed,
                    )),
                    isolate,
                );
            }
            // As {old_pages} was read racefully, we return here the synchronized
            // value provided by {GrowWasmMemoryInPlace}, to provide the atomic
            // read-modify-write behavior required by the spec.
            return *optional_usize::value(&raw mut result_inplace) as i32;
        }
        let new_pages: usize = old_pages.wrapping_add(pages as usize);
        // Check if the non-shared memory could grow in-place.
        if result_inplace.base.base.base.base.base.__Cr_has_value_const_914d6() {
            if has_old_buffer
                && *ResizableFlag::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                    maybe_old_buffer.op_arrow().op_arrow().op_arrow(),
                ))
            {
                JSArrayBuffer::set_byte_length(
                    maybe_old_buffer.op_arrow().op_arrow().op_arrow(),
                    new_pages.wrapping_mul(kWasmPageSize),
                );
            } else if has_old_buffer {
                JSArrayBuffer::Detach(maybe_old_buffer, true, DirectHandle_Object::new()).Check();
                Self::set_array_buffer(
                    memory_object.op_arrow().op_arrow().op_arrow(),
                    Tagged_Union_JSArrayBuffer_Undefined::new_ReadOnly_Undefined(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            Self::UpdateInstances(memory_object.op_arrow().op_arrow().op_arrow(), isolate);
            if pages > 0 {
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged_BackingStore::UpdateEstimatedSize(
                    Self::managed_backing_store(memory_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    bit_ceil_usize(BackingStore::byte_length(
                        CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                        memory_order_relaxed,
                    )),
                    isolate,
                );
            }
            return *optional_usize::value(&raw mut result_inplace) as i32;
        }
        // Try allocating a new backing store and copying.
        // To avoid overall quadratic complexity of many small grow operations, we
        // grow by at least 0.5 MB + 12.5% of the existing memory size.
        // These numbers are kept small because we must be careful about address
        // space consumption on 32-bit platforms.
        let min_growth: usize = old_pages.wrapping_add(8).wrapping_add(old_pages >> 3);
        // First apply {min_growth}, then {max_pages}. The order is important, because
        // {min_growth} can be bigger than {max_pages}, and in that case we want to
        // cap to {max_pages}.
        let new_capacity: usize = max_pages.min(new_pages.max(min_growth));
        let mut new_backing_store = BackingStore::CopyWasmMemory(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
            isolate,
            new_pages,
            new_capacity,
            if Self::is_memory64(memory_object.op_arrow().op_arrow().op_arrow()) {
                wasm_memory_flag::kWasmMemory64
            } else {
                wasm_memory_flag::kWasmMemory32
            },
        );
        let _new_backing_store = rt::guard(&raw mut new_backing_store);
        if !new_backing_store.to_bool() {
            // Crash on out-of-memory if the correctness fuzzer is running.
            if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                FatalNoSecurityImpact(c"could not grow wasm memory".as_ptr(), rt::va!());
            }
            // Set the non-determinism flag in the WasmEngine.
            WasmEngine::set_had_nondeterminism();
            return -1;
        }
        let new_byte_length = BackingStore::byte_length(new_backing_store.op_arrow(), memory_order_relaxed);
        // Report the grown memory size rounded up to the next power of two to avoid
        // triggering too many GCs when growing memory in a loop.
        CppGCManaged_BackingStore::SetManagedObject(
            Self::managed_backing_store(memory_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
            __Cr_shared_ptr_BackingStore_908c5::new_BackingStore_f7ca(&raw mut new_backing_store),
            isolate,
            bit_ceil_usize(new_byte_length),
        );
        if has_old_buffer {
            JSArrayBuffer::Detach(maybe_old_buffer, true, DirectHandle_Object::new()).Check();
            Self::set_array_buffer(
                memory_object.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_JSArrayBuffer_Undefined::new_ReadOnly_Undefined(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::UpdateInstances(memory_object.op_arrow().op_arrow().op_arrow(), isolate);
        old_pages as i32
    }

    // static
    pub unsafe fn GetArrayBuffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle_WasmMemoryObject,
    ) -> DirectHandle_JSArrayBuffer {
        let buffer: DirectHandle_JSArrayBuffer =
            if IsUndefined_Tagged_HeapObject(Self::array_buffer(memory_object.op_arrow().op_arrow().op_arrow()).base) {
                Self::RefreshBuffer(
                    isolate,
                    memory_object,
                    Self::backing_store(memory_object.op_arrow().op_arrow().op_arrow()),
                    optional_ResizableFlag::new(),
                )
            } else {
                DirectHandle_JSArrayBuffer::new_JSArrayBuffer(handle_JSArrayBuffer(
                    Cast_JSArrayBuffer_f5ef(
                        Self::array_buffer(memory_object.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ))
            };
        buffer
    }

    // static
    pub unsafe fn ChangeArrayBufferResizability(
        isolate: *mut Isolate,
        memory_object: DirectHandle_WasmMemoryObject,
        new_resizability: ResizableFlag,
    ) -> DirectHandle_JSArrayBuffer {
        let mut buffer = DirectHandle_JSArrayBuffer::new();
        if TryCast_JSArrayBuffer_b885(
            direct_handle_Union_JSArrayBuffer_Undefined(
                Self::array_buffer(memory_object.op_arrow().op_arrow().op_arrow()),
                isolate,
            ),
            &raw mut buffer,
        ) && op_eq_ResizableFlag_ref(
            JSArrayBuffer::is_resizable_by_js(buffer.op_arrow().op_arrow().op_arrow()),
            new_resizability,
        ) {
            // The existing AB meets the requirement.
            return buffer;
        }
        let mut backing_store = Self::backing_store(memory_object.op_arrow().op_arrow().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        if *SharedFlag::to_bool_ref(&BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(
            &raw mut backing_store,
        ))) {
            return Self::RefreshBuffer(
                isolate,
                memory_object,
                CppGCManaged_BackingStore_Ptr::new(&raw mut backing_store),
                optional_ResizableFlag::new_ResizableFlag_ref_0(new_resizability),
            );
        }
        // Potentially update the bit on the backing store and detach the old buffer.
        if !op_eq_ResizableFlag_ref(
            BackingStore::is_resizable_by_js(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store)),
            new_resizability,
        ) {
            BackingStore::MakeWasmMemoryResizableByJS(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                new_resizability,
            );
            if !buffer.is_null() {
                JSArrayBuffer::Detach(buffer, true, DirectHandle_Object::new()).Check();
            }
        }
        // Finally make a new buffer which uses the potentially updated bit on the
        // backing store.
        Self::RefreshBuffer(
            isolate,
            memory_object,
            CppGCManaged_BackingStore_Ptr::new(&raw mut backing_store),
            optional_ResizableFlag::new(),
        )
    }
}

impl WasmGlobalObject {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        trusted_data: DirectHandle_WasmTrustedInstanceData,
        maybe_buffer: MaybeDirectHandle_Union_ByteArray_FixedArray,
        type_: ValueType,
        mut offset: i32,
        is_mutable: bool,
        maybe_map: MaybeDirectHandle_Map,
    ) -> MaybeDirectHandle_WasmGlobalObject {
        let global_ctor = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_global_constructor(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let mut buffer = DirectHandle_Union_ByteArray_FixedArray::new();
        if !maybe_buffer.ToHandle_Union_ByteArray_FixedArray(&raw mut buffer) {
            let _cmp = CmpEQImpl_i32_i32(0, offset);
            rt::check!(_cmp, V8_Fatal, c"0 == offset");
            if type_.base.is_ref() {
                offset = WasmGlobalObject_New_kMinRefOffsetFromTaggedBuffer;
                buffer = DirectHandle_Union_ByteArray_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    1,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ));
            } else {
                offset = WasmGlobalObject_New_kMinNumOffsetFromTaggedBuffer;
                let byte_buffer = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    type_.base.value_kind_size() as u32,
                    allocation_type::kOld,
                    kTaggedAligned,
                ));
                fill_u8_ptr_i32(
                    PrimitiveArrayBase_ByteArray_u8::begin(
                        byte_buffer.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
                    ),
                    PrimitiveArrayBase_ByteArray_u8::end(
                        byte_buffer.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
                    ),
                    &0,
                );
                buffer = DirectHandle_Union_ByteArray_FixedArray::new_ByteArray(byte_buffer);
            }
        }
        let global_obj = Cast_WasmGlobalObject_7a96(
            NewWasmJSObject(isolate, maybe_map, global_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        // Disallow GC until all fields have acceptable types.
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                global_obj.op_arrow().op_arrow().op_arrow(),
                trusted_data.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(global_obj.op_arrow().op_arrow().op_arrow());
        }
        Self::set_unsafe_type(global_obj.op_arrow().op_arrow().op_arrow(), type_);
        Self::set_offset(global_obj.op_arrow().op_arrow().op_arrow(), offset);
        Self::set_is_mutable(global_obj.op_arrow().op_arrow().op_arrow(), is_mutable as i32);
        Self::set_buffer(global_obj.op_arrow().op_arrow().op_arrow(), buffer.op_deref(), UPDATE_WRITE_BARRIER);
        MaybeDirectHandle_WasmGlobalObject::new_WasmGlobalObject(global_obj)
    }
}

pub const WasmGlobalObject_New_kMinRefOffsetFromTaggedBuffer: i32 = 7;

pub const WasmGlobalObject_New_kMinNumOffsetFromTaggedBuffer: i32 = 7;

impl ImportedFunctionEntry {
    pub unsafe fn SetWasmToWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle_JSReceiver,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
        suspend: Suspend,
        sig: *const CanonicalSig,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let import_data = Factory::NewWasmImportData(
            Isolate::factory(isolate),
            DirectHandle_HeapObject::new_JSReceiver(callable),
            suspend,
            MaybeDirectHandle_WasmTrustedInstanceData::new_WasmTrustedInstanceData((*this).importing_instance_data_),
            sig,
        );
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data_.op_arrow().op_arrow().op_arrow(),
        );
        WasmDispatchTableForImports::SetForWrapper(
            dispatch_table.op_arrow(),
            (*this).index_,
            import_data.op_deref(),
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
            WasmDispatchTable::kNewEntry,
        );
    }

    pub unsafe fn SetReexportedJSFunction(
        this: *mut Self,
        import_data: Tagged_WasmImportData,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        WasmDispatchTableForImports::SetForWrapper(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().op_arrow().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
            import_data,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
            WasmDispatchTable::kNewEntry,
        );
    }

    pub unsafe fn SetWasmToWasm(
        this: *mut Self,
        target_instance_data: Tagged_WasmTrustedInstanceData,
        call_target: WasmCodePointer,
    ) {
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data_.op_arrow().op_arrow().op_arrow(),
        );
        WasmDispatchTableForImports::SetForNonWrapper(
            dispatch_table.op_arrow(),
            (*this).index_,
            target_instance_data,
            call_target,
            WasmDispatchTable::kExistingEntry,
        );
    }

    // Returns an empty Tagged<Object>() if no callable is available, a JSReceiver
    // otherwise.
    pub unsafe fn maybe_callable(this: *mut Self) -> Tagged_Object {
        let data = Self::implicit_arg(this);
        if !Is_WasmImportData_Object(data) {
            return Tagged_Object::new();
        }
        let import_data = TrustedCast_WasmImportData_Object_Tagged(data, SourceLocation::CurrentIfDebug());
        Tagged_Object::new_TaggedImpl_1_usize(WasmImportData::callable(import_data.op_arrow()).base.base)
    }

    pub unsafe fn callable(this: *mut Self) -> Tagged_JSReceiver {
        Cast_JSReceiver_0816(
            WasmImportData::callable(
                TrustedCast_WasmImportData_Object_Tagged(Self::implicit_arg(this), SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn implicit_arg(this: *mut Self) -> Tagged_Object {
        WasmDispatchTableForImports::implicit_arg(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().op_arrow().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
        )
    }

    pub unsafe fn target(this: *mut Self) -> WasmCodePointer {
        WasmDispatchTableForImports::target(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().op_arrow().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
        )
    }
}

impl WasmTrustedInstanceData {
    pub unsafe fn SetRawMemory(this: *mut Self, memory_index: u32, mem_start: *mut u8, size_or_address: usize) {
        let _cmp =
            CmpLTImpl_u32_usize(memory_index, vector_WasmMemory::size(&raw const (*Self::module(this)).memories));
        rt::check!(_cmp, V8_Fatal, c"memory_index < module()->memories.size()");
        if !*SharedFlag::to_bool_ref(
            &raw const (*vector_WasmMemory::op_index_const(
                &raw const (*Self::module(this)).memories,
                memory_index as usize,
            ))
            .is_shared,
        ) {
            let _cmp = CmpLEImpl_usize_usize(
                size_or_address,
                if WasmMemory::is_memory64(vector_WasmMemory::op_index_const(
                    &raw const (*Self::module(this)).memories,
                    memory_index as usize,
                )) {
                    max_mem64_bytes()
                } else {
                    max_mem32_bytes()
                },
            );
            rt::check!(_cmp, V8_Fatal, c"size_or_address <= module()->memories[memory_index].is_memory64() ? wasm::max_mem64_bytes() : wasm::max_mem32_bytes()");
        } else {
            let _cmp = CmpNEImpl_usize_usize(size_or_address, kNullAddress);
            rt::check!(_cmp, V8_Fatal, c"size_or_address != kNullAddress");
            rt::check!(
                IsAligned_usize_usize(size_or_address, align_of::<usize>()),
                V8_Fatal,
                c"IsAligned(size_or_address, alignof(size_t))"
            );
            let _cmp = CmpLTImpl_u32_u32(
                memory_index,
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*Self::shared_memory_backing_stores(this).op_arrow()).base.base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"memory_index < shared_memory_backing_stores()->ulength().value()");
            let backing_store_obj = TaggedArrayBase_a8fc::get(
                Self::shared_memory_backing_stores(this).op_arrow() as *const TaggedArrayBase_a8fc,
                memory_index,
            )
            .base;
            let _cmp = CmpEQImpl_usize_usize(
                size_or_address,
                BackingStore::byte_length_address(TrustedManaged_BackingStore::raw(
                    TrustedCast_f4ab(backing_store_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
                    DisallowGarbageCollection::new(),
                )) as usize,
            );
            rt::check!(_cmp, V8_Fatal, c"size_or_address == reinterpret_cast<Address>( TrustedCast<TrustedManaged<BackingStore>>(backing_store_obj) ->raw(DisallowGarbageCollection{}) ->byte_length_address())");
        }
        // All memory bases and sizes (or addresses of atomic sizes for shared
        // memories) are stored in a TrustedFixedAddressArray.
        let bases_and_sizes = Self::memory_bases_and_sizes(this);
        FixedIntegerArrayBase_usize_TrustedByteArray::set(
            bases_and_sizes.op_arrow() as *mut FixedIntegerArrayBase_usize_TrustedByteArray,
            memory_index.wrapping_mul(2),
            mem_start as usize,
        );
        FixedIntegerArrayBase_usize_TrustedByteArray::set(
            bases_and_sizes.op_arrow() as *mut FixedIntegerArrayBase_usize_TrustedByteArray,
            memory_index.wrapping_mul(2).wrapping_add(1),
            size_or_address,
        );
        // Memory 0 has fast-access fields.
        if memory_index == 0 {
            Self::set_memory0_start(this, mem_start);
            Self::set_memory0_size_or_address(this, size_or_address);
        }
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        module_object: DirectHandle_WasmModuleObject,
        mut native_module: shared_ptr_NativeModule,
        maybe_instance_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmTrustedInstanceData {
        let _native_module = rt::guard(&raw mut native_module);
        // Do first allocate all objects that will be stored in instance fields,
        // because otherwise we would have to allocate when the instance is not fully
        // initialized yet, which can lead to heap verification errors.
        let module = NativeModule::module(native_module.op_arrow());
        let num_imported_functions = (*module).num_imported_functions;
        let dispatch_table_for_imports =
            Factory::NewWasmDispatchTableForImports(Isolate::factory(isolate), num_imported_functions as i32);
        let well_known_imports = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            num_imported_functions,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let func_refs = FactoryBase_Factory::NewFixedArrayWithZeroes(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            vector_WasmFunction::size(&raw const (*module).functions) as u32,
            allocation_type::kYoung,
        );
        let num_imported_mutable_globals = (*module).num_imported_mutable_globals;
        let imported_mutable_globals_buffers = DirectHandle_FixedArray::new_FixedArray(FixedArray::New_Isolate(
            isolate,
            num_imported_mutable_globals,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let imported_mutable_globals_offsets =
            DirectHandle_FixedUInt32Array::new_FixedUInt32Array(FixedUInt32Array::New_Isolate_AllocationType(
                isolate,
                num_imported_mutable_globals,
                &mut allocation_type::kYoung,
            ));
        let data_segments = TrustedPodArray_WireBytesRef::New(isolate, (*module).num_declared_data_segments);
        let num_memories = vector_WasmMemory::size(&raw const (*module).memories) as u32;
        let memory_objects = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            num_memories,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let memory_bases_and_sizes = TrustedFixedAddressArray::New(isolate, 2u32.wrapping_mul(num_memories));
        // TODO(clemensb): Should we have singleton empty dispatch table in the
        // trusted space?
        let empty_dispatch_table =
            Factory::NewWasmDispatchTable(Isolate::factory(isolate), 0, kWasmFuncRef.base.to_CanonicalValueType());
        let empty_protected_fixed_array = DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(
            Factory::empty_protected_fixed_array(Isolate::factory(isolate)),
        );
        let has_shared_memory = any_of_b349(
            vector_WasmMemory::begin_const(&raw const (*module).memories),
            vector_WasmMemory::end_const(&raw const (*module).memories),
            WasmTrustedInstanceData_New_Lambda { _empty: 0 },
        );
        let shared_memory_backing_stores: DirectHandle_ProtectedFixedArray = if has_shared_memory {
            DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(FactoryBase_Factory::NewProtectedFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                num_memories,
            ))
        } else {
            empty_protected_fixed_array
        };
        // Use the same memory estimate as the (untrusted) Managed in
        // WasmModuleObject. This is not security critical, and we at least always
        // read the memory estimation of *some* NativeModule here.
        let estimated_size = CppGCManagedBase::estimated_size(
            WasmModuleObject::managed_native_module(module_object.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *const CppGCManagedBase,
        );
        let trusted_managed_native_module = TrustedManaged_NativeModule::From(
            isolate,
            estimated_size,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(native_module),
        );
        // Now allocate the WasmTrustedInstanceData.
        // During this step, no more allocations should happen because the instance is
        // incomplete yet, so we should not trigger heap verification at this point.
        let trusted_data = Factory::NewWasmTrustedInstanceData(Isolate::factory(isolate));
        // Some constants:
        let empty_backing_store_buffer = EmptyBackingStoreBuffer() as *mut u8;
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let empty_fixed_array = Tagged_FixedArray::new_ReadOnly_FixedArray(ro_roots.empty_fixed_array());
        Self::set_untagged_globals_buffer(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Tagged_ByteArray::new_ReadOnly_ByteArray(ro_roots.empty_byte_array()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tagged_globals_buffer(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArray::new_ReadOnly_FixedArray(ro_roots.empty_fixed_array()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tables(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArray::new_ReadOnly_FixedArray(ro_roots.empty_fixed_array()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table_for_imports(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            dispatch_table_for_imports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_buffers(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            imported_mutable_globals_buffers.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_offsets(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            imported_mutable_globals_offsets.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table0(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            empty_dispatch_table.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_tables(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            empty_protected_fixed_array.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_data_segments(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            data_segments.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_element_segments(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            empty_fixed_array,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_native_module(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            trusted_managed_native_module.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_native_context(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Isolate::native_context(isolate).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_jump_table_start(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            NativeModule::jump_table_start(native_module.op_arrow()),
        );
        Self::set_hook_on_function_call_address(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Debug::hook_on_function_call_address(Isolate::debug(isolate)),
        );
        Self::set_managed_object_maps(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_well_known_imports(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            well_known_imports.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_func_refs(trusted_data.op_arrow().op_arrow().op_arrow(), func_refs.op_deref(), UPDATE_WRITE_BARRIER);
        Self::set_feedback_vectors(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tiering_budget_array(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            NativeModule::tiering_budget_array(native_module.op_arrow()),
        );
        Self::set_break_on_entry(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            Script::break_on_entry(WasmModuleObject::script(module_object.op_arrow().op_arrow().op_arrow()).op_arrow())
                as u8,
        );
        Self::InitDataSegmentArrays(trusted_data.op_arrow().op_arrow().op_arrow(), native_module.get());
        Self::set_memory0_start(trusted_data.op_arrow().op_arrow().op_arrow(), empty_backing_store_buffer);
        Self::set_memory0_size_or_address(trusted_data.op_arrow().op_arrow().op_arrow(), 0);
        Self::set_memory_objects(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            memory_objects.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_memory_bases_and_sizes(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            memory_bases_and_sizes.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_shared_memory_backing_stores(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            shared_memory_backing_stores.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..num_memories {
            FixedIntegerArrayBase_usize_TrustedByteArray::set(
                memory_bases_and_sizes.op_arrow().op_arrow().op_arrow()
                    as *mut FixedIntegerArrayBase_usize_TrustedByteArray,
                2u32.wrapping_mul(i),
                empty_backing_store_buffer as usize,
            );
            FixedIntegerArrayBase_usize_TrustedByteArray::set(
                memory_bases_and_sizes.op_arrow().op_arrow().op_arrow()
                    as *mut FixedIntegerArrayBase_usize_TrustedByteArray,
                2u32.wrapping_mul(i).wrapping_add(1),
                0,
            );
        }
        // Publish WasmTrustedInstanceData now that all body fields are fully
        // initialized.
        ExposedTrustedObject::Publish(
            trusted_data.op_arrow().op_arrow().op_arrow() as *mut ExposedTrustedObject,
            isolate,
        );
        // Allocate the WasmInstanceObject (JS wrapper).
        let instance_cons = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_instance_constructor(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let instance_object = Cast_5e8f(
            NewWasmJSObject(isolate, maybe_instance_map, instance_cons, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        WasmInstanceObject::set_trusted_data(
            instance_object.op_arrow().op_arrow().op_arrow(),
            trusted_data.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        WasmInstanceObject::set_module_object(
            instance_object.op_arrow().op_arrow().op_arrow(),
            module_object.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_instance_object(
            trusted_data.op_arrow().op_arrow().op_arrow(),
            instance_object.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        trusted_data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrustedInstanceData_New_Lambda {
    pub _empty: u8,
}

impl WasmTrustedInstanceData_New_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, mem: *const WasmMemory) -> bool {
        *SharedFlag::value_const(&raw const (*mem).is_shared)
    }
}

impl WasmTrustedInstanceData {
    pub unsafe fn InitDataSegmentArrays(this: *mut Self, native_module: *const NativeModule) {
        let module = NativeModule::module(native_module);
        let num_data_segments = (*module).num_declared_data_segments;
        for i in 0..num_data_segments {
            let segment: *const WasmDataSegment =
                vector_WasmDataSegment::op_index_const(&raw const (*module).data_segments, i as usize);
            // Set the active segments to being already dropped, since memory.init on
            // a dropped passive segment and an active segment have the same
            // behavior.
            let length: u32 = if (*segment).active { 0 } else { (*segment).source.length() };
            PodArrayBase_WireBytesRef_TrustedByteArray::set(
                Self::data_segments(this).op_arrow() as *mut PodArrayBase_WireBytesRef_TrustedByteArray,
                i,
                &WireBytesRef::new_u32((*segment).source.offset(), length),
            );
        }
    }

    pub unsafe fn GetCallTarget(this: *mut Self, func_index: u32) -> WasmCodePointer {
        let native_module = Self::native_module(this);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(func_index, NativeModule::num_functions(native_module));
        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(native_module->num_functions())>>(native_module->num_functions())");
        if func_index < NativeModule::num_imported_functions(native_module) {
            return WasmDispatchTableForImports::target(
                Self::dispatch_table_for_imports(this).op_arrow(),
                func_index as i32,
            );
        }
        if FlagValues::wasm_jitless.to_bool() {
            return kInvalidWasmCodePointer;
        }
        NativeModule::GetCodePointerHandle(native_module, func_index as i32)
    }

    // static
    pub unsafe fn CopyTableEntries(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        table_dst_index: u32,
        table_src_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> bool {
        let table_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Self::tables(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
        ));
        let _cmp = CmpLTImpl_u32_u32(table_dst_index, table_len);
        rt::check!(_cmp, V8_Fatal, c"table_dst_index < table_len");
        let _cmp = CmpLTImpl_u32_u32(table_src_index, table_len);
        rt::check!(_cmp, V8_Fatal, c"table_src_index < table_len");
        let table_dst = direct_handle_WasmTableObject(
            Cast_WasmTableObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::tables(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_dst_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let table_src = direct_handle_WasmTableObject(
            Cast_WasmTableObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::tables(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_src_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let max_dst = WasmTableObject::current_length(table_dst.op_arrow().op_arrow().op_arrow()) as u32;
        let max_src = WasmTableObject::current_length(table_src.op_arrow().op_arrow().op_arrow()) as u32;
        let copy_backward: bool = src < dst;
        if !IsInBounds_u32(dst, count, max_dst) || !IsInBounds_u32(src, count, max_src) {
            return false;
        }
        // no-op
        if (dst == src && table_dst_index == table_src_index) || count == 0 {
            return true;
        }
        let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
            Self::dispatch_table(trusted_instance_data.op_arrow().op_arrow().op_arrow(), table_dst_index),
            isolate,
        );
        for i in 0..count {
            let src_index: u32 = if copy_backward {
                src.wrapping_add(count).wrapping_sub(i).wrapping_sub(1)
            } else {
                src.wrapping_add(i)
            };
            let dst_index: u32 = if copy_backward {
                dst.wrapping_add(count).wrapping_sub(i).wrapping_sub(1)
            } else {
                dst.wrapping_add(i)
            };
            let value = WasmTableObject::Get(isolate, table_src, src_index);
            WasmTableObject::Set(isolate, table_dst, dispatch_table, dst_index, value);
        }
        true
    }

    // static
    pub unsafe fn InitTableEntries(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        table_index: u32,
        segment_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> optional_MessageTemplate {
        let table_object = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
            Cast_WasmTableObject_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::tables(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // If needed, try to lazily initialize the element segment.
        let opt_error = InitializeElementSegment(isolate, trusted_instance_data, segment_index, kOnlyInternalFunction);
        if opt_error.base.base.base.base.base.has_value() {
            return opt_error;
        }
        let elem_segment = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Cast_FixedArray_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    segment_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !IsInBounds_usize(
            dst as usize,
            count as usize,
            WasmTableObject::current_length(table_object.op_arrow().op_arrow().op_arrow()) as usize,
        ) {
            return optional_MessageTemplate::new_MessageTemplate_0(message_template::kWasmTrapTableOutOfBounds);
        }
        if !IsInBounds_usize(
            src as usize,
            count as usize,
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*elem_segment.op_arrow().op_arrow().op_arrow()).base.base,
            )) as usize,
        ) {
            return optional_MessageTemplate::new_MessageTemplate_0(
                message_template::kWasmTrapElementSegmentOutOfBounds,
            );
        }
        let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
            Self::dispatch_table(trusted_instance_data.op_arrow().op_arrow().op_arrow(), table_index),
            isolate,
        );
        for i in 0..count as usize {
            WasmTableObject::Set(
                isolate,
                table_object,
                dispatch_table,
                (dst as usize).wrapping_add(i) as u32,
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::get(
                        elem_segment.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        (src as usize).wrapping_add(i) as u32,
                    ),
                    isolate,
                ),
            );
        }
        optional_MessageTemplate::new()
    }

    pub unsafe fn try_get_func_ref(this: *mut Self, index: i32, result: *mut Tagged_WasmFuncRef) -> bool {
        let val = TaggedArrayBase_FixedArray_Object::get(
            Self::func_refs(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            index as u32,
        );
        if HeapObject::IsSmi_Object(val) {
            return false;
        }
        *result = Cast_WasmFuncRef_Object_Tagged(val, SourceLocation::CurrentIfDebug());
        true
    }
}

#[inline(always)]
pub unsafe fn CreateExportedFunction(
    isolate: *mut Isolate,
    function_index: i32,
    func_ref: DirectHandle_WasmFuncRef,
    internal_function: DirectHandle_WasmInternalFunction,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
) -> DirectHandle_WasmExportedFunction {
    let sig = WasmInternalFunction::sig(internal_function.op_arrow().op_arrow().op_arrow());
    let wrapper_code = WasmExportedFunction::GetWrapper(isolate, sig);
    let arity = Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32;
    WasmExportedFunction::New(
        isolate,
        trusted_instance_data,
        func_ref,
        internal_function,
        arity,
        wrapper_code,
        function_index,
    )
}

impl WasmTrustedInstanceData {
    pub unsafe fn GetOrCreateFuncRef(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        function_index: i32,
        precreate_external: PrecreateExternal,
    ) -> DirectHandle_WasmFuncRef {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_usize(
            function_index as u32,
            vector_WasmFunction::size(
                &raw const (*Self::module(trusted_instance_data.op_arrow().op_arrow().op_arrow())).functions,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(function_index)>>(function_index) < static_cast<std::make_unsigned_t<decltype(trusted_instance_data->module()->functions.size())>>(trusted_instance_data->module()->functions.size())");
        let mut existing_func_ref = Tagged_WasmFuncRef::new();
        if Self::try_get_func_ref(
            trusted_instance_data.op_arrow().op_arrow().op_arrow(),
            function_index,
            &raw mut existing_func_ref,
        ) {
            // Note: if {precreate_external}, we could add a check here that the
            // WasmExportedFunction exists as well. It's fine to skip that check on
            // this fast path, as {GetOrCreateExternal} will do what's necessary.
            return direct_handle_WasmFuncRef_Tagged_WasmFuncRef(existing_func_ref, isolate);
        }
        let module = Self::module(trusted_instance_data.op_arrow().op_arrow().op_arrow());
        let is_import: bool = function_index < (*module).num_imported_functions as i32;
        let sig_id =
            (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize)).sig_index;
        let implicit_arg: DirectHandle_TrustedObject = if is_import {
            direct_handle_TrustedObject(
                TrustedCast_TrustedObject_Object_Tagged(
                    WasmDispatchTableForImports::implicit_arg(
                        Self::dispatch_table_for_imports(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                        function_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else {
            DirectHandle_TrustedObject::new_WasmTrustedInstanceData(trusted_instance_data)
        };
        let canonical_sig_id = WasmModule::canonical_sig_id(module, sig_id);
        let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), canonical_sig_id);
        // Imported Wasm functions and re-exported JS functions from another instance
        // should always have a cached func ref. Recreating the `WasmInternalFunction`
        // below does not work for them because `function_index` is an import index in
        // `trusted_instance_data`, which cannot be interpreted in the context of
        // another `WasmTrustedInstanceData`.
        if is_import {
            let mut import_data = Tagged_WasmImportData::new();
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(TryCast_WasmImportData_f5a7(implicit_arg.op_deref(), &raw mut import_data) && WasmImportData::has_importing_instance_data(import_data.op_arrow()) && WasmImportData::importing_instance_data(import_data.op_arrow()).base.base.op_eq_1_usize(trusted_instance_data.op_deref().base.base) && WasmImportData::sig(import_data.op_arrow()) == sig, V8_Fatal, c"TryCast<WasmImportData>(*implicit_arg, &import_data) && import_data->has_importing_instance_data() && import_data->importing_instance_data() == *trusted_instance_data && import_data->sig() == sig");
        }
        // TODO(14034): Create funcref RTTs lazily?
        let rtt = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::managed_object_maps(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    sig_id.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Reuse the call target of the instance. In case of import wrappers, the
        // wrapper will automatically get tiered up together since it will use the
        // same CPT entry.
        let internal_function = Factory::NewWasmInternalFunction(
            Isolate::factory(isolate),
            implicit_arg,
            function_index,
            Self::GetCallTarget(trusted_instance_data.op_arrow().op_arrow().op_arrow(), function_index as u32),
            sig,
        );
        let func_ref = Factory::NewWasmFuncRef(Isolate::factory(isolate), internal_function, rtt);
        TaggedArrayBase_FixedArray_Object::set(
            Self::func_refs(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            function_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(func_ref.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        if precreate_external == kPrecreateExternal {
            CreateExportedFunction(isolate, function_index, func_ref, internal_function, trusted_instance_data);
        }
        func_ref
    }
}

impl WasmInternalFunction {
    pub unsafe fn try_get_external(this: *mut Self, result: *mut Tagged_JSFunction) -> bool {
        if IsUndefined_Tagged_HeapObject(Self::external(this).base) {
            return false;
        }
        *result = Cast_JSFunction_2be9(Self::external(this), SourceLocation::CurrentIfDebug());
        true
    }

    // static
    pub unsafe fn GetOrCreateExternal(internal: DirectHandle_WasmInternalFunction) -> DirectHandle_JSFunction {
        let isolate = Isolate::Current();
        let mut existing_external = Tagged_JSFunction::new();
        if Self::try_get_external(internal.op_arrow().op_arrow().op_arrow(), &raw mut existing_external) {
            return direct_handle_JSFunction(existing_external, isolate);
        }
        // {this} can either be:
        // - a declared function, i.e. {implicit_arg()} is a WasmTrustedInstanceData,
        // - or an imported callable, i.e. {implicit_arg()} is a WasmImportData which
        //   refers to the importing instance.
        // It cannot be a C API function as for those, the external function is set at
        // creation.
        let instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
            Self::instance_data(internal.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let function_index = Self::function_index(internal.op_arrow().op_arrow().op_arrow());
        let func_ref = DirectHandle_WasmFuncRef::new(
            Cast_WasmFuncRef_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::func_refs(instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    function_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        DirectHandle_JSFunction::new_WasmExportedFunction(CreateExportedFunction(
            isolate,
            function_index,
            func_ref,
            internal,
            instance_data,
        ))
    }
}

impl WasmExportedFunction {
    // static
    pub unsafe fn GetWrapper(isolate: *mut Isolate, sig: *const CanonicalSig) -> DirectHandle_Code {
        let entry = WasmExportWrapperCache::Get(isolate, CanonicalSig::index(sig));
        if !entry.base.is_null() {
            return direct_handle_Code(entry, isolate);
        }
        if CanUseGenericJsToWasmWrapper(sig) {
            if (*v8_flags.p()).stress_wasm_stack_switching.to_bool() {
                return DirectHandle_Code::new_Code(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::WasmStressSwitch,
                ));
            }
            return DirectHandle_Code::new_Code(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::JSToWasmWrapper,
            ));
        }
        // Otherwise compile a wrapper.
        let compiled = JSToWasmWrapperCompilationUnit::CompileJSToWasmWrapper(isolate, sig);
        compiled
    }
}

impl WasmTrustedInstanceData {
    pub unsafe fn GetGlobalStorage(
        this: *mut Self,
        global: *const WasmGlobal,
        p2: *const DisallowGarbageCollection,
    ) -> usize {
        if (*global).mutability && (*global).imported {
            let buffer = Cast_45a6(
                TaggedArrayBase_FixedArray_Object::get(
                    Self::imported_mutable_globals_buffers(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*global).mutable_imported_global_index,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let offset = FixedUInt32Array::get(
                Self::imported_mutable_globals_offsets(this).op_arrow(),
                (*global).mutable_imported_global_index,
            );
            return buffer.base.base.ptr().wrapping_add(offset as usize);
        }
        let buffer: usize = if (*global).type_.base.is_ref() {
            Self::tagged_globals_buffer(this).base.address()
        } else {
            Self::untagged_globals_buffer(this).base.address()
        };
        let offset: i32 = if (*global).type_.base.is_ref() {
            TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(*(*global).index_in_buffer() as i32)
        } else {
            PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(*(*global).index_in_buffer() as i32)
        };
        buffer.wrapping_add(offset as usize)
    }

    pub unsafe fn GetGlobalValue(this: *mut Self, isolate: *mut Isolate, global: *const WasmGlobal) -> WasmValue {
        let no_gc = DisallowGarbageCollection::new();
        let storage = Self::GetGlobalStorage(this, global, &raw const no_gc);
        if (*global).type_.base.is_ref() {
            let value =
                DirectHandle_Object::new_Tagged_Object_Isolate_ptr(CompressedObjectSlot::new(storage).load(), isolate);
            return {
                rt::large!(v_1, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    v_1,
                    value,
                    WasmModule::canonical_type(Self::module(this), (*global).type_),
                );
                *v_1
            };
        }
        match (*global).type_.base.kind() {
            kI32 => {
                rt::large!(v_2, WasmValue);
                WasmValue::ctor_i32(v_2, ReadUnalignedValue_i32(storage));
                *v_2
            }
            kI64 => {
                rt::large!(v_3, WasmValue);
                WasmValue::ctor_isize(v_3, ReadUnalignedValue_isize(storage));
                *v_3
            }
            kF32 => {
                rt::large!(v_4, WasmValue);
                WasmValue::ctor_f32(v_4, ReadUnalignedValue_f32(storage));
                *v_4
            }
            kF64 => {
                rt::large!(v_5, WasmValue);
                WasmValue::ctor_f64(v_5, ReadUnalignedValue_f64(storage));
                *v_5
            }
            kS128 => {
                rt::large!(v_6, WasmValue);
                WasmValue::ctor_Simd128(v_6, ReadUnalignedValue_Simd128(storage));
                *v_6
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl WasmStruct {
    pub unsafe fn GcSafeType(map: Tagged_Map) -> *const CanonicalStructType {
        let raw = Cast_HeapObject_Object_Tagged(
            Map::constructor_or_back_pointer(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = UncheckedCast_WasmTypeInfo_HeapObject_Tagged_HeapObject(raw);
        TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), WasmTypeInfo::type_index(type_info.op_arrow()))
    }

    // TODO(jkummerow): To be replaced by WasmCustomMap::AllocateUninitialized.
    // Allocates a Wasm Struct that is a descriptor for another type, leaving
    // its fields uninitialized.
    // Descriptor structs have a 1:1 relationship with the internal "RTT" (aka
    // v8::internal::Map) of the struct type they are describing, so this RTT
    // is allocated along with the descriptor below, and the links between them
    // are set up. RTTs with custom descriptors always are subtypes of the
    // canonical RTT for the same type, so that canonical RTT is installed as the
    // super-RTT of the customized RTT.
    // The RTT/map of the descriptor itself is provided by the caller as {map}.
    //
    // The eventual on-heap object structure will be something like the following,
    // where (A) is the object returned by this function, and (B) is allocated
    // along with it. There will likely be many instances of (C), and they will be
    // allocated (much) later, by one or more {struct.new} instructions that
    // take (A) as input and retrieve (B) from it.
    // (D) is the {map} passed to this function.
    //
    //   Wasm struct (C):                    Wasm Descriptor Struct (A):
    //   +-----------+                       +-----------+
    //   | Map       |------\                | Map (D)   |
    //   +-----------+      |                +-----------+
    //   | hash      |      |                | hash      |
    //   +-----------+      |       /--------| RTT       |
    //   | fields... |      v  (B)  v        +-----------+
    //   |           |   +-------------+     | fields... |
    //   +-----------+   | Meta-map    |     |           |
    //                   +-------------+     +-----------+
    //                   | ...         |         ^
    //                   | Descriptor  |---------/
    //                   | ...         |
    //                   +-------------+
    // static
    pub unsafe fn AllocateDescriptorUninitialized(
        isolate: *mut Isolate,
        trusted_data: DirectHandle_WasmTrustedInstanceData,
        index: ModuleTypeIndex,
        map: DirectHandle_Map,
        first_field: DirectHandle_Object,
    ) -> DirectHandle_WasmStruct {
        let module = WasmTrustedInstanceData::module(trusted_data.op_arrow().op_arrow().op_arrow());
        let type_: *const TypeDefinition = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *SharedFlag::to_bool_ref(&raw const (*type_).is_shared) {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::managed_object_maps(trusted_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*type_).describes.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let context = DirectHandle_NativeContext::new_Tagged_NativeContext(
            Cast_NativeContext_ffa3(
                WasmTrustedInstanceData::native_context(trusted_data.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let num_supertypes: i32 =
            ((*WasmModule::type_(module, (*type_).describes)).subtyping_depth as i32).wrapping_add(1);
        let rtt = CreateStructMap(isolate, described_index, rtt_parent, num_supertypes, context);
        Map::set_immediate_supertype_map(
            rtt.op_arrow().op_arrow().op_arrow(),
            rtt_parent.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        if (*v8_flags.p()).wasm_js_interop.to_bool()
            && !HeapObject::IsSmi_Object(first_field.op_deref())
            && IsJSReceiver_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                first_field.op_deref(),
                SourceLocation::CurrentIfDebug(),
            ))
        {
            let prototype = DirectHandle_JSPrototype::new_JSReceiver(direct_handle_JSReceiver(
                Cast_JSReceiver_Object_Tagged(first_field.op_deref(), SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            Map::SetPrototype(isolate, rtt, prototype, true);
        }
        let descriptor = DirectHandle_WasmStruct::new_WasmStruct(Factory::NewWasmStructUninitialized(
            Isolate::factory(isolate),
            *(*type_).struct_type(),
            map,
            allocation_type::kOld,
        ));
        // The struct's body is uninitialized. As soon as we return, callers will
        // take care of that. Until then, no allocations are allowed.
        Self::set_described_rtt(descriptor.op_arrow().op_arrow().op_arrow(), rtt.op_deref(), UPDATE_WRITE_BARRIER);
        Map::set_custom_descriptor(rtt.op_arrow().op_arrow().op_arrow(), descriptor.op_deref(), UPDATE_WRITE_BARRIER);
        descriptor
    }
}

impl WasmCustomMap {
    // Allocates a Wasm Struct that is a descriptor for another type, leaving
    // its fields uninitialized.
    // Custom Descriptor structs are subtypes of Map, so they begin with all the
    // inherited Map fields, and add their custom struct fields afterwards.
    // RTTs with custom descriptors always are subtypes of the canonical RTT for
    // the same type, so that canonical RTT is installed as the super-RTT.
    // The RTT/map of the descriptor itself is provided by the caller as {map}.
    //
    // The eventual on-heap object structure will be something like the following,
    // where (A) is the object returned by this function. There will likely be
    // many instances of (C), and they will be allocated (much) later, by one or
    // more {struct.new} instructions that take (A) as input.
    // (D) is the {map} passed to this function.
    // Notably, (D) encodes how big (A) is; its instance_size field will have
    // the {kVariableSizeSentinel}, and it will use the {EncodeInstanceSizeInMap}
    // machinery to store the actual instance size.
    //
    //   Wasm struct (C):          Wasm Custom Map (A):
    //   +-----------+             +------------+
    //   | Map       |------------>| Map (D)    |
    //   +-----------+             +------------+
    //   | hash      |             | ...        |
    //   +-----------+             | Map fields |
    //   | fields... |             | ...        |
    //   |           |             +------------+
    //   +-----------+             | fields...  |
    //                             |            |
    //                             +------------+
    // static
    pub unsafe fn AllocateUninitialized(
        isolate: *mut Isolate,
        trusted_data: DirectHandle_WasmTrustedInstanceData,
        index: ModuleTypeIndex,
        map: DirectHandle_Map,
        first_field: DirectHandle_Object,
    ) -> DirectHandle_WasmCustomMap {
        let module = WasmTrustedInstanceData::module(trusted_data.op_arrow().op_arrow().op_arrow());
        let type_: *const TypeDefinition = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *SharedFlag::to_bool_ref(&raw const (*type_).is_shared) {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    WasmTrustedInstanceData::managed_object_maps(trusted_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*type_).describes.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let described_type: *const TypeDefinition = WasmModule::type_(module, (*type_).describes);
        let num_supertypes: i32 = ((*described_type).subtyping_depth as i32).wrapping_add(1);
        let mut prototype = DirectHandle_JSPrototype::new();
        if (*v8_flags.p()).wasm_js_interop.to_bool()
            && !HeapObject::IsSmi_Object(first_field.op_deref())
            && IsJSReceiver_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                first_field.op_deref(),
                SourceLocation::CurrentIfDebug(),
            ))
        {
            prototype = DirectHandle_JSPrototype::new_JSReceiver(direct_handle_JSReceiver(
                Cast_JSReceiver_Object_Tagged(first_field.op_deref(), SourceLocation::CurrentIfDebug()),
                isolate,
            ));
            // Optimize {prototype} as prototype, so that {Map::SetPrototype} below
            // won't allocate while trying to do that implicitly.
            if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(prototype.op_deref().base) {
                JSObject::OptimizeAsPrototype(Cast_JSObject_79e8(prototype, SourceLocation::CurrentIfDebug()), true);
            }
        }
        let described_size: i32 = if TypeDefinition::is_descriptor(described_type) {
            Self::Size(*(*described_type).struct_type())
        } else {
            WasmStruct::Size(*(*described_type).struct_type())
        };
        let described_instance_type: InstanceType =
            if TypeDefinition::is_descriptor(described_type) { WASM_CUSTOM_MAP_TYPE } else { WASM_STRUCT_TYPE };
        let descriptor = DirectHandle_WasmCustomMap::new_WasmCustomMap(Factory::NewWasmCustomMapUninitialized(
            Isolate::factory(isolate),
            *(*type_).struct_type(),
            described_index,
            described_size,
            described_instance_type,
            rtt_parent,
            num_supertypes,
            map,
        ));
        // TODO(manoskouk): If the above check is violated (i.e. we have shared custom
        // descriptors), remove it and add a publish guard:
        // SharedObjectConditionalSafePublishGuard publish_guard(*descriptor,
        //                                                       type.is_shared);
        if !prototype.is_null() {
            Map::SetPrototype(
                isolate,
                DirectHandle_Map::new_WasmCustomMap_DirectHandle_WasmCustomMap(descriptor),
                prototype,
                true,
            );
        }
        descriptor
    }
}

pub unsafe fn GetFieldValueImpl(obj: *mut HeapObject, index: u32, header_size: i32) -> WasmValue {
    let type_ = TypeCanonicalizer::LookupStruct(
        GetTypeCanonicalizer(),
        WasmTypeInfo::type_index(Map::wasm_type_info(HeapObject::map(obj).op_arrow()).op_arrow()),
    );
    let field_type = CanonicalStructType::field(type_, index);
    let field_offset =
        (header_size as u32).wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, index)) as i32;
    let field_address = HeapObject::GetFieldAddress(obj, field_offset);
    match field_type.base.kind() {
        kI8 => {
            return {
                rt::large!(v_1, WasmValue);
                WasmValue::ctor(v_1, ReadUnalignedValue_i8(field_address));
                *v_1
            };
        }
        kI16 => {
            return {
                rt::large!(v_2, WasmValue);
                WasmValue::ctor_i16(v_2, ReadUnalignedValue_i16(field_address));
                *v_2
            };
        }
        kI32 => {
            return {
                rt::large!(v_3, WasmValue);
                WasmValue::ctor_i32(v_3, ReadUnalignedValue_i32(field_address));
                *v_3
            };
        }
        kI64 => {
            return {
                rt::large!(v_4, WasmValue);
                WasmValue::ctor_isize(v_4, ReadUnalignedValue_isize(field_address));
                *v_4
            };
        }
        kF32 => {
            return {
                rt::large!(v_5, WasmValue);
                WasmValue::ctor_f32(v_5, ReadUnalignedValue_f32(field_address));
                *v_5
            };
        }
        kF64 => {
            return {
                rt::large!(v_6, WasmValue);
                WasmValue::ctor_f64(v_6, ReadUnalignedValue_f64(field_address));
                *v_6
            };
        }
        kS128 => {
            return {
                rt::large!(v_7, WasmValue);
                WasmValue::ctor_Simd128(v_7, ReadUnalignedValue_Simd128(field_address));
                *v_7
            };
        }
        kF16 => {
            return {
                rt::large!(v_8, WasmValue);
                WasmValue::ctor_f32(v_8, fp16_ieee_to_fp32_value(ReadUnalignedValue_u16(field_address)));
                *v_8
            };
        }
        kRef | kRefNull => {
            let ref_ = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(obj), field_offset),
                Isolate::Current(),
            );
            return {
                rt::large!(v_9, WasmValue);
                WasmValue::ctor_DirectHandle_Object(v_9, ref_, field_type);
                *v_9
            };
        }
        kVoid | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl WasmStruct {
    pub unsafe fn GetFieldValue(this: *mut Self, index: u32) -> WasmValue {
        GetFieldValueImpl(&raw mut (*this).base.base.base, index, Self::kHeaderSize)
    }
}

impl WasmCustomMap {
    pub unsafe fn GetFieldValue(this: *mut Self, index: u32) -> WasmValue {
        GetFieldValueImpl(&raw mut (*this).base.base, index, Self::kHeaderSize)
    }

    pub unsafe fn CreateJSWrapper(
        isolate: *mut Isolate,
        wasm_custom_map: DirectHandle_WasmCustomMap,
    ) -> DirectHandle_WasmCustomMapWrapper {
        let shared: SharedFlag = WasmTypeInfo::type_(
            Map::wasm_type_info(wasm_custom_map.op_arrow().op_arrow().op_arrow() as *const Map).op_arrow(),
        )
        .base
        .is_shared();
        // Create a fresh map because WasmCustomMaps are conceptually tied to
        // prototypes and shouldn't share their maps.
        let map_allocation: AllocationType = if *SharedFlag::to_bool_ref(&raw const shared) {
            allocation_type::kSharedMap
        } else {
            allocation_type::kMap
        };
        let obj_allocation: AllocationType = if *SharedFlag::to_bool_ref(&raw const shared) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kOld
        };
        let meta_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Context::meta_map(
                Self::native_context_for_wrapper(wasm_custom_map.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *const Context,
            ),
            isolate,
        );
        let kNumProperties: i32 = 0;
        let kInstanceSize: i32 = WasmCustomMapWrapper::kHeaderSize;
        let map = Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            meta_map,
            WASM_CUSTOM_MAP_WRAPPER_TYPE,
            kInstanceSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            kNumProperties,
            map_allocation,
        );
        let wrapper = DirectHandle_WasmCustomMapWrapper::new_WasmCustomMapWrapper(Cast_d9d1(
            Factory::NewJSObjectFromMap(
                Isolate::factory(isolate),
                map,
                obj_allocation,
                MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
                new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        WasmCustomMapWrapper::set_wrapped(
            wrapper.op_arrow().op_arrow().op_arrow(),
            wasm_custom_map.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        let maybe_prototype = Map::prototype(
            HeapObject::map(&raw const (*wasm_custom_map.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        );
        if !IsNull_Tagged_HeapObject(maybe_prototype.base) {
            Map::set_prototype(
                HeapObject::map(&raw const (*wrapper.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
                maybe_prototype,
                UPDATE_WRITE_BARRIER,
            );
        }
        Map::set_is_extensible(
            HeapObject::map(&raw const (*wrapper.op_arrow().op_arrow().op_arrow()).base.base.base).op_arrow(),
            false,
        );
        Self::set_js_wrapper(
            wasm_custom_map.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_WasmCustomMapWrapper_Null::new_WasmCustomMapWrapper(wrapper.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        wrapper
    }
}

impl WasmArray {
    pub unsafe fn GetElement(this: *mut Self, index: u32) -> WasmValue {
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(HeapObject::map(&raw const (*this).base.base.base).op_arrow()).op_arrow(),
        );
        let element_offset = Self::element_offset(this, index) as i32;
        let element_address = HeapObject::field_address(&raw const (*this).base.base.base, element_offset as usize);
        match element_type.base.kind() {
            kI8 => {
                return {
                    rt::large!(v_1, WasmValue);
                    WasmValue::ctor(v_1, ReadUnalignedValue_i8(element_address));
                    *v_1
                };
            }
            kI16 => {
                return {
                    rt::large!(v_2, WasmValue);
                    WasmValue::ctor_i16(v_2, ReadUnalignedValue_i16(element_address));
                    *v_2
                };
            }
            kI32 => {
                return {
                    rt::large!(v_3, WasmValue);
                    WasmValue::ctor_i32(v_3, ReadUnalignedValue_i32(element_address));
                    *v_3
                };
            }
            kI64 => {
                return {
                    rt::large!(v_4, WasmValue);
                    WasmValue::ctor_isize(v_4, ReadUnalignedValue_isize(element_address));
                    *v_4
                };
            }
            kF32 => {
                return {
                    rt::large!(v_5, WasmValue);
                    WasmValue::ctor_f32(v_5, ReadUnalignedValue_f32(element_address));
                    *v_5
                };
            }
            kF64 => {
                return {
                    rt::large!(v_6, WasmValue);
                    WasmValue::ctor_f64(v_6, ReadUnalignedValue_f64(element_address));
                    *v_6
                };
            }
            kS128 => {
                return {
                    rt::large!(v_7, WasmValue);
                    WasmValue::ctor_Simd128(v_7, ReadUnalignedValue_Simd128(element_address));
                    *v_7
                };
            }
            kF16 => {
                return {
                    rt::large!(v_8, WasmValue);
                    WasmValue::ctor_f32(v_8, fp16_ieee_to_fp32_value(ReadUnalignedValue_u16(element_address)));
                    *v_8
                };
            }
            kRef | kRefNull => {
                let ref_ = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    TaggedField_Object::load(
                        Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                        element_offset,
                    ),
                    Isolate::Current(),
                );
                return {
                    rt::large!(v_9, WasmValue);
                    WasmValue::ctor_DirectHandle_Object(v_9, ref_, element_type);
                    *v_9
                };
            }
            kVoid | kTop | kBottom => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetTaggedElement(this: *mut Self, index: u32, value: DirectHandle_Object, mode: WriteBarrierMode) {
        TaggedField_Object::store(
            Tagged_WasmArray::new_WasmArray_ptr(this).base,
            Self::element_offset(this, index) as i32,
            value.op_deref(),
        );
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            HeapObject::RawMaybeWeakField(
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base).op_arrow(),
                Self::element_offset(this, index) as i32,
            ),
            value.op_deref(),
            mode,
        );
    }
}

impl WasmTagObject {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        sig: *const FunctionSig,
        type_index: CanonicalTypeIndex,
        tag: DirectHandle_HeapObject,
        trusted_data: DirectHandle_WasmTrustedInstanceData,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmTagObject {
        let tag_cons = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_tag_constructor(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
            isolate,
        );
        let tag_object = NewWasmJSObject(isolate, maybe_map, tag_cons, allocation_type::kOld);
        let tag_wrapper = Cast_WasmTagObject_03c3(tag_object, SourceLocation::CurrentIfDebug());
        Self::set_canonical_type_index(tag_wrapper.op_arrow().op_arrow().op_arrow(), type_index.base.index as i32);
        Self::set_tag(tag_wrapper.op_arrow().op_arrow().op_arrow(), tag.op_deref(), UPDATE_WRITE_BARRIER);
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                tag_wrapper.op_arrow().op_arrow().op_arrow(),
                trusted_data.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(tag_wrapper.op_arrow().op_arrow().op_arrow());
        }
        tag_wrapper
    }

    pub unsafe fn MatchesSignature(this: *mut Self, expected_index: CanonicalTypeIndex) -> bool {
        CanonicalTypeIndex { base: TypeIndex { index: Self::canonical_type_index(this) as u32 } }.op_eq(expected_index)
    }
}

impl WasmCapiFunction {
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        WasmInternalFunction::sig(
            WasmFunctionData::internal(
                SharedFunctionInfo::wasm_capi_function_data(JSFunction::shared(this as *const JSFunction).op_arrow())
                    .op_arrow() as *const WasmFunctionData,
            )
            .op_arrow(),
        )
    }
}

impl WasmDispatchTableData {
    pub unsafe fn MaybeGetWrapperHandle(
        ret: *mut optional_shared_ptr_WasmWrapperHandle,
        this: *const Self,
        index: i32,
    ) {
        let it = unordered_map_i32_shared_ptr_WasmWrapperHandle::find(&raw const (*this).wrappers_, &raw const index);
        if op_eq___hash_map_const_iterator_38d2_ref(
            it,
            unordered_map_i32_shared_ptr_WasmWrapperHandle::end(&raw const (*this).wrappers_),
        ) {
            *ret = optional_shared_ptr_WasmWrapperHandle::new(nullopt);
            return;
        }
        *ret = optional_shared_ptr_WasmWrapperHandle::new_798f((*it.op_arrow()).second);
    }

    pub unsafe fn Add(this: *mut Self, mut index: i32, mut wrapper_handle: shared_ptr_WasmWrapperHandle) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let mut parts = unordered_map_i32_shared_ptr_WasmWrapperHandle::emplace_i32_ref_c3aa(
            &raw mut (*this).wrappers_,
            &raw mut index,
            &raw mut wrapper_handle,
        );
        let wrapper_cache: *mut __hash_map_iterator_cde8 = get_0_760f(&raw mut parts);
        let was_inserted: *mut bool = get_1_fe2c(&raw mut parts);
    }

    pub unsafe fn Remove(this: *mut Self, index: i32) {
        unordered_map_i32_shared_ptr_WasmWrapperHandle::erase(&raw mut (*this).wrappers_, &raw const index);
    }
}

pub unsafe fn SetForNonWrapper_WasmDispatchTable(
    dispatch_table: Tagged_WasmDispatchTable,
    index: i32,
    implicit_arg: Tagged_WasmTrustedInstanceData,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTable::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::OffsetOf(index);
    if !FlagValues::wasm_jitless.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if new_or_existing == WasmDispatchTable::kExistingEntry {
            WasmDispatchTableData::Remove(WasmDispatchTable::offheap_data(dispatch_table.op_arrow()), index);
        }
        HeapObject::WriteField_u32(
            &raw const (*dispatch_table.op_arrow()).base.base.base,
            (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
            call_target.value(),
        );
    }
    TrustedObject::WriteProtectedPointerField(
        &raw mut (*dispatch_table.op_arrow()).base.base,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        TrustedCast_TrustedObject_369a(implicit_arg, SourceLocation::CurrentIfDebug()),
    );
    WriteBarrier::ForValue_WasmTrustedInstanceData(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            &raw const (*dispatch_table.op_arrow()).base.base.base,
            offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField_u32(
        &raw const (*dispatch_table.op_arrow()).base.base.base,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        sig_id.base.index,
    );
}

pub unsafe fn SetForNonWrapper_WasmDispatchTableForImports(
    dispatch_table: Tagged_WasmDispatchTableForImports,
    index: i32,
    implicit_arg: Tagged_WasmTrustedInstanceData,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTableForImports::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::OffsetOf(index);
    if !FlagValues::wasm_jitless.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if new_or_existing == WasmDispatchTable::kExistingEntry {
            WasmDispatchTableData::Remove(WasmDispatchTableForImports::offheap_data(dispatch_table.op_arrow()), index);
        }
        HeapObject::WriteField_u32(
            &raw const (*dispatch_table.op_arrow()).base.base,
            (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
            call_target.value(),
        );
    }
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        TrustedCast_TrustedObject_369a(implicit_arg, SourceLocation::CurrentIfDebug()),
    );
    WriteBarrier::ForValue_WasmTrustedInstanceData(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            &raw const (*dispatch_table.op_arrow()).base.base,
            offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    pub unsafe fn SetForNonWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged_WasmTrustedInstanceData,
        call_target: WasmCodePointer,
        sig_id: CanonicalTypeIndex,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        SetForNonWrapper_WasmDispatchTable(
            Tagged_WasmDispatchTable::new_WasmDispatchTable_ptr(this),
            index,
            implicit_arg,
            call_target,
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn SetForNonWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged_WasmTrustedInstanceData,
        call_target: WasmCodePointer,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        SetForNonWrapper_WasmDispatchTableForImports(
            Tagged_WasmDispatchTableForImports::new_WasmDispatchTableForImports_ptr(this),
            index,
            implicit_arg,
            call_target,
            CanonicalTypeIndex::Invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn SetForWrapper_WasmDispatchTable(
    dispatch_table: Tagged_WasmDispatchTable,
    index: i32,
    implicit_arg: Tagged_WasmImportData,
    mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        FlagValues::wasm_jitless.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.op_arrow())
            || !WasmCode::is_dying_const(WasmWrapperHandle::code(wrapper_handle.op_arrow())),
        V8_Fatal,
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTable::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::OffsetOf(index);
    TrustedObject::WriteProtectedPointerField(
        &raw mut (*dispatch_table.op_arrow()).base.base,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        TrustedCast_TrustedObject_2c66(implicit_arg, SourceLocation::CurrentIfDebug()),
    );
    WriteBarrier::ForValue_WasmImportData(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            &raw const (*dispatch_table.op_arrow()).base.base.base,
            offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::wasm_jitless.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if new_or_existing == WasmDispatchTable::kExistingEntry {
            WasmDispatchTableData::Remove(WasmDispatchTable::offheap_data(dispatch_table.op_arrow()), index);
        }
        HeapObject::WriteField_u32(
            &raw const (*dispatch_table.op_arrow()).base.base.base,
            (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
            WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()).value(),
        );
        WasmDispatchTableData::Add(
            WasmDispatchTable::offheap_data(dispatch_table.op_arrow()),
            index,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField_u32(
        &raw const (*dispatch_table.op_arrow()).base.base.base,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        sig_id.base.index,
    );
}

pub unsafe fn SetForWrapper_WasmDispatchTableForImports(
    dispatch_table: Tagged_WasmDispatchTableForImports,
    index: i32,
    implicit_arg: Tagged_WasmImportData,
    mut wrapper_handle: shared_ptr_WasmWrapperHandle,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    rt::check!(
        FlagValues::wasm_jitless.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.op_arrow())
            || !WasmCode::is_dying_const(WasmWrapperHandle::code(wrapper_handle.op_arrow())),
        V8_Fatal,
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTableForImports::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::OffsetOf(index);
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        TrustedCast_TrustedObject_2c66(implicit_arg, SourceLocation::CurrentIfDebug()),
    );
    WriteBarrier::ForValue_WasmImportData(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            &raw const (*dispatch_table.op_arrow()).base.base,
            offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    if !FlagValues::wasm_jitless.to_bool() {
        // When overwriting an existing entry, we must decrement the refcount
        // of any overwritten wrappers. When initializing an entry, we must not
        // read uninitialized memory.
        if new_or_existing == WasmDispatchTable::kExistingEntry {
            WasmDispatchTableData::Remove(WasmDispatchTableForImports::offheap_data(dispatch_table.op_arrow()), index);
        }
        HeapObject::WriteField_u32(
            &raw const (*dispatch_table.op_arrow()).base.base,
            (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
            WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()).value(),
        );
        WasmDispatchTableData::Add(
            WasmDispatchTableForImports::offheap_data(dispatch_table.op_arrow()),
            index,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    pub unsafe fn SetForWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged_WasmImportData,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
        sig_id: CanonicalTypeIndex,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        SetForWrapper_WasmDispatchTable(
            Tagged_WasmDispatchTable::new_WasmDispatchTable_ptr(this),
            index,
            implicit_arg,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_f6071(wrapper_handle),
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn SetForWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: Tagged_WasmImportData,
        mut wrapper_handle: shared_ptr_WasmWrapperHandle,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        SetForWrapper_WasmDispatchTableForImports(
            Tagged_WasmDispatchTableForImports::new_WasmDispatchTableForImports_ptr(this),
            index,
            implicit_arg,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
            CanonicalTypeIndex::Invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn DispatchTableClear_WasmDispatchTable(
    dispatch_table: Tagged_WasmDispatchTable,
    index: i32,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTable::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::OffsetOf(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if new_or_existing == WasmDispatchTable::kExistingEntry {
        WasmDispatchTableData::Remove(WasmDispatchTable::offheap_data(dispatch_table.op_arrow()), index);
    }
    TrustedObject::ClearProtectedPointerField(
        &raw mut (*dispatch_table.op_arrow()).base.base,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
    );
    HeapObject::WriteField_u32(
        &raw const (*dispatch_table.op_arrow()).base.base.base,
        (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
        kInvalidWasmCodePointer.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField_i32(
        &raw const (*dispatch_table.op_arrow()).base.base.base,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        -1,
    );
}

pub unsafe fn DispatchTableClear_WasmDispatchTableForImports(
    dispatch_table: Tagged_WasmDispatchTableForImports,
    index: i32,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
    optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
        &raw mut no_sandbox_access,
        c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTableForImports::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::OffsetOf(index);
    // When clearing an existing entry, we must update the refcount of any
    // wrappers. When clear-initializing new entries, we must not read
    // uninitialized memory.
    if new_or_existing == WasmDispatchTable::kExistingEntry {
        WasmDispatchTableData::Remove(WasmDispatchTableForImports::offheap_data(dispatch_table.op_arrow()), index);
    }
    TrustedObject::ClearProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
    );
    HeapObject::WriteField_u32(
        &raw const (*dispatch_table.op_arrow()).base.base,
        (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
        kInvalidWasmCodePointer.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    pub unsafe fn Clear(this: *mut Self, index: i32, new_or_existing: WasmDispatchTable_NewOrExistingEntry) {
        if new_or_existing == Self::kExistingEntry {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(Self::table_type(this).base.is_nullable(), V8_Fatal, c"table_type().is_nullable()");
        }
        DispatchTableClear_WasmDispatchTable(
            Tagged_WasmDispatchTable::new_WasmDispatchTable_ptr(this),
            index,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn Clear(this: *mut Self, index: i32, new_or_existing: WasmDispatchTable_NewOrExistingEntry) {
        DispatchTableClear_WasmDispatchTableForImports(
            Tagged_WasmDispatchTableForImports::new_WasmDispatchTableForImports_ptr(this),
            index,
            new_or_existing,
        );
    }

    pub unsafe fn MaybeGetWrapperHandle(ret: *mut optional_shared_ptr_WasmWrapperHandle, this: *mut Self, index: i32) {
        WasmDispatchTableData::MaybeGetWrapperHandle(ret, Self::offheap_data(this), index);
    }
}

impl WasmDispatchTable {
    // static
    pub unsafe fn AddUse(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle_WasmDispatchTable,
        instance: DirectHandle_WasmTrustedInstanceData,
        table_index: i32,
    ) {
        let uses = Self::MaybeGrowUsesList(isolate, dispatch_table);
        let cursor = GetUsedLength(uses);
        // {MaybeGrowUsesList} ensures that we have enough capacity.
        SetEntry(uses, cursor, instance.op_deref(), table_index);
        SetUsedLength(uses, cursor.wrapping_add(2));
    }

    // static
    pub unsafe fn MaybeGrowUsesList(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle_WasmDispatchTable,
    ) -> Tagged_ProtectedWeakFixedArray {
        let mut uses = Self::protected_uses(dispatch_table.op_arrow().op_arrow().op_arrow());
        let capacity = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*uses.op_arrow()).base.base,
        ));
        if capacity == 0 {
            let kInitialLength: u32 = 3;
            let new_uses = DirectHandle_ProtectedWeakFixedArray::new_ProtectedWeakFixedArray(
                FactoryBase_Factory::NewProtectedWeakFixedArray(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    kInitialLength,
                ),
            );
            SetUsedLength(new_uses.op_deref(), kReservedSlotOffset);
            Self::set_protected_uses(
                dispatch_table.op_arrow().op_arrow().op_arrow(),
                new_uses.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            return new_uses.op_deref();
        }
        let int_used_length = GetUsedLength(uses);
        let mut used_length = int_used_length as u32;
        if used_length < capacity {
            return uses;
        }
        // Try to compact, grow if that doesn't free up enough space.
        let mut cleared_entries: u32 = 0;
        let mut write_cursor = kReservedSlotOffset as u32;
        let mut i = kReservedSlotOffset as u32;
        while i < capacity {
            'next: {
                if TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, i).base.IsCleared() {
                    cleared_entries = cleared_entries.wrapping_add(1);
                    break 'next;
                }
                if write_cursor != i {
                    CopyEntry(uses, write_cursor as i32, uses, i as i32);
                }
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        // We need at least one free entry. We want at least half the array to be
        // empty; each entry needs two slots.
        let min_free_entries: u32 = 1u32.wrapping_add(capacity >> 2);
        if cleared_entries >= min_free_entries {
            SetUsedLength(uses, write_cursor as i32);
            return uses;
        }
        // Grow by 50%, at least one entry.
        let uses_handle = DirectHandle_ProtectedWeakFixedArray::new(uses, isolate);
        uses = Tagged_ProtectedWeakFixedArray::new();
        let old_entries: u32 = capacity >> 1;
        let new_entries: u32 = old_entries.wrapping_add(1).max(old_entries.wrapping_add(old_entries >> 1));
        let new_capacity: u32 = new_entries.wrapping_mul(2).wrapping_add(kReservedSlotOffset as u32);
        let new_uses = DirectHandle_ProtectedWeakFixedArray::new_ProtectedWeakFixedArray(
            FactoryBase_Factory::NewProtectedWeakFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_capacity,
            ),
        );
        // The allocation could have triggered GC, freeing more entries.
        // The previous compaction's {write_cursor} is the new upper bound on
        // existing entries.
        used_length = write_cursor;
        uses = uses_handle.op_deref();
        write_cursor = kReservedSlotOffset as u32;
        let mut i = kReservedSlotOffset as u32;
        while i < used_length {
            'next: {
                if TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, i).base.IsCleared() {
                    break 'next;
                }
                CopyEntry(new_uses.op_deref(), write_cursor as i32, uses, i as i32);
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        SetUsedLength(new_uses.op_deref(), write_cursor as i32);
        Self::set_protected_uses(
            dispatch_table.op_arrow().op_arrow().op_arrow(),
            new_uses.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        new_uses.op_deref()
    }

    // static
    pub unsafe fn Grow(
        isolate: *mut Isolate,
        old_table: DirectHandle_WasmDispatchTable,
        new_length: u32,
    ) -> DirectHandle_WasmDispatchTable {
        let old_length = Self::length(old_table.op_arrow().op_arrow().op_arrow()) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_u32_u32(old_length, new_length);
        rt::check!(_cmp, V8_Fatal, c"old_length < new_length");
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !old_table.is_identical_to_WasmDispatchTable(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate))),
            V8_Fatal,
            c"!old_table.is_identical_to( isolate->factory()->empty_wasm_dispatch_table())"
        );
        let old_capacity = Self::capacity(old_table.op_arrow().op_arrow().op_arrow()) as u32;
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLEImpl_u32_u32(new_length, max_table_size());
        rt::check!(_cmp, V8_Fatal, c"new_length <= wasm::max_table_size()");
        if new_length < old_capacity {
            Release_Store_i32(
                HeapObject::ptr(&raw const (*old_table.op_arrow().op_arrow().op_arrow()).base.base.base)
                    .wrapping_add(Self::kLengthOffset)
                    .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
                new_length as i32,
            );
            // All fields within the old capacity are already cleared (see below).
            return old_table;
        }
        // Grow table exponentially to guarantee amortized constant allocation and gc
        // time.
        let limit: u32 = (Self::kMaxLength as u32).min(max_table_size());
        let max_grow: u32 = limit.wrapping_sub(old_capacity);
        let min_grow: u32 = new_length.wrapping_sub(old_capacity);
        let _cmp = CmpLEImpl_u32_u32(min_grow, max_grow);
        rt::check!(_cmp, V8_Fatal, c"min_grow <= max_grow");
        // Grow by old capacity, and at least by 8. Clamp to min_grow and max_grow.
        let exponential_grow: u32 = old_capacity.max(8);
        let grow: u32 = rt::clamp(exponential_grow, min_grow, max_grow);
        let new_capacity: u32 = old_capacity.wrapping_add(grow);
        let new_table = Factory::NewWasmDispatchTable(
            Isolate::factory(isolate),
            new_capacity as i32,
            Self::table_type(old_table.op_arrow().op_arrow().op_arrow()),
        );
        // Writing non-atomically is fine here because this is a freshly allocated
        // object.
        HeapObject::WriteField_i32(
            &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
            Self::kLengthOffset,
            new_length as i32,
        );
        for i in 0..old_length {
            let call_target = Self::target(old_table.op_arrow().op_arrow().op_arrow(), i as i32);
            let implicit_arg = Self::implicit_arg(old_table.op_arrow().op_arrow().op_arrow(), i as i32);
            if implicit_arg.base.op_eq_1_usize(Smi::zero().base) {
                DispatchTableClear_WasmDispatchTable(new_table.op_deref(), i as i32, Self::kNewEntry);
                continue;
            }
            let offset = Self::OffsetOf(i as i32);
            if !FlagValues::wasm_jitless.to_bool() {
                HeapObject::WriteField_u32(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    (offset as usize).wrapping_add(Self::kTargetBias),
                    call_target.value(),
                );
            }
            TrustedObject::WriteProtectedPointerField(
                &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base,
                offset.wrapping_add(Self::kImplicitArgBias as i32),
                TrustedCast_TrustedObject_Object_Tagged(implicit_arg, SourceLocation::CurrentIfDebug()),
            );
            WriteBarrier::ForValue_Object_Tagged_HeapObject(
                new_table.op_deref().base,
                HeapObject::RawMaybeWeakField(
                    &raw const (*new_table.op_deref().op_arrow()).base.base.base,
                    offset.wrapping_add(Self::kImplicitArgBias as i32),
                ),
                implicit_arg,
                UPDATE_WRITE_BARRIER,
            );
            HeapObject::WriteField_u32(
                &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                (offset as usize).wrapping_add(Self::kSigBias),
                Self::sig(old_table.op_arrow().op_arrow().op_arrow(), i as i32).base.index,
            );
        }
        if Self::has_protected_offheap_data(old_table.op_arrow().op_arrow().op_arrow()) {
            unordered_map_i32_shared_ptr_WasmWrapperHandle::op_assign(
                &raw mut (*Self::offheap_data(new_table.op_arrow().op_arrow().op_arrow())).wrappers_,
                &raw mut (*Self::offheap_data(old_table.op_arrow().op_arrow().op_arrow())).wrappers_,
            );
        }
        // Update users.
        let uses = Self::protected_uses(old_table.op_arrow().op_arrow().op_arrow());
        Self::set_protected_uses(new_table.op_arrow().op_arrow().op_arrow(), uses, UPDATE_WRITE_BARRIER);
        let used_length = GetUsedLength(uses);
        let mut i: i32 = kReservedSlotOffset;
        while i < used_length {
            'next: {
                if TaggedArrayBase_0a70::get(uses.op_arrow() as *const TaggedArrayBase_0a70, i as u32).base.IsCleared()
                {
                    break 'next;
                }
                let instance = GetInstance(uses, i);
                let table_index = GetTableIndex(uses, i);
                TaggedArrayBase_a8fc::set(
                    WasmTrustedInstanceData::dispatch_tables(instance.op_arrow()).op_arrow()
                        as *mut TaggedArrayBase_a8fc,
                    table_index as u32,
                    Tagged_Union_Smi_TrustedObject::new_WasmDispatchTable(new_table.op_deref()),
                    TaggedArrayBase_a8fc::kDefaultMode,
                );
                if table_index == 0 {
                    WasmTrustedInstanceData::set_dispatch_table0(
                        instance.op_arrow(),
                        new_table.op_deref(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        // Make the old table inaccessible to avoid dangling uses via in-sandbox
        // corruption.
        ExposedTrustedObject::Unpublish(
            old_table.op_arrow().op_arrow().op_arrow() as *mut ExposedTrustedObject,
            IsolateForSandbox::new_Isolate(isolate),
        );
        // As an additional layer of defense against stale pointers from other
        // trusted objects, we also clear the old table.
        Self::set_protected_uses(
            old_table.op_arrow().op_arrow().op_arrow(),
            Factory::empty_protected_weak_fixed_array(Isolate::factory(isolate)).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..old_length {
            // Note: We pass `kNewEntry` here since the offheap data was already moved
            // to the new table and we do not want to update anything there.
            DispatchTableClear_WasmDispatchTable(old_table.op_deref(), i as i32, Self::kNewEntry);
        }
        new_table
    }
}

impl WasmCapiFunction {
    pub unsafe fn MatchesSignature(this: *const Self, other_canonical_sig_index: CanonicalTypeIndex) -> bool {
        let sig = WasmInternalFunction::sig(
            WasmFunctionData::internal(
                SharedFunctionInfo::wasm_capi_function_data(JSFunction::shared(this as *const JSFunction).op_arrow())
                    .op_arrow() as *const WasmFunctionData,
            )
            .op_arrow(),
        );
        // TODO(14034): Check for subtyping instead if C API functions can define
        // signature supertype.
        CanonicalSig::index(sig).op_eq(other_canonical_sig_index)
    }
}

impl WasmExceptionPackage {
    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        exception_tag: DirectHandle_WasmExceptionTag,
        size: i32,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmExceptionPackage {
        let values = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            size as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        Self::New_DirectHandle_FixedArray(isolate, exception_tag, values, maybe_map)
    }

    pub unsafe fn New_DirectHandle_FixedArray(
        isolate: *mut Isolate,
        exception_tag: DirectHandle_WasmExceptionTag,
        values: DirectHandle_FixedArray,
        maybe_map: MaybeDirectHandle_Map,
    ) -> DirectHandle_WasmExceptionPackage {
        let exception_cons = DirectHandle_JSFunction::new_Tagged_JSFunction(
            Context::wasm_exception_constructor(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
            ),
            isolate,
        );
        let exception = NewWasmJSObject(isolate, maybe_map, exception_cons, allocation_type::kYoung);
        JSObject::InObjectPropertyPutAtIndex(
            exception.op_arrow().op_arrow().op_arrow(),
            Self::kTagIndex as i32,
            Tagged_Object::new_TaggedImpl_1_usize(exception_tag.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        JSObject::InObjectPropertyPutAtIndex(
            exception.op_arrow().op_arrow().op_arrow(),
            Self::kValuesIndex as i32,
            Tagged_Object::new_TaggedImpl_1_usize(values.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
        Cast_8521(exception, SourceLocation::CurrentIfDebug())
    }

    // static
    pub unsafe fn GetExceptionTag(
        isolate: *mut Isolate,
        exception_package: DirectHandle_WasmExceptionPackage,
    ) -> DirectHandle_Object {
        let mut tag = DirectHandle_Object::new();
        if JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            DirectHandle_JSReceiver::new_WasmExceptionPackage(exception_package),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_exception_tag_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .ToHandle_Object_DirectHandle_Object_ptr(&raw mut tag)
        {
            return tag;
        }
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }

    // static
    pub unsafe fn GetExceptionValues(
        isolate: *mut Isolate,
        exception_package: DirectHandle_WasmExceptionPackage,
    ) -> DirectHandle_Object {
        let mut values = DirectHandle_Object::new();
        if JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            DirectHandle_JSReceiver::new_WasmExceptionPackage(exception_package),
            DirectHandle_Name::new_Symbol(FactoryBase_Factory::wasm_exception_values_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        )
        .ToHandle_Object_DirectHandle_Object_ptr(&raw mut values)
        {
            return values;
        }
        DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    }
}

pub unsafe fn EncodeI32ExceptionValue(encoded_values: DirectHandle_FixedArray, encoded_index: *mut u32, value: u32) {
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        encoded_values.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        {
            let v_1 = *encoded_index;
            *encoded_index = v_1.wrapping_add(1);
            v_1
        },
        Smi::FromInt((value >> 16) as i32),
    );
    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
        encoded_values.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        {
            let v_2 = *encoded_index;
            *encoded_index = v_2.wrapping_add(1);
            v_2
        },
        Smi::FromInt((value & 0xffff) as i32),
    );
}

pub unsafe fn EncodeI64ExceptionValue(encoded_values: DirectHandle_FixedArray, encoded_index: *mut u32, value: usize) {
    EncodeI32ExceptionValue(encoded_values, encoded_index, (value >> 32) as u32);
    EncodeI32ExceptionValue(encoded_values, encoded_index, value as u32);
}

pub unsafe fn DecodeI32ExceptionValue(
    encoded_values: DirectHandle_FixedArray,
    encoded_index: *mut u32,
    value: *mut u32,
) {
    let msb = Cast_Smi_Object_Tagged(
        TaggedArrayBase_FixedArray_Object::get(
            encoded_values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            {
                let v_1 = *encoded_index;
                *encoded_index = v_1.wrapping_add(1);
                v_1
            },
        ),
        SourceLocation::CurrentIfDebug(),
    )
    .value() as u32;
    let lsb = Cast_Smi_Object_Tagged(
        TaggedArrayBase_FixedArray_Object::get(
            encoded_values.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            {
                let v_2 = *encoded_index;
                *encoded_index = v_2.wrapping_add(1);
                v_2
            },
        ),
        SourceLocation::CurrentIfDebug(),
    )
    .value() as u32;
    *value = (msb << 16) | (lsb & 0xffff);
}

pub unsafe fn DecodeI64ExceptionValue(
    encoded_values: DirectHandle_FixedArray,
    encoded_index: *mut u32,
    value: *mut usize,
) {
    let mut lsb: u32 = 0;
    let mut msb: u32 = 0;
    DecodeI32ExceptionValue(encoded_values, encoded_index, &raw mut msb);
    DecodeI32ExceptionValue(encoded_values, encoded_index, &raw mut lsb);
    *value = ((msb as usize) << 32) | lsb as usize;
}

pub unsafe fn UseGenericWasmToJSWrapper(kind: ImportCallKind, sig: *const CanonicalSig, suspend: Suspend) -> bool {
    if kind != import_call_kind::kJSFunction {
        return false;
    }
    if suspend != kNoSuspend {
        return false;
    }
    (*v8_flags.p()).wasm_generic_wrapper.to_bool()
}

impl WasmExceptionPackage {
    // static
    pub unsafe fn GetEncodedSize_WasmModule_ptr(module: *const WasmModule, tag: *const WasmTag) -> u32 {
        let index = WasmModule::canonical_sig_id(module, (*tag).sig_index);
        let csig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), index);
        Self::GetEncodedSize(csig)
    }

    // static
    pub unsafe fn GetEncodedSize(sig: *const CanonicalSig) -> u32 {
        let mut encoded_size: u32 = 0;
        let mut i: usize = 0;
        while i < Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) {
            match Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, i).base.kind() as i32 {
                1 /* kI32 */ | 3 /* kF32 */ => {
                    encoded_size = encoded_size.wrapping_add(2);
                }
                2 /* kI64 */ | 4 /* kF64 */ => {
                    encoded_size = encoded_size.wrapping_add(4);
                }
                5 /* kS128 */ => {
                    encoded_size = encoded_size.wrapping_add(8);
                }
                9 /* kRef */ | 10 /* kRefNull */ => {
                    encoded_size = encoded_size.wrapping_add(1);
                }
                0 /* kVoid */ | 11 /* kTop */ | 12 /* kBottom */ | 6 /* kI8 */ | 7 /* kI16 */ | 8 /* kF16 */ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        encoded_size
    }
}

impl WasmExportedFunction {
    pub unsafe fn IsWasmExportedFunction(object: Tagged_Object) -> bool {
        if !IsJSFunction(object) {
            return false;
        }
        let js_function = Cast_JSFunction_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let isolate = GetCurrentIsolateForSandbox();
        let code = JSFunction::code(js_function.op_arrow(), isolate);
        if code_kind::JS_TO_WASM_FUNCTION != Code::kind(code.op_arrow())
            && Code::builtin_id(code.op_arrow()) != builtin::JSToWasmWrapper
            && Code::builtin_id(code.op_arrow()) != builtin::WasmStressSwitch
        {
            return false;
        }
        let mut function_data = Tagged_WasmExportedFunctionData::new();
        let has_function_data = TryCast_d8c6(
            SharedFunctionInfo::GetTrustedData(JSFunction::shared(js_function.op_arrow()).op_arrow(), isolate),
            &raw mut function_data,
        );
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(has_function_data, V8_Fatal, c"has_function_data");
        !WasmExportedFunctionData::is_promising(function_data.op_arrow())
    }
}

impl WasmCapiFunction {
    pub unsafe fn IsWasmCapiFunction(object: Tagged_Object) -> bool {
        if !IsJSFunction(object) {
            return false;
        }
        let js_function = Cast_JSFunction_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        // TODO(jkummerow): Enable this when there is a JavaScript wrapper
        // able to call this function.
        // if (js_function->code()->kind() != CodeKind::WASM_TO_CAPI_FUNCTION) {
        //   return false;
        // }
        // DCHECK(js_function->shared()->HasWasmCapiFunctionData(
        //        GetCurrentIsolateForSandbox()));
        // return true;
        SharedFunctionInfo::HasWasmCapiFunctionData(
            JSFunction::shared(js_function.op_arrow()).op_arrow(),
            GetCurrentIsolateForSandbox(),
        )
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        mut call_target: usize,
        embedder_data: DirectHandle_CppGCManagedBase,
        sig: *const CanonicalSig,
    ) -> DirectHandle_WasmCapiFunction {
        // To support simulator builds, we potentially have to redirect the
        // call target (which is an address pointing into the C++ binary).
        call_target =
            ExternalReference::address(&ExternalReference::Create_usize(call_target, ExternalReference::BUILTIN_CALL));
        let rtt = DirectHandle_Map::new_Map(FactoryBase_Factory::wasm_func_ref_map(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        let fun_data =
            Factory::NewWasmCapiFunctionData(Isolate::factory(isolate), call_target, embedder_data, rtt, sig);
        let shared = Factory::NewSharedFunctionInfoForWasmCapiFunction(Isolate::factory(isolate), fun_data);
        let result: DirectHandle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                shared,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_code(
                    &raw mut t_1,
                    DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::Illegal)),
                ),
            ))
        };
        WasmInternalFunction::set_external(
            WasmFunctionData::internal(fun_data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData).op_arrow(),
            Tagged_Union_JSFunction_Undefined::new_JSFunction(result.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Cast_WasmCapiFunction_4a35(result, SourceLocation::CurrentIfDebug())
    }
}

pub unsafe fn CreateJSFunctionForWasmWrapper(
    isolate: *mut Isolate,
    instance_data: DirectHandle_WasmTrustedInstanceData,
    func_ref: DirectHandle_WasmFuncRef,
    internal_function: DirectHandle_WasmInternalFunction,
    arity: i32,
    wrapper: DirectHandle_Code,
    func_index: i32,
    promise: Promise,
) -> DirectHandle_JSFunction {
    let factory = Isolate::factory(isolate);
    let function_data = Factory::NewWasmExportedFunctionData(
        factory,
        instance_data,
        func_ref,
        internal_function,
        (*v8_flags.p()).wasm_wrapper_tiering_budget.to_i32(),
        promise,
    );
    let name = DirectHandle_String_::new_String_(Factory::SizeToString(factory, func_index as usize, true));
    let shared = Factory::NewSharedFunctionInfoForWasmExportedFunction(factory, name, function_data, arity, kAdapt);
    let function_map = DirectHandle_Map::new_Map(Isolate::wasm_exported_function_map(isolate));
    let context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    let js_function: DirectHandle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            shared,
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(context),
        );
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_code(
            Factory_JSFunctionBuilder::set_map(&raw mut t_1, function_map),
            wrapper,
        )))
    };
    if WasmTrustedInstanceData::has_instance_object(instance_data.op_arrow().op_arrow().op_arrow()) {
        SharedFunctionInfo::set_script(
            shared.op_arrow().op_arrow().op_arrow(),
            WasmModuleObject::script(
                WasmTrustedInstanceData::module_object(instance_data.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
            .base,
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    } else {
        SharedFunctionInfo::set_script(
            shared.op_arrow().op_arrow().op_arrow(),
            FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref().base,
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }
    js_function
}

impl WasmExportedFunction {
    pub unsafe fn New(
        isolate: *mut Isolate,
        instance_data: DirectHandle_WasmTrustedInstanceData,
        func_ref: DirectHandle_WasmFuncRef,
        internal_function: DirectHandle_WasmInternalFunction,
        arity: i32,
        export_wrapper: DirectHandle_Code,
        func_index: i32,
    ) -> DirectHandle_WasmExportedFunction {
        let js_function = CreateJSFunctionForWasmWrapper(
            isolate,
            instance_data,
            func_ref,
            internal_function,
            arity,
            export_wrapper,
            func_index,
            kNoPromise,
        );
        WasmInternalFunction::set_external(
            internal_function.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_JSFunction_Undefined::new_JSFunction(js_function.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        Cast_ac58(js_function, SourceLocation::CurrentIfDebug())
    }
}

pub unsafe fn NewPromisingWasmFunction(
    isolate: *mut Isolate,
    data: DirectHandle_WasmExportedFunctionData,
) -> DirectHandle_JSFunction {
    let instance_data = DirectHandle_WasmTrustedInstanceData::new_Tagged_WasmTrustedInstanceData(
        WasmExportedFunctionData::instance_data(data.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let func_ref = DirectHandle_WasmFuncRef::new(
        WasmFunctionData::func_ref(data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData),
        isolate,
    );
    let internal_function = DirectHandle_WasmInternalFunction::new(
        WasmFunctionData::internal(data.op_arrow().op_arrow().op_arrow() as *const WasmFunctionData),
        isolate,
    );
    let sig = WasmInternalFunction::sig(internal_function.op_arrow().op_arrow().op_arrow());
    let wrapper: DirectHandle_Code = if IsJSCompatibleSignature(sig) {
        DirectHandle_Code::new_Code(Builtins::code_handle(Isolate::builtins(isolate), builtin::WasmPromising))
    } else {
        WasmExportedFunction::GetWrapper(isolate, sig)
    };
    CreateJSFunctionForWasmWrapper(
        isolate,
        instance_data,
        func_ref,
        internal_function,
        Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) as i32,
        wrapper,
        WasmExportedFunctionData::function_index(data.op_arrow().op_arrow().op_arrow()),
        kPromise,
    )
}

impl WasmExportedFunction {
    // static
    pub unsafe fn GetDebugName(sig: *const CanonicalSig) -> unique_ptr_i8_array {
        // prefix + parameters + delimiter + returns + zero byte
        let len: usize = 11usize
            .wrapping_add(Signature_CanonicalValueType::all(sig as *const Signature_CanonicalValueType).size())
            .wrapping_add(2);
        let mut buffer = rt::room!(UniqueArray_i8);
        UniqueArray_i8::New(&raw mut buffer, len);
        let _buffer = rt::guard(&raw mut buffer);
        rt::memcpy_inline(
            UniqueArray_i8::begin(&raw const buffer) as *mut rt::c_void,
            WasmExportedFunction_GetDebugName_kPrefix.p() as *const rt::c_void,
            11usize,
        );
        PrintSignature(
            Vector_i8::new_i8_18446744073709551615(UniqueArray_i8::subspan(&raw const buffer, 11, dynamic_extent)),
            sig,
            b':' as i8,
        );
        UniqueArray_i8::ReleaseData(&raw mut buffer)
    }
}

pub static WasmExportedFunction_GetDebugName_kPrefix: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"js-to-wasm:"));

pub unsafe fn CreateStructMap(
    isolate: *mut Isolate,
    struct_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle_Map,
    num_supertypes: i32,
    opt_native_context: DirectHandle_NativeContext,
) -> DirectHandle_Map {
    let type_ = TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), struct_index);
    let shared = TypeCanonicalizer::IsShared(GetTypeCanonicalizer(), struct_index);
    let inobject_properties: i32 = 0;
    // We have to use the variable size sentinel because the instance size
    // stored directly in a Map is capped at 255 pointer sizes.
    let map_instance_size: i32 = kVariableSizeSentinel;
    let mut real_instance_size: i32 = 0;
    let mut instance_type: InstanceType = 0;
    if StructTypeBase::is_descriptor(type_ as *const StructTypeBase)
        && (*v8_flags.p()).wasm_merged_descriptors.to_bool()
    {
        instance_type = WASM_CUSTOM_MAP_TYPE;
        real_instance_size = WasmCustomMap::Size_CanonicalStructType_ptr(type_);
    } else {
        instance_type = WASM_STRUCT_TYPE;
        real_instance_size = WasmStruct::Size_CanonicalStructType_ptr(type_);
    }
    // TODO(jkummerow): If NO_ELEMENTS were supported, we could use that here.
    let elements_kind: ElementsKind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element: CanonicalValueType = kWasmBottom.base.to_CanonicalValueType();
    // If we had a CanonicalHeapType, we could use that here.
    let heaptype = CanonicalValueType::Ref(struct_index, shared, ref_type_kind::kStruct);
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        shared,
    );
    let mut map = DirectHandle_Map::new();
    // TODO(manoskouk): Combine `shared` with contextful maps.
    if *SharedFlag::to_bool_ref(&raw const shared) {
        map = Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            DirectHandle_Map::new_Map(FactoryBase_Factory::meta_map(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kSharedMap,
        );
    } else if opt_native_context.is_null() {
        map = DirectHandle_Map::new_Map(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        ));
    } else {
        map = Factory::NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
            Isolate::factory(isolate),
            opt_native_context,
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        );
    }
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.op_deref().base, shared));
    Map::set_wasm_type_info(map.op_arrow().op_arrow().op_arrow(), type_info.op_deref(), UPDATE_WRITE_BARRIER);
    Map::set_is_extensible(map.op_arrow().op_arrow().op_arrow(), false);
    WasmStruct::EncodeInstanceSizeInMap(real_instance_size, map.op_deref());
    map
}

pub unsafe fn CreateArrayMap(
    isolate: *mut Isolate,
    array_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle_Map,
    num_supertypes: i32,
) -> DirectHandle_Map {
    let type_ = TypeCanonicalizer::LookupArray(GetTypeCanonicalizer(), array_index);
    let element_type: CanonicalValueType = (*type_).element_type();
    let shared = TypeCanonicalizer::IsShared(GetTypeCanonicalizer(), array_index);
    let inobject_properties: i32 = 0;
    let map_instance_size: i32 = kVariableSizeSentinel;
    let instance_type: InstanceType = WASM_ARRAY_TYPE;
    let elements_kind: ElementsKind = TERMINAL_FAST_ELEMENTS_KIND;
    let heaptype = CanonicalValueType::Ref(array_index, shared, ref_type_kind::kArray);
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        element_type,
        opt_rtt_parent,
        num_supertypes,
        shared,
    );
    let map: DirectHandle_Map = if *SharedFlag::to_bool_ref(&raw const shared) {
        Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            DirectHandle_Map::new_Map(FactoryBase_Factory::meta_map(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kSharedMap,
        )
    } else {
        DirectHandle_Map::new_Map(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        ))
    };
    let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.op_deref().base, shared));
    Map::set_wasm_type_info(map.op_arrow().op_arrow().op_arrow(), type_info.op_deref(), UPDATE_WRITE_BARRIER);
    Map::SetInstanceDescriptors(
        map.op_arrow().op_arrow().op_arrow(),
        FactoryBase_Factory::empty_descriptor_array(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
        0,
        SKIP_WRITE_BARRIER,
    );
    Map::set_is_extensible(map.op_arrow().op_arrow().op_arrow(), false);
    WasmArray::EncodeElementSizeInMap(element_type.base.value_kind_size() as i32, map.op_deref());
    map
}

pub unsafe fn CreateFuncRefMap(
    isolate: *mut Isolate,
    type_: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle_Map,
    num_supertypes: i32,
) -> DirectHandle_Map {
    let inobject_properties: i32 = 0;
    let instance_type: InstanceType = WASM_FUNC_REF_TYPE;
    let elements_kind: ElementsKind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element: CanonicalValueType = kWasmBottom.base.to_CanonicalValueType();
    let heaptype = CanonicalValueType::Ref(type_, SharedFlag::base_new_bool_ref_758fd(false), ref_type_kind::kFunction);
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        SharedFlag::base_new_bool_ref_758fd(false),
    );
    let kInstanceSize: i32 = WasmFuncRef::kSize;
    let map = DirectHandle_Map::new_Map(Factory::NewContextlessMap(
        Isolate::factory(isolate),
        instance_type,
        kInstanceSize,
        elements_kind,
        inobject_properties,
        allocation_type::kMap,
    ));
    Map::set_wasm_type_info(map.op_arrow().op_arrow().op_arrow(), type_info.op_deref(), UPDATE_WRITE_BARRIER);
    map
}

pub unsafe fn CreateContRefMap(isolate: *mut Isolate, type_: CanonicalTypeIndex) -> DirectHandle_Map {
    let inobject_properties: i32 = 0;
    let instance_type: InstanceType = WASM_CONTINUATION_OBJECT_TYPE;
    let elements_kind: ElementsKind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element: CanonicalValueType = kWasmBottom.base.to_CanonicalValueType();
    let heaptype = CanonicalValueType::Ref(type_, SharedFlag::base_new_bool_ref_758fd(false), ref_type_kind::kCont);
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        DirectHandle_Map::new(),
        0,
        SharedFlag::base_new_bool_ref_758fd(false),
    );
    let kInstanceSize: i32 = WasmContinuationObject::kSize;
    let map = DirectHandle_Map::new_Map(Factory::NewContextlessMap(
        Isolate::factory(isolate),
        instance_type,
        kInstanceSize,
        elements_kind,
        inobject_properties,
        allocation_type::kMap,
    ));
    Map::set_wasm_type_info(map.op_arrow().op_arrow().op_arrow(), type_info.op_deref(), UPDATE_WRITE_BARRIER);
    map
}

impl WasmExternalFunction {
    pub unsafe fn IsWasmExternalFunction(object: Tagged_Object) -> bool {
        WasmExportedFunction::IsWasmExportedFunction(object) || WasmCapiFunction::IsWasmCapiFunction(object)
    }
}

impl WasmExceptionTag {
    pub unsafe fn New(isolate: *mut Isolate, mut index: i32) -> DirectHandle_WasmExceptionTag {
        FactoryBase_Factory::New_WasmExceptionTag_1_i32_ref(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            &raw mut index,
        )
    }
}

// Tries to canonicalize a HeapNumber to an i31ref Smi. If it fails, tries to
// share the input if necessary; otherwise returns the original HeapNumber.
pub unsafe fn CanonicalizeHeapNumber(
    number: DirectHandle_Object,
    isolate: *mut Isolate,
    is_shared: SharedFlag,
) -> DirectHandle_Object {
    let heap_number = Cast_HeapNumber_Object_DirectHandle(number, SourceLocation::CurrentIfDebug());
    let double_value = HeapNumber::value(heap_number.op_arrow().op_arrow().op_arrow());
    if double_value >= kInt31MinValue as f64
        && double_value <= kInt31MaxValue as f64
        && !IsMinusZero(double_value)
        && double_value == FastI2D(FastD2I(double_value))
    {
        return DirectHandle_Object::new_Smi_DirectHandle_Smi(direct_handle_Smi(
            Smi::FromInt(FastD2I(double_value)),
            isolate,
        ));
    }
    if *SharedFlag::to_bool_ref(&raw const is_shared) && !HeapLayout::InAnySharedSpace(heap_number.op_deref().base) {
        return DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_5(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            double_value,
        ));
    }
    number
}

// Tries to canonicalize a Smi into an i31 Smi. Returns a HeapNumber if it
// fails.
pub unsafe fn CanonicalizeSmi(
    smi: DirectHandle_Object,
    isolate: *mut Isolate,
    is_shared: SharedFlag,
) -> DirectHandle_Object {
    smi
}

#[inline]
pub unsafe fn CheckExpectedSharedness(
    isolate: *mut Isolate,
    value: DirectHandle_Object,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if (*v8_flags.p()).wasm_shared.to_bool() && value.op_deref().base.IsHeapObject() {
        let heap_obj: Tagged_HeapObject = value.op_deref().base.cast_HeapObject();
        if *SharedFlag::to_bool_ref(&expected.base.is_shared()) && !HeapLayout::InAnySharedSpace(heap_obj) {
            *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
            return false;
        } else if !*SharedFlag::to_bool_ref(&expected.base.is_shared()) && HeapLayout::InWritableSharedSpace(heap_obj) {
            *error_message = c"shared object is not allowed for unshared heap types".as_ptr();
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn ConvertToSharedIfExpected(
    isolate: *mut Isolate,
    value: *mut DirectHandle_Object,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if (*v8_flags.p()).wasm_shared.to_bool()
        && *SharedFlag::to_bool_ref(&expected.base.is_shared())
        && (*value).op_deref().base.IsHeapObject()
    {
        let heap_obj: Tagged_HeapObject = (*value).op_deref().base.cast_HeapObject();
        if !HeapLayout::InAnySharedSpace(heap_obj) {
            if !Object::Share_Object_DirectHandle(isolate, *value, kDontThrow).ToHandle_Object(value) {
                *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
                return false;
            }
        }
    }
    true
}

#[inline]
pub unsafe fn UnwrapCustomMap(isolate: *mut Isolate, value: DirectHandle_Object) -> DirectHandle_WasmCustomMap {
    let obj = Cast_cabd(value, SourceLocation::CurrentIfDebug());
    direct_handle_WasmCustomMap(WasmCustomMapWrapper::wrapped(obj.op_arrow().op_arrow().op_arrow()), isolate)
}

pub unsafe fn JSToWasmObject(
    isolate: *mut Isolate,
    mut value: DirectHandle_Object,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle_Object {
    if expected.base.is_nullable() && IsNull(value.op_deref()) {
        if expected.base.is_abstract_ref() {
            match expected.base.generic_kind() {
                generic_kind::kStringViewWtf8 => {
                    *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kStringViewWtf16 => {
                    *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kStringViewIter => {
                    *error_message = c"stringview_iter has no JS representation".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kExn => {
                    *error_message = c"invalid type (ref null exn)".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kNoExn => {
                    *error_message = c"invalid type (ref null noexn)".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kNoCont => {
                    *error_message = c"invalid type (ref null nocont)".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kCont => {
                    *error_message = c"invalid type (ref null cont)".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                generic_kind::kWaitqueue => {
                    *error_message = c"waitqueue has no JS representation".as_ptr();
                    return MaybeDirectHandle_Object::new();
                }
                _ => {}
            }
        }
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(if expected.base.use_wasm_null() {
            DirectHandle_Object::new_WasmNull(FactoryBase_Factory::wasm_null(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else {
            value
        });
    }
    if expected.base.has_index() {
        let canonical_index: CanonicalTypeIndex = expected.ref_index();
        let type_canonicalizer = WasmEngine::type_canonicalizer(GetWasmEngine());
        if WasmExportedFunction::IsWasmExportedFunction(value.op_deref()) {
            let function = Cast_91e9(value.op_deref(), SourceLocation::CurrentIfDebug());
            let real_type_index = CanonicalSig::index(WasmInternalFunction::sig(
                WasmFunctionData::internal(
                    SharedFunctionInfo::wasm_exported_function_data(
                        JSFunction::shared(function.op_arrow() as *const JSFunction).op_arrow(),
                    )
                    .op_arrow() as *const WasmFunctionData,
                )
                .op_arrow(),
            ));
            if !TypeCanonicalizer::IsCanonicalSubtype(type_canonicalizer, real_type_index, expected) {
                *error_message = c"assigned exported function has to be a subtype of the expected type".as_ptr();
                return MaybeDirectHandle_Object::new();
            }
            return MaybeDirectHandle_Object::new_WasmFuncRef(direct_handle_WasmFuncRef_Tagged_WasmFuncRef(
                WasmExternalFunction::func_ref(
                    Cast_c5d4(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            ));
        } else if WasmCapiFunction::IsWasmCapiFunction(value.op_deref()) {
            if !WasmCapiFunction::MatchesSignature(
                Cast_WasmCapiFunction_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                canonical_index,
            ) {
                *error_message = c"assigned C API function has to be a subtype of the expected type".as_ptr();
                return MaybeDirectHandle_Object::new();
            }
            return MaybeDirectHandle_Object::new_WasmFuncRef(direct_handle_WasmFuncRef_Tagged_WasmFuncRef(
                WasmExternalFunction::func_ref(
                    Cast_c5d4(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            ));
        } else if IsWasmStruct(value.op_deref()) || IsWasmArray(value.op_deref()) {
            let wasm_obj = Cast_WasmObject_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
            let type_info = Map::wasm_type_info(
                HeapObject::map(&raw const (*wasm_obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            );
            let actual_type = WasmTypeInfo::type_index(type_info.op_arrow());
            if !TypeCanonicalizer::IsCanonicalSubtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle_Object::new();
            }
            return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
        } else if IsWasmCustomMapWrapper(value.op_deref()) {
            let wasm_obj = UnwrapCustomMap(isolate, value);
            let type_info = Map::wasm_type_info(
                HeapObject::map(&raw const (*wasm_obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            );
            let actual_type = WasmTypeInfo::type_index(type_info.op_arrow());
            if !TypeCanonicalizer::IsCanonicalSubtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle_Object::new();
            }
            return MaybeDirectHandle_Object::new_WasmCustomMap(wasm_obj);
        } else {
            *error_message = c"JS object does not match expected wasm type".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
    }
    match expected.base.generic_kind() {
        generic_kind::kFunc => {
            if !WasmExternalFunction::IsWasmExternalFunction(value.op_deref()) {
                *error_message = c"function-typed object must be null (if nullable) or a Wasm function object".as_ptr();
                return MaybeDirectHandle_Object::new();
            }
            return MaybeDirectHandle_Object::new_WasmFuncRef(direct_handle_WasmFuncRef_Tagged_WasmFuncRef(
                WasmExternalFunction::func_ref(
                    Cast_c5d4(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            ));
        }
        generic_kind::kExtern => {
            if !ConvertToSharedIfExpected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle_Object::new();
            }
            if !IsNull(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            }
            *error_message = c"null is not allowed for (ref extern)".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kAny => {
            if IsSmi_Tagged_Object(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(CanonicalizeSmi(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if IsHeapNumber(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(CanonicalizeHeapNumber(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if !ConvertToSharedIfExpected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle_Object::new();
            }
            if IsWasmCustomMapWrapper(value.op_deref()) {
                return MaybeDirectHandle_Object::new_WasmCustomMap(UnwrapCustomMap(isolate, value));
            }
            if !IsNull(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            }
            *error_message = c"null is not allowed for (ref any)".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kExn => {
            *error_message = c"invalid type (ref exn)".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kCont => {
            *error_message = c"invalid type (ref cont)".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kStruct => {
            if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle_Object::new();
            }
            if IsWasmStruct(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            }
            if IsWasmCustomMapWrapper(value.op_deref()) {
                return MaybeDirectHandle_Object::new_WasmCustomMap(UnwrapCustomMap(isolate, value));
            }
            *error_message = c"structref object must be null (if nullable) or a wasm struct".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kArray => {
            if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle_Object::new();
            }
            if IsWasmArray(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            }
            *error_message = c"arrayref object must be null (if nullable) or a wasm array".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kEq => {
            if IsSmi_Tagged_Object(value.op_deref()) {
                let truncated = CanonicalizeSmi(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.op_deref()) {
                    return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(truncated);
                }
            } else if IsHeapNumber(value.op_deref()) {
                let truncated = CanonicalizeHeapNumber(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.op_deref()) {
                    return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(truncated);
                }
            } else if IsWasmStruct(value.op_deref()) || IsWasmArray(value.op_deref()) {
                if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle_Object::new();
                }
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            } else if IsWasmCustomMapWrapper(value.op_deref()) {
                if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle_Object::new();
                }
                return MaybeDirectHandle_Object::new_WasmCustomMap(UnwrapCustomMap(isolate, value));
            }
            *error_message = c"eqref object must be null (if nullable), or a wasm struct/array, or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kI31 => {
            if IsSmi_Tagged_Object(value.op_deref()) {
                let truncated = CanonicalizeSmi(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.op_deref()) {
                    return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(truncated);
                }
            } else if IsHeapNumber(value.op_deref()) {
                let truncated = CanonicalizeHeapNumber(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.op_deref()) {
                    return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(truncated);
                }
            }
            *error_message = c"i31ref object must be null (if nullable) or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kString => {
            if IsString(value.op_deref()) {
                return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
            }
            *error_message = c"wrong type (expected a string)".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kStringViewWtf8 => {
            *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kStringViewWtf16 => {
            *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kStringViewIter => {
            *error_message = c"stringview_iter has no JS representation".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kWaitqueue => {
            *error_message = c"waitqueue has no JS representation".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kNoFunc
        | generic_kind::kNoExtern
        | generic_kind::kNoExn
        | generic_kind::kNoCont
        | generic_kind::kNoWaitqueue
        | generic_kind::kNone => {
            *error_message = c"only null allowed for null types".as_ptr();
            return MaybeDirectHandle_Object::new();
        }
        generic_kind::kVoid | generic_kind::kTop | generic_kind::kBottom | generic_kind::kExternString => {}
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// Utility which canonicalizes {expected} in addition.
pub unsafe fn JSToWasmObject_WasmModule_ptr(
    isolate: *mut Isolate,
    module: *const WasmModule,
    value: DirectHandle_Object,
    unsafe_expected_type: ValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle_Object {
    let mut canonical = CanonicalValueType::new();
    if unsafe_expected_type.base.has_index() {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            !module.is_null() && WasmModule::has_type(module, unsafe_expected_type.ref_index()),
            V8_Fatal,
            c"module != nullptr && module->has_type(unsafe_expected_type.ref_index())"
        );
        canonical = WasmModule::canonical_type(module, unsafe_expected_type);
    } else {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(unsafe_expected_type.base.is_valid(), V8_Fatal, c"unsafe_expected_type.is_valid()");
        canonical = CanonicalValueType { base: unsafe_expected_type.base };
    }
    JSToWasmObject(isolate, value, canonical, error_message)
}

pub unsafe fn WasmToJSObject(
    isolate: *mut Isolate,
    value: DirectHandle_Object,
    unshare_strings: UnshareStringsMode,
) -> DirectHandle_Object {
    if IsWasmNull(value.op_deref()) {
        return DirectHandle_Object::new_ReadOnly_Null(direct_handle_ReadOnly_Null(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            isolate,
        ));
    }
    if IsWasmFuncRef(value.op_deref()) {
        let internal = DirectHandle_WasmInternalFunction::new(
            WasmFuncRef::internal(
                Cast_WasmFuncRef_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let mut external = Tagged_JSFunction::new();
        if WasmInternalFunction::try_get_external(internal.op_arrow().op_arrow().op_arrow(), &raw mut external) {
            return DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(direct_handle_JSFunction(
                external, isolate,
            ));
        }
        // Slow path:
        return DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(WasmInternalFunction::GetOrCreateExternal(
            internal,
        ));
    }
    if IsString(value.op_deref()) {
        if unshare_strings {
            let string = Cast_String__Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
            if HeapLayout::InWritableSharedSpace(string.op_deref().base) {
                return DirectHandle_Object::new_String__DirectHandle_String_(String_::Unshare_String__DirectHandle(
                    isolate, string,
                ));
            }
        }
    } else if IsWasmCustomMap(value.op_deref()) {
        let map = Cast_WasmCustomMap_7917(value, SourceLocation::CurrentIfDebug());
        let maybe_wrapper = Tagged_Object::new_TaggedImpl_1_usize(
            WasmCustomMap::js_wrapper(map.op_arrow().op_arrow().op_arrow()).base.base,
        );
        if !IsNull(maybe_wrapper) {
            return direct_handle_Object(maybe_wrapper, isolate);
        }
        return DirectHandle_Object::new_WasmCustomMapWrapper(WasmCustomMap::CreateJSWrapper(isolate, map));
    }
    value
}

pub type OnResume = i32;
pub mod on_resume {
    pub const kContinue: i32 = 0;
    pub const kThrow: i32 = 1;
}

// Generated "constructor" functions (per the Custom Descriptors proposal)
// store the exported Wasm function they're calling in a context slot.
// We use the first slot in a context with one slot.
pub const kConstructorFunctionContextSlot: i32 = Context::MIN_CONTEXT_SLOTS as i32;

pub const kConstructorFunctionContextLength: i32 = kConstructorFunctionContextSlot + 1;

// Same trick for generated method wrappers.
pub const kMethodWrapperContextSlot: i32 = Context::MIN_CONTEXT_SLOTS as i32;

pub const kMethodWrapperContextLength: i32 = kMethodWrapperContextSlot + 1;

// A helper for an entry for an imported function, indexed statically.
// The underlying storage in the instance is used by generated code to
// call imported functions at runtime.
// Each entry is either:
//   - Wasm to Wrapper, which has fields
//      - object = a WasmImportData
//      - target = entrypoint to import wrapper code
//   - Wasm to Wasm, which has fields
//      - object = target instance data
//      - target = entrypoint for the function
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportedFunctionEntry {
    pub importing_instance_data_: DirectHandle_WasmTrustedInstanceData,
    pub index_: i32,
}

pub type InternalizeString = bool;
pub const kInternalize: InternalizeString = true;
pub const kNoInternalize: InternalizeString = false;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleObject {
    pub base: JSObject,
    pub managed_native_module_: TaggedMember_CppGCManaged_NativeModule,
    pub script_: TaggedMember_Script,
}

impl WasmModuleObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTableObject {
    pub base: JSObject,
    pub entries_: TaggedMember_FixedArray,
    pub current_length_: TaggedMember_Smi,
    pub maximum_length_: TaggedMember_1eb5,
    pub raw_type_: TaggedMember_Smi,
    pub trusted_dispatch_table_: TrustedPointerMember_WasmDispatchTable_5_5,
    pub trusted_data_: TrustedPointerMember_WasmTrustedInstanceData_4_4,
    pub address_type_: u8,
    pub padding_for_address_type_0_: u8,
    pub padding_for_address_type_1_: u16,
}

impl WasmTableObject {
    #[inline]
    pub unsafe fn set_padding_for_address_type_0(this: *mut Self, value: u8) {
        (*this).padding_for_address_type_0_ = value;
    }

    #[inline]
    pub unsafe fn set_padding_for_address_type_1(this: *mut Self, value: u16) {
        (*this).padding_for_address_type_1_ = value;
    }

    pub const kCurrentLengthOffsetEnd: i32 = (offset_of!(Self, current_length_) + kTaggedSize as usize - 1) as i32;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemoryObject {
    pub base: JSObject,
    pub array_buffer_: TaggedMember_Union_JSArrayBuffer_Undefined,
    pub managed_backing_store_: TaggedMember_CppGCManaged_BackingStore,
    pub maximum_pages_: TaggedMember_Smi,
    // Weak list of instances using this memory (populated only for non-shared
    // memories, since shared memories always grow in place).
    pub instances_: TaggedMember_WeakArrayList,
    pub address_type_: u8,
    pub padding_for_flags_0_: u8,
    pub padding_for_flags_1_: u16,
}

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn set_padding_for_flags_0(this: *mut Self, value: u8) { (*this).padding_for_flags_0_ = value; }

    #[inline]
    pub unsafe fn set_padding_for_flags_1(this: *mut Self, value: u16) { (*this).padding_for_flags_1_ = value; }

    pub const kNoMaximum: i32 = -1;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalObject {
    pub base: JSObject,
    pub trusted_data_: TrustedPointerMember_WasmTrustedInstanceData_4_4,
    pub buffer_: TaggedMember_Union_ByteArray_FixedArray,
    pub offset_: TaggedMember_Smi,
    pub raw_type_: TaggedMember_Smi,
    pub is_mutable_: TaggedMember_Smi,
}

impl WasmGlobalObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackConstants {
    pub _empty: u8,
}

impl FeedbackConstants {
    pub const kHeaderSlots: i32 = 1;

    pub const kSlotsPerInstruction: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTrustedInstanceData {
    pub base: ExposedTrustedObject,
}

pub type WasmTrustedInstanceData_Enum = u32;
impl WasmTrustedInstanceData {
    pub const FIELD_LIST_StartOffset: WasmTrustedInstanceData_Enum = (size_of::<ExposedTrustedObject>() - 1) as u32;
    pub const kProtectedDispatchTable0Offset: WasmTrustedInstanceData_Enum = 8;
    pub const kProtectedDispatchTable0OffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedDispatchTable0Offset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedDispatchTableForImportsOffset: WasmTrustedInstanceData_Enum = 12;
    pub const kProtectedDispatchTableForImportsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedDispatchTableForImportsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kImportedMutableGlobalsBuffersOffset: WasmTrustedInstanceData_Enum = 16;
    pub const kImportedMutableGlobalsBuffersOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kImportedMutableGlobalsOffsetsOffset: WasmTrustedInstanceData_Enum = 20;
    pub const kImportedMutableGlobalsOffsetsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kOptionalPaddingOffset: WasmTrustedInstanceData_Enum = 24;
    pub const kOptionalPaddingOffsetEnd: WasmTrustedInstanceData_Enum = (WasmTrustedInstanceData::kOptionalPaddingOffset
        as usize
        + (((WasmTrustedInstanceData::kOptionalPaddingOffset as usize + kPointerAlignmentMask as usize)
            & !kPointerAlignmentMask as usize)
            - WasmTrustedInstanceData::kOptionalPaddingOffset as usize)
        - 1) as u32;
    pub const kMemory0StartOffset: WasmTrustedInstanceData_Enum = 24;
    pub const kMemory0StartOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kMemory0StartOffset as usize + kSystemPointerSize as usize - 1) as u32;
    pub const kMemory0SizeOrAddressOffset: WasmTrustedInstanceData_Enum = 32;
    pub const kMemory0SizeOrAddressOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kMemory0SizeOrAddressOffset as usize + kSystemPointerSize as usize - 1) as u32;
    pub const kJumpTableStartOffset: WasmTrustedInstanceData_Enum = 40;
    pub const kJumpTableStartOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kJumpTableStartOffset as usize + kSystemPointerSize as usize - 1) as u32;
    pub const kHookOnFunctionCallAddressOffset: WasmTrustedInstanceData_Enum = 48;
    pub const kHookOnFunctionCallAddressOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kHookOnFunctionCallAddressOffset as usize + kSystemPointerSize as usize - 1) as u32;
    pub const kTieringBudgetArrayOffset: WasmTrustedInstanceData_Enum = 56;
    pub const kTieringBudgetArrayOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kTieringBudgetArrayOffset as usize + kSystemPointerSize as usize - 1) as u32;
    pub const kProtectedMemoryBasesAndSizesOffset: WasmTrustedInstanceData_Enum = 64;
    pub const kProtectedMemoryBasesAndSizesOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedMemoryBasesAndSizesOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedSharedMemoryBackingStoresOffset: WasmTrustedInstanceData_Enum = 68;
    pub const kProtectedSharedMemoryBackingStoresOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedSharedMemoryBackingStoresOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedDataSegmentsOffset: WasmTrustedInstanceData_Enum = 72;
    pub const kProtectedDataSegmentsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedDataSegmentsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kElementSegmentsOffset: WasmTrustedInstanceData_Enum = 76;
    pub const kElementSegmentsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kElementSegmentsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kInstanceObjectOffset: WasmTrustedInstanceData_Enum = 80;
    pub const kInstanceObjectOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kInstanceObjectOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kNativeContextOffset: WasmTrustedInstanceData_Enum = 84;
    pub const kNativeContextOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kNativeContextOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kMemoryObjectsOffset: WasmTrustedInstanceData_Enum = 88;
    pub const kMemoryObjectsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kMemoryObjectsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kUntaggedGlobalsBufferOffset: WasmTrustedInstanceData_Enum = 92;
    pub const kUntaggedGlobalsBufferOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kTaggedGlobalsBufferOffset: WasmTrustedInstanceData_Enum = 96;
    pub const kTaggedGlobalsBufferOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kTablesOffset: WasmTrustedInstanceData_Enum = 100;
    pub const kTablesOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kTablesOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedDispatchTablesOffset: WasmTrustedInstanceData_Enum = 104;
    pub const kProtectedDispatchTablesOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedDispatchTablesOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedTagsTableOffset: WasmTrustedInstanceData_Enum = 108;
    pub const kProtectedTagsTableOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedTagsTableOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kFuncRefsOffset: WasmTrustedInstanceData_Enum = 112;
    pub const kFuncRefsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kFuncRefsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kManagedObjectMapsOffset: WasmTrustedInstanceData_Enum = 116;
    pub const kManagedObjectMapsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kManagedObjectMapsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kFeedbackVectorsOffset: WasmTrustedInstanceData_Enum = 120;
    pub const kFeedbackVectorsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kFeedbackVectorsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kWellKnownImportsOffset: WasmTrustedInstanceData_Enum = 124;
    pub const kWellKnownImportsOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kWellKnownImportsOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kProtectedManagedNativeModuleOffset: WasmTrustedInstanceData_Enum = 128;
    pub const kProtectedManagedNativeModuleOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kProtectedManagedNativeModuleOffset as usize + kTaggedSize as usize - 1) as u32;
    pub const kBreakOnEntryOffset: WasmTrustedInstanceData_Enum = 132;
    pub const kBreakOnEntryOffsetEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kBreakOnEntryOffset as usize + kUInt8Size as usize - 1) as u32;
    pub const kHeaderPaddingOffset: WasmTrustedInstanceData_Enum = 133;
    pub const kHeaderPaddingOffsetEnd: WasmTrustedInstanceData_Enum = (WasmTrustedInstanceData::kHeaderPaddingOffset
        as usize
        + (((WasmTrustedInstanceData::kHeaderPaddingOffset as usize + kPointerAlignmentMask as usize)
            & !kPointerAlignmentMask as usize)
            - WasmTrustedInstanceData::kHeaderPaddingOffset as usize)
        - 1) as u32;
    pub const kHeaderSize: WasmTrustedInstanceData_Enum = 136;
    pub const kHeaderSizeEnd: WasmTrustedInstanceData_Enum =
        (WasmTrustedInstanceData::kHeaderSize as usize + 0 - 1) as u32;
    pub const kSize: WasmTrustedInstanceData_Enum = 136;
    pub const kSizeEnd: WasmTrustedInstanceData_Enum = (WasmTrustedInstanceData::kSize as usize + 0 - 1) as u32;
}

pub static WasmTrustedInstanceData_kTaggedFieldOffsets: rt::Const<array_u16_13> = rt::Const::new(array_u16_13 {
    __elems_: [
        WasmTrustedInstanceData::kInstanceObjectOffset as u16,
        WasmTrustedInstanceData::kNativeContextOffset as u16,
        WasmTrustedInstanceData::kMemoryObjectsOffset as u16,
        WasmTrustedInstanceData::kUntaggedGlobalsBufferOffset as u16,
        WasmTrustedInstanceData::kTaggedGlobalsBufferOffset as u16,
        WasmTrustedInstanceData::kImportedMutableGlobalsBuffersOffset as u16,
        WasmTrustedInstanceData::kImportedMutableGlobalsOffsetsOffset as u16,
        WasmTrustedInstanceData::kTablesOffset as u16,
        WasmTrustedInstanceData::kFuncRefsOffset as u16,
        WasmTrustedInstanceData::kManagedObjectMapsOffset as u16,
        WasmTrustedInstanceData::kFeedbackVectorsOffset as u16,
        WasmTrustedInstanceData::kWellKnownImportsOffset as u16,
        WasmTrustedInstanceData::kElementSegmentsOffset as u16,
    ],
});

pub static WasmTrustedInstanceData_kTaggedFieldNames: rt::Const<array_const_i8_ptr_13> =
    rt::Const::new(array_const_i8_ptr_13 {
        __elems_: [
            c"instance_object".as_ptr(),
            c"native_context".as_ptr(),
            c"memory_objects".as_ptr(),
            c"untagged_globals_buffer".as_ptr(),
            c"tagged_globals_buffer".as_ptr(),
            c"imported_mutable_globals_buffers".as_ptr(),
            c"imported_mutable_globals_offsets".as_ptr(),
            c"tables".as_ptr(),
            c"func_refs".as_ptr(),
            c"managed_object_maps".as_ptr(),
            c"feedback_vectors".as_ptr(),
            c"well_known_imports".as_ptr(),
            c"element_segments".as_ptr(),
        ],
    });

pub static WasmTrustedInstanceData_kProtectedFieldOffsets: rt::Const<array_u16_8> = rt::Const::new(array_u16_8 {
    __elems_: [
        WasmTrustedInstanceData::kProtectedMemoryBasesAndSizesOffset as u16,
        WasmTrustedInstanceData::kProtectedSharedMemoryBackingStoresOffset as u16,
        WasmTrustedInstanceData::kProtectedDataSegmentsOffset as u16,
        WasmTrustedInstanceData::kProtectedDispatchTable0Offset as u16,
        WasmTrustedInstanceData::kProtectedDispatchTablesOffset as u16,
        WasmTrustedInstanceData::kProtectedDispatchTableForImportsOffset as u16,
        WasmTrustedInstanceData::kProtectedTagsTableOffset as u16,
        WasmTrustedInstanceData::kProtectedManagedNativeModuleOffset as u16,
    ],
});

pub static WasmTrustedInstanceData_kProtectedFieldNames: rt::Const<array_const_i8_ptr_8> =
    rt::Const::new(array_const_i8_ptr_8 {
        __elems_: [
            c"memory_bases_and_sizes".as_ptr(),
            c"shared_memory_backing_stores".as_ptr(),
            c"data_segments".as_ptr(),
            c"dispatch_table0".as_ptr(),
            c"dispatch_tables".as_ptr(),
            c"dispatch_table_for_imports".as_ptr(),
            c"tags_table".as_ptr(),
            c"managed_native_module".as_ptr(),
        ],
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInstanceObject {
    pub base: JSObject,
    pub trusted_data_: TrustedPointerMember_WasmTrustedInstanceData_4_4,
    pub module_object_: TaggedMember_WasmModuleObject,
    pub exports_object_: TaggedMember_JSObject,
}

impl WasmInstanceObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTagObject {
    pub base: JSObject,
    pub tag_: TaggedMember_HeapObject,
    pub canonical_type_index_: TaggedMember_Smi,
    pub trusted_data_: TrustedPointerMember_WasmTrustedInstanceData_4_4,
}

impl WasmTagObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

// Off-heap data object owned by a WasmDispatchTable. Owns the {shared_ptr}s
// which manage the lifetimes of the {WasmWrapperHandle}s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableData {
    pub wrappers_: unordered_map_i32_shared_ptr_WasmWrapperHandle,
}

impl WasmDispatchTableData {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrappers_: unordered_map_i32_shared_ptr_WasmWrapperHandle::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_i32_shared_ptr_WasmWrapperHandle::dtor(&raw mut (*this).wrappers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTable {
    pub base: ExposedTrustedObject,
}

// Indicate whether we are modifying an existing entry (for which we might
// have to update the ref count), or if we are initializing a slot for the
// first time (in which case we should not read the uninitialized memory).
pub type WasmDispatchTable_NewOrExistingEntry = bool;
impl WasmDispatchTable {
    pub const kNewEntry: WasmDispatchTable_NewOrExistingEntry = false;
    pub const kExistingEntry: WasmDispatchTable_NewOrExistingEntry = true;

    pub const kLengthOffset: usize = size_of::<ExposedTrustedObject>();

    pub const kCapacityOffset: usize = Self::kLengthOffset + kUInt32Size as usize;

    pub const kProtectedOffheapDataOffset: usize = Self::kCapacityOffset + kUInt32Size as usize;

    pub const kProtectedUsesOffset: usize = Self::kProtectedOffheapDataOffset + kTaggedSize as usize;

    pub const kTableTypeOffset: usize = Self::kProtectedUsesOffset + kTaggedSize as usize;

    pub const kPaddingSize: usize = 0;

    pub const kEntriesOffset: usize = Self::kTableTypeOffset + kUInt32Size as usize + Self::kPaddingSize;

    // - sig (canonical type index == uint32_t),
    // - implicit_arg (protected pointer, tagged sized).
    pub const kTargetBias: usize = 0;

    pub const kSigBias: usize = Self::kTargetBias + kUInt32Size as usize;

    pub const kImplicitArgBias: usize = Self::kSigBias + kUInt32Size as usize;

    pub const kEntrySize: usize = Self::kImplicitArgBias + kTaggedSize as usize;

    // The total byte size must still fit in an integer.
    pub const kMaxLength: i32 = ((kMaxInt as usize - Self::kEntriesOffset) / Self::kEntrySize) as i32;

    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        Self::kEntriesOffset.wrapping_add((length as usize).wrapping_mul(Self::kEntrySize)) as i32
    }

    #[inline]
    pub unsafe fn OffsetOf(index: i32) -> i32 { Self::SizeFor(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTableForImports {
    pub base: TrustedObject,
}

impl WasmDispatchTableForImports {
    pub const kLengthOffset: usize = size_of::<TrustedObject>();

    pub const kPaddingSize: usize = 0;

    pub const kProtectedOffheapDataOffset: usize = Self::kLengthOffset + kUInt32Size as usize + Self::kPaddingSize;

    pub const kEntriesOffset: usize = Self::kProtectedOffheapDataOffset + kTaggedSize as usize;

    // - implicit_arg (protected pointer, tagged sized).
    pub const kTargetBias: usize = 0;

    pub const kEntryPaddingSize: usize = 0;

    pub const kImplicitArgBias: usize = Self::kTargetBias + Self::kEntryPaddingSize + kUInt32Size as usize;

    pub const kEntrySize: usize = Self::kImplicitArgBias + kTaggedSize as usize;

    // The total byte size must still fit in an integer.
    pub const kMaxLength: i32 = ((kMaxInt as usize - Self::kEntriesOffset) / Self::kEntrySize) as i32;

    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        Self::kEntriesOffset.wrapping_add((length as usize).wrapping_mul(Self::kEntrySize)) as i32
    }

    #[inline]
    pub unsafe fn OffsetOf(index: i32) -> i32 { Self::SizeFor(index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExceptionPackage {
    pub base: JSObject,
}

// In-object fields.
pub type WasmExceptionPackage_Enum = u32;
impl WasmExceptionPackage {
    pub const kTagIndex: WasmExceptionPackage_Enum = 0;
    pub const kValuesIndex: WasmExceptionPackage_Enum = 1;
    pub const kInObjectFieldCount: WasmExceptionPackage_Enum = 2;

    pub const kSize: i32 = JSObject::kHeaderSize + kTaggedSize * Self::kInObjectFieldCount as i32;
}

// A Wasm function that is wrapped and exported to JavaScript.
// Representation of WebAssembly.Function JavaScript-level object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunction {
    pub base: JSFunction,
}

// An external function exposed to Wasm via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunction {
    pub base: JSFunction,
}

// Any external function that can be imported/exported in modules. This abstract
// class just dispatches to the following concrete classes:
//  - {WasmExportedFunction}: A proper Wasm function exported from a module.
//  - {WasmCapiFunction}: A function constructed via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExternalFunction {
    pub base: JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionData {
    pub base: ExposedTrustedObject,
    pub func_ref_: TaggedMember_WasmFuncRef,
    pub js_promise_flags_: TaggedMember_Smi,
    pub protected_internal_: TaggedMember_c9c0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunctionData {
    pub base: WasmFunctionData,
    pub protected_instance_data_: TaggedMember_39a5,
    pub function_index_: TaggedMember_Smi,
    pub wrapper_budget_: TaggedMember_Cell,
    pub packed_args_size_: TaggedMember_Smi,
    pub c_wrapper_code_: CodePointerMember,
}

impl WasmExportedFunctionData {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportData {
    pub base: TrustedObject,
    pub protected_importing_instance_data_: TaggedMember_39a5,
    pub native_context_: TaggedMember_NativeContext,
    pub callable_: TaggedMember_Union_JSReceiver_Undefined,
    pub wrapper_budget_: TaggedMember_Cell,
    pub sig_: UnalignedValueMember_usize,
    pub bit_field_: u32,
}

impl WasmImportData {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInternalFunction {
    pub base: ExposedTrustedObject,
    pub protected_implicit_arg_: TaggedMember_2772,
    pub external_: TaggedMember_Union_JSFunction_Undefined,
    pub function_index_: TaggedMember_Smi,
    pub call_target_: WasmCodePointer,
    pub sig_: UnalignedValueMember_usize,
}

impl WasmInternalFunction {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRef {
    pub base: HeapObject,
    pub trusted_internal_: TrustedPointerMember_WasmInternalFunction_3_3,
}

impl WasmFuncRef {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunctionData {
    pub base: WasmFunctionData,
    pub embedder_data_: TaggedMember_CppGCManagedBase,
}

impl WasmCapiFunctionData {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmResumeData {
    pub base: HeapObject,
    pub trusted_suspender_: TrustedPointerMember_WasmSuspenderObject_6_6,
    pub on_resume_: TaggedMember_Smi,
}

impl WasmResumeData {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmScript {
    pub _empty: u8,
}

impl WasmScript {
    // Position used for storing "on entry" breakpoints (a.k.a. instrumentation
    // breakpoints). This would be an illegal position for any other breakpoint.
    pub const kOnEntryBreakpointPosition: i32 = -1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExceptionTag {
    pub base: Struct,
    pub index_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypeInfo {
    pub base: HeapObject,
    pub canonical_type_: u32,
    pub canonical_element_type_: u32,
    pub supertypes_length_: TaggedMember_Smi,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl WasmTypeInfo {
    #[inline]
    pub unsafe fn supertypes_const(this: *const Self) -> *const [TaggedMember_Object; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn supertypes(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    pub const kSupertypesOffset: i32 = 16;

    #[inline]
    pub unsafe fn SizeFor(supertypes_length: i32) -> i32 {
        Self::kSupertypesOffset.wrapping_add(supertypes_length.wrapping_mul(kTaggedSize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmObject {
    pub base: JSReceiver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStruct {
    pub base: WasmObject,
}

impl WasmStruct {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    #[inline]
    pub unsafe fn Size(type_: *const StructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        Self::kHeaderSize
            .wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
            .max(Heap::kMinObjectSizeInTaggedWords * kTaggedSize)
    }

    #[inline]
    pub unsafe fn Size_CanonicalStructType_ptr(type_: *const CanonicalStructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        Self::kHeaderSize
            .wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
            .max(Heap::kMinObjectSizeInTaggedWords * kTaggedSize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMap {
    pub base: Map,
    pub js_wrapper_: TaggedMember_Union_WasmCustomMapWrapper_Null,
    // To save memory, we could store the NativeContext in the {js_wrapper} field
    // before allocating the wrapper, but that would make checking for the
    // wrapper's presence more expensive.
    // We currently also need the NC for prototype chain validity cells.
    // TODO(jkummerow): Find a more elegant solution.
    pub native_context_for_wrapper_: TaggedMember_NativeContext,
}

impl WasmCustomMap {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

impl WasmStruct {
    #[inline]
    pub unsafe fn FieldOffset(type_: *const StructType, field_index: i32) -> i32 {
        let header_size: i32 = if StructTypeBase::is_descriptor(type_ as *const StructTypeBase)
            && (*v8_flags.p()).wasm_merged_descriptors.to_bool()
        {
            WasmCustomMap::kHeaderSize
        } else {
            Self::kHeaderSize
        };
        (header_size as u32)
            .wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, field_index as u32))
            as i32
    }
}

impl WasmCustomMap {
    #[inline]
    pub unsafe fn Size(type_: *const StructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        Self::kHeaderSize.wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
    }

    #[inline]
    pub unsafe fn Size_CanonicalStructType_ptr(type_: *const CanonicalStructType) -> i32 {
        // Object size must fit into a Smi (because of runtime functions), and its
        // computation must not overflow.
        Self::kHeaderSize.wrapping_add(StructTypeBase::total_fields_size(type_ as *const StructTypeBase) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCustomMapWrapper {
    pub base: JSObject,
    pub wrapped_: TaggedMember_WasmCustomMap,
}

impl WasmCustomMapWrapper {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmArray {
    pub base: WasmObject,
    pub length_: u32,
}

impl WasmArray {
    #[inline]
    pub unsafe fn MaxLength_ArrayType_ptr(type_: *const ArrayType) -> i32 {
        Self::MaxLength((*type_).element_type().base.value_kind_size() as u32)
    }

    #[inline]
    pub unsafe fn HeaderSize(is_shared: SharedFlag) -> i32 {
        (if *SharedFlag::to_bool_ref(&raw const is_shared) {
            RoundUp_i32(size_of::<Self>() as i32, kDoubleSize as isize) as usize
        } else {
            size_of::<Self>()
        }) as i32
    }

    #[inline]
    pub unsafe fn MaxLength(element_size_bytes: u32) -> i32 {
        // The total object size must fit into a Smi, for filler objects. To make
        // the behavior of Wasm programs independent from the Smi configuration,
        // we hard-code the smaller of the two supported ranges. We use the larger
        // shared header size so that the maximum length is independent of
        // sharedness.
        RoundDown_u32(
            rt::div(
                (PlatformSmiTagging::kSmiMaxValue as i32)
                    .wrapping_sub(Self::HeaderSize(SharedFlag::base_new_bool_ref_758fd(true))) as u32,
                element_size_bytes,
            ),
            kTaggedSize as isize,
        ) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspenderObject {
    pub base: ExposedTrustedObject,
    pub stack_: UnalignedValueMember_usize,
    pub parent_: TaggedMember_2e87,
    pub promise_: TaggedMember_Union_JSPromise_Undefined,
    pub resume_: TaggedMember_JSObjectOrUndefined,
    pub reject_: TaggedMember_JSObjectOrUndefined,
}

impl WasmSuspenderObject {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSuspendingObject {
    pub base: JSObject,
    pub callable_: TaggedMember_JSReceiver,
}

impl WasmSuspendingObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmContinuationObject {
    pub base: HeapObject,
    pub stack_obj_: TaggedMember_WasmStackObject,
}

impl WasmContinuationObject {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackObject {
    pub base: HeapObject,
    pub stack_: ExternalPointerMember_96_96,
}

impl WasmStackObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFastApiCallData {
    pub base: HeapObject,
    pub signature_: TaggedMember_HeapObject,
    pub callback_data_: TaggedMember_Object,
    pub cached_map_: TaggedMember_Union_Null_Weak_Map,
}

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringViewIter {
    pub base: HeapObject,
    pub string_: TaggedMember_String_,
    pub offset_: u32,
}

impl WasmStringViewIter {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmNull {
    pub base: HeapObject,
}

impl WasmNull {
    // TODO(manoskouk): Make it smaller if able and needed.
    pub const kSize: i32 = 64 * KB;
}

pub type UnshareStringsMode = bool;
pub const kKeepSharedStrings: UnshareStringsMode = false;
pub const kUnshareStrings: UnshareStringsMode = true;
