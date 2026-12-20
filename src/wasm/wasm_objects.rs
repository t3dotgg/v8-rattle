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

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{KB, PlatformSmiTagging, TagRange, kHeapObjectTag, kNullAddress};
use crate::include::v8_maybe::v8_Nothing_135_f3b17;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::any_of::any_of_b349;
use crate::lib::__algorithm::clamp::clamp_u32;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__algorithm::min::min_usize;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__fwd::span::dynamic_extent;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_ResizableFlag, optional_shared_ptr_WasmWrapperHandle};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_WasmDataSegment, vector_WasmFunction, vector_WasmMemory};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, unordered_map_i32_shared_ptr_WasmWrapperHandle};
use crate::opaque::{HasGuardRegionsTag, HeapObjectSizeTag, ResizableFlagTag, SharedFlagTag};
use crate::src::base::atomicops::{Acquire_Load_i32, Release_Store_i32};
use crate::src::base::bit_field::{BitField_DisposableStackState_0_1, DisposeHintBit, base_kShift_185f4, base_kShift_41d33};
use crate::src::base::bounds::{IsInBounds_u32, IsInBounds_usize};
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, CmpNEImpl_usize_usize, FatalNoSecurityImpact,
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_i32_455_c5fa3,
    kUnimplementedCodeMessage,
};
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::base::memory::{
    Memory, ReadUnalignedValue_Simd128, base_ReadUnalignedValue_usize_28_77a81,
    base_WriteUnalignedValue_usize_T_53_e5471,
};
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_b5b25};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::signature::Signature;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, AllocationType, PtrComprCageBase, WasmCodePointer, allocation_type, kAdapt,
    kDontThrow, kDoubleSize, kMaxInt, kObjectAlignmentBits, kPointerAlignmentMask, kReleaseStore, kSystemPointerSize,
    kTaggedAligned, kTaggedSize, kUInt32Size, kUInt8Size, new_js_object_type, store_origin,
};
use crate::src::common::message_template::message_template;
use crate::src::common::ptr_compr::{ReadMaybeUnalignedValue, WriteMaybeUnalignedValue};
use crate::src::copies::base::logging::{
    CmpEQImpl_SharedFlag_ref_SharedFlag_ref, CmpLEImpl_u32_u32, CmpLTImpl_u32_u32, CmpLTImpl_u32_usize,
};
use crate::src::copies::base::macros::{RoundDown_u32, RoundUp_i32};
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_FixedUInt32Array, DirectHandle_JSPrototype, DirectHandle_Union_ByteArray_FixedArray,
    direct_handle_Object, direct_handle_Smi, internal_direct_handle_T_Isolate_ptr_140_2837b,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_direct_handle_T_Isolate_ptr_140_b792d,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandle_Union_ByteArray_FixedArray, MaybeObjectDirectHandle, kNullMaybeHandle,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::numbers::conversions::{FastD2I, FastI2D, IsMinusZero};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::backing_store::{BackingStore, GlobalBackingStoreRegistry, GrowMode, grow_mode, wasm_memory_flag};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, CheckedCast_1ea2, CheckedCast_Smi_Object_Tagged,
    CheckedCast_WasmFuncRef_Object_Tagged, CheckedCast_WasmImportData_a3c9,
    CheckedCast_WasmInstanceObject_Object_Tagged, Is_WasmImportData_Object, TrustedCast_Tagged_HeapObject,
    TryCast_JSArrayBuffer_b885, TryCast_WasmImportData_f5a7, TryCast_d8c6, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_c6a5f,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
    internal_TrustedCast_T_SourceLocation_390_30c0d, internal_TrustedCast_T_SourceLocation_390_44d53,
    internal_TrustedCast_T_SourceLocation_390_8b37f, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
    internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{
    FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TaggedArrayBase_0a70, TaggedArrayBase_FixedArray_Object,
    TaggedArrayBase_a8fc, TrustedFixedArray, WeakArrayList, kDefaultMode,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{
    ByteArray, FixedIntegerArrayBase, PrimitiveArrayBase_ByteArray_u8, TrustedByteArray, TrustedFixedAddressArray,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsHeapNumber, IsJSFunction, IsJSReceiver_Tagged_HeapObject, IsString, IsTuple2,
    IsWasmArray, IsWasmCustomMap, IsWasmCustomMapWrapper, IsWasmFuncRef, IsWasmStruct, IsWasmTrustedInstanceData,
};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase, CppGCManaged_Ptr, TrustedManaged, TypeIdForManaged};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::{IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SharedObjectConditionalSafePublishGuard, UPDATE_WRITE_BARRIER, WriteBarrierMode,
    kVariableSizeSentinel,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{
    IsNull, IsNull_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject, IsWasmNull,
};
use crate::src::objects::pod_array::{PodArrayBase, TrustedPodArray};
use crate::src::objects::property_details::FROZEN;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::TrustedPointerSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::{Struct, Tuple2};
use crate::src::objects::tagged::{
    MakeWeak, ReadOnly, Tagged_7ba8, Tagged_8a87, Tagged_8d14, Tagged_CppGCManaged_BackingStore,
    Tagged_CppGCManaged_NativeModule, Tagged_FixedUInt32Array, Tagged_HeapObject, Tagged_JSObjectOrUndefined,
    Tagged_MaybeObject, Tagged_Object, Tagged_TrustedManaged_NativeModule, Tagged_TrustedPodArray_WireBytesRef,
    Tagged_Union_ByteArray_FixedArray, Tagged_Union_JSArrayBuffer_Undefined, Tagged_Union_JSFunction_Undefined,
    Tagged_Union_JSPromise_Undefined, Tagged_Union_JSReceiver_Undefined, Tagged_Union_Null_Weak_Map,
    Tagged_Union_Smi_TrustedObject, Tagged_Union_WasmCustomMapWrapper_Null, internal_Tagged_351e1,
    internal_Tagged_c3d49,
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
    UnalignedValueMember,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::{ExposedTrustedObject, TrustedObject};
use crate::src::objects::union::{
    JSAny, Union_Smi_5528, Union_Smi_HeapNumber_BigInt_Undefined, Union_Smi_Undefined_HeapNumber_BigInt,
    internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::external_pointer::internal_ExternalPointerMember_b9afb;
use crate::src::sandbox::isolate::{GetCurrentIsolateForSandbox, IsolateForSandbox};
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::src::sandbox::trusted_pointer::TrustedPointerMember;
use crate::src::sandbox::trusted_pointer_tag::{
    kWasmDispatchTableTrustedPointerTag, kWasmSuspenderTrustedPointerTag, kWasmTrustedInstanceDataTrustedPointerTag,
};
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
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, ImportWrapperCacheKey_Hash};
use crate::src::wasm::wasm_limits::{max_mem32_bytes, max_mem64_bytes};
use crate::src::wasm::wasm_module::{
    AddressType, LazilyGeneratedNames, ModuleWireBytes, PrintSignature, TypeDefinition, WasmFunction, WasmGlobal,
    WasmMemory, WasmModule, WasmTag, WireBytesRef, address_type, kTrapHandler,
};
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperHandle};
use crate::third_party::fp16::src::include::fp16::fp16::fp16_ieee_to_fp32_value;
use rt::offset_of;

impl WasmModuleObject {
    /// WasmModuleObject
    #[inline]
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged_CppGCManaged_NativeModule {
        (*this).managed_native_module_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_managed_native_module(
        this: *mut Self,
        value: Tagged_CppGCManaged_NativeModule,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_NativeModule::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).managed_native_module_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn script(this: *const Self) -> internal_Tagged_c3d49<Script, Tagged_HeapObject> {
        (*this).script_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_script(
        this: *mut Self,
        value: internal_Tagged_c3d49<Script, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Script::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).script_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_module(this: *mut Self) -> CppGCManaged_Ptr<NativeModule> {
        CppGCManaged::<NativeModule>::ptr::<{ TypeIdForManaged::<NativeModule>::internal_value_51f52 }>(
            Self::managed_native_module(this).op_arrow(),
        )
    }
}

impl WasmMemoryObject {
    /// WasmMemoryObject
    #[inline]
    pub unsafe fn array_buffer(this: *const Self) -> Tagged_Union_JSArrayBuffer_Undefined {
        (*this).array_buffer_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_array_buffer(
        this: *mut Self,
        value: Tagged_Union_JSArrayBuffer_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_JSArrayBuffer_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).array_buffer_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_backing_store(this: *const Self) -> Tagged_CppGCManaged_BackingStore {
        (*this).managed_backing_store_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_managed_backing_store(
        this: *mut Self,
        value: Tagged_CppGCManaged_BackingStore,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManaged_BackingStore::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).managed_backing_store_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn maximum_pages(this: *const Self) -> i32 { (*this).maximum_pages_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_maximum_pages(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).maximum_pages_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn instances(this: *const Self) -> internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject> {
        (*this).instances_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_instances(
        this: *mut Self,
        value: internal_Tagged_c3d49<WeakArrayList, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_WeakArrayList::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).instances_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn address_type(this: *const Self) -> AddressType { (*this).address_type_ }

    #[inline]
    pub unsafe fn set_address_type(this: *mut Self, value: AddressType) { (*this).address_type_ = value; }

    #[inline]
    pub unsafe fn backing_store(this: *const Self) -> CppGCManaged_Ptr<BackingStore> {
        CppGCManaged::<BackingStore>::ptr::<{ TypeIdForManaged::<BackingStore>::internal_value_5c5bd }>(
            Self::managed_backing_store(this).op_arrow(),
        )
    }
}

impl WasmGlobalObject {
    /// WasmGlobalObject
    #[inline]
    pub unsafe fn buffer(this: *const Self) -> Tagged_Union_ByteArray_FixedArray {
        (*this).buffer_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_buffer(this: *mut Self, value: Tagged_Union_ByteArray_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_Union_ByteArray_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).buffer_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).raw_type_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).offset_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_mutable(this: *const Self) -> i32 { (*this).is_mutable_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_is_mutable(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).is_mutable_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn trusted_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw mut (*this).trusted_data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember::<WasmTrustedInstanceData>::is_empty(&raw const (*this).trusted_data_)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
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
        rt::check!(type_.base.is_valid(), V8_Fatal, c"type.is_valid()");
        type_
    }

    #[inline]
    pub unsafe fn set_unsafe_type(this: *mut Self, value: ValueType) {
        Self::set_raw_type(this, value.base.raw_bit_field() as i32);
    }

    #[inline]
    pub unsafe fn GetI32(this: *const Self) -> i32 {
        base_ReadUnalignedValue_usize_28_77a81::<i32>(Self::storage(this))
    }

    #[inline]
    pub unsafe fn GetI64(this: *const Self) -> isize {
        base_ReadUnalignedValue_usize_28_77a81::<isize>(Self::storage(this))
    }

    #[inline]
    pub unsafe fn GetF32(this: *const Self) -> f32 {
        base_ReadUnalignedValue_usize_28_77a81::<f32>(Self::storage(this))
    }

    #[inline]
    pub unsafe fn GetF64(this: *const Self) -> f64 {
        base_ReadUnalignedValue_usize_28_77a81::<f64>(Self::storage(this))
    }

    #[inline]
    pub unsafe fn GetS128RawBytes(this: *const Self) -> *mut u8 { Self::storage(this) as *mut u8 }

    #[inline]
    pub unsafe fn GetRef(this: *const Self) -> DirectHandle<Object> {
        // We use this getter for externref, funcref, and stringref.
        direct_handle_Object(CompressedObjectSlot::new(Self::storage(this)).load(), Isolate::Current())
    }

    #[inline]
    pub unsafe fn SetI32(this: *mut Self, value: i32) {
        base_WriteUnalignedValue_usize_T_53_e5471::<i32>(Self::storage(this), value);
    }

    #[inline]
    pub unsafe fn SetI64(this: *mut Self, value: isize) {
        base_WriteUnalignedValue_usize_T_53_e5471::<isize>(Self::storage(this), value);
    }

    #[inline]
    pub unsafe fn SetF32(this: *mut Self, value: f32) {
        base_WriteUnalignedValue_usize_T_53_e5471::<f32>(Self::storage(this), value);
    }

    #[inline]
    pub unsafe fn SetF64(this: *mut Self, value: f64) {
        base_WriteUnalignedValue_usize_T_53_e5471::<f64>(Self::storage(this), value);
    }

    /// {value} must be an object in Wasm representation.
    #[inline]
    pub unsafe fn SetRef(this: *mut Self, value: DirectHandle<Object>) {
        let slot = CompressedMaybeObjectSlot::new(Self::storage(this));
        // Use relaxed store (like `FixedArray::set`) to avoid races with concurrent
        // marking.
        slot.Relaxed_Store(Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(
            value.internal_op_deref_const_1a7e3(),
        ));
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            Self::buffer(this).base,
            slot,
            value.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns a raw pointer into the buffer where this global's value is stored.
    #[inline]
    pub unsafe fn storage(this: *const Self) -> usize {
        // Quick verification that the returned pointer is within the buffer's data.
        HeapObject::ptr(Self::buffer(this).base.op_arrow()).wrapping_add(Self::offset(this) as usize)
    }
}

impl WasmTrustedInstanceData {
    // WasmTrustedInstanceData

    #[inline]
    pub unsafe fn set_memory0_start(this: *mut Self, value: *mut u8) {
        // WasmTrustedInstanceData

        WriteMaybeUnalignedValue::<*mut u8>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kMemory0StartOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    /// For unshared memory, stores the byte size directly. For shared memory,
    /// stores the address of the atomic byte length (std::atomic<size_t>*).
    #[inline]
    pub unsafe fn set_memory0_size_or_address(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kMemory0SizeOrAddressOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn managed_native_module(this: *const Self) -> Tagged_TrustedManaged_NativeModule {
        TrustedObject::ReadProtectedPointerField::<TrustedManaged<NativeModule>>(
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
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<NativeModule>,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedManagedNativeModuleOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<NativeModule>,
            >(value),
            mode,
        );
    }

    /// `imported_mutable_globals_buffers`: Stores (per imported mutable global)
    /// the `FixedArray` (for ref-typed globals) or `ByteArray` (non-ref) that
    /// stores the global's value (similar to `WasmGlobalObject::buffer`).
    /// TODO(clemensb): Merge this with `imported_mutable_globals_offsets` into a
    /// single data structure (for faster access).
    #[inline]
    pub unsafe fn imported_mutable_globals_buffers(
        this: *const Self,
    ) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_16::internal_load_Tagged_HeapObject_i32_bc127::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_imported_mutable_globals_buffers(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_16::store::<16>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kImportedMutableGlobalsBuffersOffset as i32,
            ),
            value,
            mode,
        );
    }

    /// `imported_mutable_globals`: Stores the offset of the global's value in the
    /// buffer stored in `imported_mutable_globals_buffers` (similar to
    /// `WasmGlobalObject::offset`).
    /// This offset is shifted and scaled to be used in generated code as a direct
    /// offset from the buffer's (tagged, uncompressed) pointer.
    #[inline]
    pub unsafe fn imported_mutable_globals_offsets(this: *const Self) -> Tagged_FixedUInt32Array {
        TaggedField_FixedUInt32Array_20::internal_load_Tagged_HeapObject_i32_bc127::<20>(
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
        TaggedField_FixedUInt32Array_20::store::<20>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedIntegerArrayBase<u32, ByteArray>>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kImportedMutableGlobalsOffsetsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_jump_table_start(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kJumpTableStartOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_hook_on_function_call_address(this: *mut Self, value: usize) {
        WriteMaybeUnalignedValue::<usize>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kHookOnFunctionCallAddressOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn set_tiering_budget_array(
        this: *mut Self,
        value: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    ) {
        WriteMaybeUnalignedValue::<*mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kTieringBudgetArrayOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn tiering_budget_array(
        this: *const Self,
    ) -> *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
        ReadMaybeUnalignedValue::<*mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kTieringBudgetArrayOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
        )
    }

    #[inline]
    pub unsafe fn memory_bases_and_sizes(
        this: *const Self,
    ) -> internal_Tagged_c3d49<TrustedFixedAddressArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<TrustedFixedAddressArray>(
            &raw const (*this).base.base,
            Self::kProtectedMemoryBasesAndSizesOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_memory_bases_and_sizes(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedFixedAddressArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedMemoryBasesAndSizesOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedFixedAddressArray,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedMemoryBasesAndSizesOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedFixedAddressArray,
            >(value),
            mode,
        );
    }

    /// Indexed by memory index: holds a TrustedManaged<BackingStore> for each
    /// shared memory (and Smi::zero() for non-shared memories) to keep the
    /// BackingStore and its atomic byte_length_ (referenced by
    /// memory0_size_or_address and memory_bases_and_sizes) alive from trusted
    /// space. Empty if the module has no shared memories.
    #[inline]
    pub unsafe fn set_shared_memory_backing_stores(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedSharedMemoryBackingStoresOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<ProtectedFixedArray>(
                value,
            ),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedSharedMemoryBackingStoresOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<ProtectedFixedArray>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn shared_memory_backing_stores(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<ProtectedFixedArray>(
            &raw const (*this).base.base,
            Self::kProtectedSharedMemoryBackingStoresOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn data_segments(this: *const Self) -> Tagged_TrustedPodArray_WireBytesRef {
        TrustedObject::ReadProtectedPointerField::<TrustedPodArray<WireBytesRef>>(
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
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedPodArray<WireBytesRef>,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDataSegmentsOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedPodArray<WireBytesRef>,
            >(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn element_segments(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_76::internal_load_Tagged_HeapObject_i32_bc127::<76>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_element_segments(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_76::store::<76>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kElementSegmentsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_break_on_entry(this: *mut Self, value: u8) {
        WriteMaybeUnalignedValue::<u8>(
            HeapObject::ptr(&raw const (*this).base.base.base)
                .wrapping_add(Self::kBreakOnEntryOffset as usize)
                .wrapping_sub(kHeapObjectTag as usize),
            value,
        );
    }

    #[inline]
    pub unsafe fn has_instance_object(this: *const Self) -> bool {
        let value = TaggedField_Object_80::internal_load_Tagged_HeapObject_i32_bd42d::<80>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        );
        !IsUndefined(value)
    }

    #[inline]
    pub unsafe fn instance_object(this: *const Self) -> internal_Tagged_c3d49<WasmInstanceObject, Tagged_HeapObject> {
        TaggedField_WasmInstanceObject_80::internal_load_Tagged_HeapObject_i32_bc127::<80>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_instance_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmInstanceObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_WasmInstanceObject_80::store::<80>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<WasmInstanceObject>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kInstanceObjectOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        TaggedField_NativeContext_84::internal_load_Tagged_HeapObject_i32_bc127::<84>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_native_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_NativeContext_84::store::<84>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<NativeContext>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kNativeContextOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn memory_objects(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_88::internal_load_Tagged_HeapObject_i32_bc127::<88>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_memory_objects(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_88::store::<88>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kMemoryObjectsOffset as i32,
            ),
            value,
            mode,
        );
    }

    /// `untagged_globals_buffer`: Storage for non-ref globals.
    #[inline]
    pub unsafe fn set_untagged_globals_buffer(
        this: *mut Self,
        value: internal_Tagged_c3d49<ByteArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_ByteArray_92::store::<92>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<ByteArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kUntaggedGlobalsBufferOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn untagged_globals_buffer(this: *const Self) -> internal_Tagged_c3d49<ByteArray, Tagged_HeapObject> {
        TaggedField_ByteArray_92::internal_load_Tagged_HeapObject_i32_bc127::<92>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    /// `tagged_globals_buffer`: Storage for ref-typed globals.
    #[inline]
    pub unsafe fn set_tagged_globals_buffer(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_96::store::<96>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kTaggedGlobalsBufferOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tagged_globals_buffer(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_96::internal_load_Tagged_HeapObject_i32_bc127::<96>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    /// tables: FixedArray of WasmTableObject.
    #[inline]
    pub unsafe fn set_tables(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_100::store::<100>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kTablesOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn tables(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_100::internal_load_Tagged_HeapObject_i32_bc127::<100>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn dispatch_table0(this: *const Self) -> internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<WasmDispatchTable>(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTable0Offset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table0(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTable0Offset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<WasmDispatchTable>(
                value,
            ),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTable0Offset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<WasmDispatchTable>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_tables(this: *const Self) -> internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<ProtectedFixedArray>(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTablesOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_tables(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTablesOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<ProtectedFixedArray>(
                value,
            ),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTablesOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<ProtectedFixedArray>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn dispatch_table_for_imports(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<WasmDispatchTableForImports>(
            &raw const (*this).base.base,
            Self::kProtectedDispatchTableForImportsOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_dispatch_table_for_imports(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedDispatchTableForImportsOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                WasmDispatchTableForImports,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedDispatchTableForImportsOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                WasmDispatchTableForImports,
            >(value),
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
    pub unsafe fn set_tags_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedTagsTableOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<TrustedFixedArray>(
                value,
            ),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedTagsTableOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<TrustedFixedArray>(
                value,
            ),
            mode,
        );
    }

    #[inline]
    pub unsafe fn tags_table(this: *const Self) -> internal_Tagged_c3d49<TrustedFixedArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<TrustedFixedArray>(
            &raw const (*this).base.base,
            Self::kProtectedTagsTableOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn func_refs(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_112::internal_load_Tagged_HeapObject_i32_bc127::<112>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_func_refs(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_112::store::<112>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kFuncRefsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn managed_object_maps(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_116::internal_load_Tagged_HeapObject_i32_bc127::<116>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_managed_object_maps(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_116::store::<116>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kManagedObjectMapsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn feedback_vectors(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_120::internal_load_Tagged_HeapObject_i32_bc127::<120>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_feedback_vectors(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_120::store::<120>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kFeedbackVectorsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_well_known_imports(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_FixedArray_124::store::<124>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::ForValue_Tagged_HeapObject::<FixedArray>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            HeapObject::RawMaybeWeakField(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject,
                Self::kWellKnownImportsOffset as i32,
            ),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn well_known_imports(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        TaggedField_FixedArray_124::internal_load_Tagged_HeapObject_i32_bc127::<124>(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn memory_object(
        this: *const Self,
        memory_index: i32,
    ) -> internal_Tagged_c3d49<WasmMemoryObject, Tagged_HeapObject> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmMemoryObject>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                Self::memory_objects(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                memory_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn memory_base(this: *const Self, memory_index: u32) -> *mut u8 {
        let bases_and_sizes_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedIntegerArrayBase::<
                usize,
                TrustedByteArray,
            >::internal_length_const_9d7e5(
                Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, V8_Fatal, c"bases_and_sizes_length % 2u == 0u");
        let _cmp = CmpLTImpl_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, V8_Fatal, c"memory_index < bases_and_sizes_length / 2u");
        FixedIntegerArrayBase::<usize, TrustedByteArray>::internal_get_u32_const_2f1a0(
            Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            2u32.wrapping_mul(memory_index),
        ) as *mut u8
    }

    #[inline]
    pub unsafe fn memory_size(this: *const Self, memory_index: u32) -> usize {
        let bases_and_sizes_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedIntegerArrayBase::<
                usize,
                TrustedByteArray,
            >::internal_length_const_9d7e5(
                Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(bases_and_sizes_length % 2, 0);
        rt::check!(_cmp, V8_Fatal, c"bases_and_sizes_length % 2u == 0u");
        let _cmp = CmpLTImpl_u32_u32(memory_index, bases_and_sizes_length / 2);
        rt::check!(_cmp, V8_Fatal, c"memory_index < bases_and_sizes_length / 2u");
        let size_or_address = FixedIntegerArrayBase::<usize, TrustedByteArray>::internal_get_u32_const_2f1a0(
            Self::memory_bases_and_sizes(this).op_arrow() as *const FixedIntegerArrayBase<usize, TrustedByteArray>,
            2u32.wrapping_mul(memory_index).wrapping_add(1),
        );
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
            &raw const (*vector_WasmMemory::op_index_const(
                &raw const (*Self::module(this)).memories,
                memory_index as usize,
            ))
            .is_shared,
        ) {
            if size_or_address == kNullAddress {
                return 0;
            }
            return __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*(size_or_address as *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>))
                    .base
                    .base,
                memory_order_seq_cst,
            );
        }
        size_or_address
    }

    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule {
        TrustedManaged::<NativeModule>::unsafe_raw(Self::managed_native_module(this).op_arrow())
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> internal_Tagged_c3d49<WasmModuleObject, Tagged_HeapObject> {
        WasmInstanceObject::module_object(Self::instance_object(this).op_arrow())
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *const WasmModule { NativeModule::module(Self::native_module(this)) }

    #[inline]
    pub unsafe fn dispatch_table(
        this: *const Self,
        i: u32,
    ) -> internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject> {
        if i == 0 {
            return Self::dispatch_table0(this);
        }
        internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, WasmDispatchTable>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                Self::dispatch_tables(this).op_arrow() as *const TaggedArrayBase_a8fc,
                i,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl WasmInstanceObject {
    /// WasmInstanceObject
    #[inline]
    pub unsafe fn trusted_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw mut (*this).trusted_data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn trusted_data_allow_unpublished(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        let obj = TrustedPointerSlot::Relaxed_Load_AllowUnpublished(
            &HeapObject::RawTrustedPointerField(
                &raw const (*this).base.base.base,
                offset_of!(Self, trusted_data_) as i32,
                TagRange::new(kWasmTrustedInstanceDataTrustedPointerTag),
            ),
            isolate,
        );
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmTrustedInstanceData>(
            obj,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn module_object(this: *const Self) -> internal_Tagged_c3d49<WasmModuleObject, Tagged_HeapObject> {
        (*this).module_object_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_module_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmModuleObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_WasmModuleObject::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).module_object_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn exports_object(this: *const Self) -> internal_Tagged_c3d49<JSObject, Tagged_HeapObject> {
        (*this).exports_object_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_exports_object(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSObject::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).exports_object_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl ImportedFunctionEntry {
    #[inline]
    pub unsafe fn new(importing_instance_data: DirectHandle<WasmTrustedInstanceData>, index: i32) -> Self {
        Self { importing_instance_data_: importing_instance_data, index_: index }
    }
}

impl WasmDispatchTable {
    // WasmDispatchTable

    /// TODO(jgruber): Spelled out (not PROTECTED_POINTER_ACCESSORS) because the
    /// macro expands to CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...),
    /// which is not valid on a V8_OBJECT / HeapObject holder. The macro
    /// needs a Tagged<T>-wrapped self; spell the accessors out until the barrier
    /// macro is updated.
    #[inline]
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged_7ba8 {
        TrustedObject::ReadProtectedPointerField::<TrustedManaged<WasmDispatchTableData>>(
            &raw const (*this).base.base,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(this: *mut Self, value: Tagged_7ba8, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedOffheapDataOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<WasmDispatchTableData>,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(
                &raw const (*this).base.base,
                Self::kProtectedOffheapDataOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<WasmDispatchTableData>,
            >(value),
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
    /// TODO(jgruber): See the WasmDispatchTable block above:
    /// PROTECTED_POINTER_ACCESSORS expands to
    /// CONDITIONAL_PROTECTED_POINTER_WRITE_BARRIER(this, ...) which does not
    /// work on a V8_OBJECT holder; spell the accessors out until the barrier
    /// macro is updated.
    #[inline]
    pub unsafe fn protected_offheap_data(this: *const Self) -> Tagged_7ba8 {
        TrustedObject::ReadProtectedPointerField::<TrustedManaged<WasmDispatchTableData>>(
            this as *const TrustedObject,
            Self::kProtectedOffheapDataOffset as i32,
        )
    }

    #[inline]
    pub unsafe fn set_protected_offheap_data(this: *mut Self, value: Tagged_7ba8, mode: WriteBarrierMode) {
        TrustedObject::WriteProtectedPointerField(
            this as *mut TrustedObject,
            Self::kProtectedOffheapDataOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<WasmDispatchTableData>,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(this as *const TrustedObject),
            TrustedObject::RawProtectedPointerField(
                this as *const TrustedObject,
                Self::kProtectedOffheapDataOffset as i32,
            ),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                TrustedManaged<WasmDispatchTableData>,
            >(value),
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
        TrustedManaged::<WasmDispatchTableData>::unsafe_raw(Self::protected_offheap_data(this).op_arrow())
    }
}

impl WasmDispatchTableForImports {
    #[inline]
    pub unsafe fn offheap_data(this: *const Self) -> *mut WasmDispatchTableData {
        if !Self::has_protected_offheap_data(this) {
            return std::ptr::null_mut::<WasmDispatchTableData>();
        }
        TrustedManaged::<WasmDispatchTableData>::unsafe_raw(Self::protected_offheap_data(this).op_arrow())
    }
}

impl WasmDispatchTable {
    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    pub unsafe fn protected_uses(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        TrustedObject::ReadProtectedPointerField::<ProtectedWeakFixedArray>(
            &raw const (*this).base.base,
            Self::kProtectedUsesOffset as i32,
        )
    }

    /// Stores all WasmTrustedInstanceData that refer to this WasmDispatchTable.
    #[inline]
    pub unsafe fn set_protected_uses(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedObject::WriteProtectedPointerField(
            &raw mut (*this).base.base,
            Self::kProtectedUsesOffset as i32,
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                ProtectedWeakFixedArray,
            >(value),
        );
        WriteBarrier::ForProtectedPointer(
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::new_T(&raw const (*this).base.base),
            TrustedObject::RawProtectedPointerField(&raw const (*this).base.base, Self::kProtectedUsesOffset as i32),
            internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_2b277::<
                ProtectedWeakFixedArray,
            >(value),
            mode,
        );
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn table_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::FromRawBitField(HeapObject::ReadField::<u32>(
            &raw const (*this).base.base.base,
            Self::kTableTypeOffset,
        ))
    }

    /// Stores the canonical type of the table.
    #[inline]
    pub unsafe fn set_table_type(this: *mut Self, type_: CanonicalValueType) {
        HeapObject::WriteField::<u32>(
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
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kLengthOffset)
    }
}

impl WasmDispatchTableForImports {
    /// The current length of this dispatch table. This is always <= the capacity.
    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base, Self::kLengthOffset)
    }
}

impl WasmDispatchTable {
    /// The current capacity. Can be bigger than the current length to allow for
    /// more efficient growing.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32 {
        HeapObject::ReadField::<i32>(&raw const (*this).base.base.base, Self::kCapacityOffset)
    }

    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> Tagged_Object {
        let implicit_arg = Tagged_Object::new_TaggedImpl_1_usize(
            TrustedObject::ReadProtectedPointerField::<TrustedObject>(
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
    /// {implicit_arg} will be a WasmImportData, a WasmTrustedInstanceData, or
    /// Smi::zero() (if the entry was cleared).
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self, index: i32) -> Tagged_Object {
        let implicit_arg = Tagged_Object::new_TaggedImpl_1_usize(
            TrustedObject::ReadProtectedPointerField::<TrustedObject>(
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
        WasmCodePointer::new_u32(HeapObject::ReadField::<u32>(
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
        WasmCodePointer::new_u32(HeapObject::ReadField::<u32>(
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
                index: HeapObject::ReadField::<u32>(
                    &raw const (*this).base.base.base,
                    (Self::OffsetOf(index) as usize).wrapping_add(Self::kSigBias),
                ),
            },
        }
    }
}

impl WasmImportData {
    // WasmImportData

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn importing_instance_data(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        (*this).protected_importing_instance_data_.internal_load_const_c9841()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn set_importing_instance_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_39a5::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).protected_importing_instance_data_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn has_importing_instance_data(this: *const Self) -> bool {
        !(*this).protected_importing_instance_data_.internal_load_const_c9841().base.is_null()
    }

    /// The instance data of the importing module. It is used to load memory
    /// start/size for fast API calls, and for tier-up of wasm-to-js wrappers.
    /// This field is null for C-API functions (WasmCapiFunctionData).
    #[inline]
    pub unsafe fn clear_importing_instance_data(this: *mut Self) {
        TaggedMember_39a5::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).protected_importing_instance_data_,
            &raw mut (*this).base.base,
            internal_Tagged_c3d49::<WasmTrustedInstanceData, Tagged_HeapObject>::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        (*this).native_context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_native_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NativeContext::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).native_context_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> Tagged_Union_JSReceiver_Undefined {
        (*this).callable_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_callable(this: *mut Self, value: Tagged_Union_JSReceiver_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSReceiver_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).callable_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_wrapper_budget(
        this: *mut Self,
        value: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Cell::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).wrapper_budget_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember::<usize, 8>::internal_value_const_7f954(&raw const (*this).sig_) as *const CanonicalSig
    }

    #[inline]
    pub unsafe fn set_sig(this: *mut Self, value: *const CanonicalSig) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).sig_, value as usize);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> u32 { (*this).bit_field_ }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: u32) { (*this).bit_field_ = value; }

    #[inline]
    pub unsafe fn suspend(this: *const Self) -> Suspend {
        BitField_DisposableStackState_0_1::base_decode_u32_94e85::<
            { BitField_DisposableStackState_0_1::base_kMask_87d7a },
            { base_kShift_185f4 },
        >(Self::bit_field(this))
    }

    #[inline]
    pub unsafe fn set_suspend(this: *mut Self, value: Suspend) {
        Self::set_bit_field(
            this,
            BitField_DisposableStackState_0_1::base_update_u32_T_5b0e5::<
                { BitField_DisposableStackState_0_1::base_kMask_87d7a },
                { base_kShift_185f4 },
            >(Self::bit_field(this), value),
        );
    }
}

impl WasmInternalFunction {
    // WasmInternalFunction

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
        TaggedMember_2772::ctor_AllocationWitness_ref_Tagged_8a87(
            &raw mut (*this).protected_implicit_arg_,
            witness,
            implicit_arg,
        );
        TaggedMember_Union_JSFunction_Undefined::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).external_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).function_index_,
            Smi::FromInt(function_index),
        );
        (*this).call_target_ = call_target;
        UnalignedValueMember::<usize, 8>::ctor(&raw mut (*this).sig_, sig as usize);
        ExposedTrustedObject::InitAndPublish(this as *mut ExposedTrustedObject, isolate);
    }

    /// This is the implicit first argument that must be passed along in the
    /// "instance" register when calling the given function. It is either the
    /// target instance data (for wasm functions), or a WasmImportData object (for
    /// non-wasm imports). For imported functions, this value equals the respective
    /// entry in the module's dispatch_table_for_imports.
    /// {implicit_arg} will be a WasmTrustedInstanceData or a WasmImportData.
    #[inline]
    pub unsafe fn implicit_arg(this: *const Self) -> Tagged_8a87 {
        (*this).protected_implicit_arg_.internal_load_const_58be2()
    }

    /// Returns the instance data associated with the implicit_arg.
    /// If the implicit_arg is a WasmTrustedInstanceData, it is returned directly.
    /// If it is a WasmImportData, its importing_instance_data is returned.
    #[inline]
    pub unsafe fn instance_data(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        let arg = internal_Tagged_c3d49::<TrustedObject, Tagged_HeapObject>::internal_new_T_768_847ed::<
            internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
        >(Self::implicit_arg(this));
        if IsWasmTrustedInstanceData(arg.base) {
            return internal_TrustedCast_T_SourceLocation_390_8b37f::<TrustedObject, WasmTrustedInstanceData>(
                arg,
                SourceLocation::CurrentIfDebug(),
            );
        }
        WasmImportData::importing_instance_data(
            internal_TrustedCast_T_SourceLocation_390_8b37f::<TrustedObject, WasmImportData>(
                arg,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn external(this: *const Self) -> Tagged_Union_JSFunction_Undefined {
        (*this).external_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_external(this: *mut Self, value: Tagged_Union_JSFunction_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSFunction_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).external_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// For exported Wasm functions: the function index in the defining module;
    /// {implicit_arg} is the {WasmTrustedInstanceData} of that defining module.
    /// For imported JS functions: the function index in the importing module;
    /// {implicit_arg} is a {WasmImportData} describing that importing module.
    /// For WasmCapiFunctions: -1.
    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 {
        (*this).function_index_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn sig(this: *const Self) -> *const CanonicalSig {
        UnalignedValueMember::<usize, 8>::internal_value_const_7f954(&raw const (*this).sig_) as *const CanonicalSig
    }

    /// The call target (a permanent `WasmCodePointer` table index).
    #[inline]
    pub unsafe fn call_target(this: *const Self) -> WasmCodePointer { (*this).call_target_ }
}

impl WasmFuncRef {
    /// WasmFuncRef
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        internal: internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject>,
        rtt: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        HeapObject::ctor_AllocationWitness_ref(this as *mut HeapObject, witness, rtt);
        TrustedPointerMember::<WasmInternalFunction>::internal_ctor_AllocationWitness_ref_Tagged_WasmInternalFuncti_4e04f(&raw mut (*this).trusted_internal_, witness, internal);
    }

    #[inline]
    pub unsafe fn internal(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject> {
        TrustedPointerMember::<WasmInternalFunction>::internal_load_IsolateForSandbox_const_69df5::<3>(
            &raw const (*this).trusted_internal_,
            isolate,
        )
    }
}

impl WasmFunctionData {
    /// WasmFunctionData
    #[inline]
    pub unsafe fn internal(this: *const Self) -> internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject> {
        (*this).protected_internal_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_internal(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmInternalFunction, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_c9c0::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).protected_internal_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject> {
        (*this).func_ref_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_func_ref(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_WasmFuncRef::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).func_ref_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn js_promise_flags(this: *const Self) -> i32 {
        (*this).js_promise_flags_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_js_promise_flags(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(&raw mut (*this).js_promise_flags_, Smi::FromInt(value));
    }
}

impl WasmExportedFunctionData {
    /// WasmExportedFunctionData
    #[inline]
    pub unsafe fn instance_data(
        this: *const Self,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        (*this).protected_instance_data_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_instance_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_39a5::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).protected_instance_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_wrapper_code(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        TrustedPointerMember::<Code>::internal_load_IsolateForSandbox_const_69df5::<13>(
            &raw const (*this).c_wrapper_code_,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_c_wrapper_code(
        this: *mut Self,
        value: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<Code>::internal_store_HeapObject_ptr_T_WriteBarrierMode_7faff::<13>(
            &raw mut (*this).c_wrapper_code_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 {
        (*this).function_index_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_function_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(&raw mut (*this).function_index_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn wrapper_budget(this: *const Self) -> internal_Tagged_c3d49<Cell, Tagged_HeapObject> {
        (*this).wrapper_budget_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_wrapper_budget(
        this: *mut Self,
        value: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Cell::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).wrapper_budget_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn packed_args_size(this: *const Self) -> i32 {
        (*this).packed_args_size_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_packed_args_size(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_no_write_barrier_Tagged_Smi(&raw mut (*this).packed_args_size_, Smi::FromInt(value));
    }

    #[inline]
    pub unsafe fn is_promising(this: *const Self) -> bool {
        DisposeHintBit::base_decode_u32_94e85::<{ DisposeHintBit::base_kMask_92288 }, { base_kShift_41d33 }>(
            WasmFunctionData::js_promise_flags(this as *const WasmFunctionData) as u32,
        ) == kPromise
    }
}

impl WasmCapiFunctionData {
    /// WasmCapiFunctionData
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn embedder_data(this: *const Self) -> internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject> {
        (*this).embedder_data_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_embedder_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<CppGCManagedBase, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_CppGCManagedBase::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).embedder_data_,
            &raw mut (*this).base.base.base.base,
            value,
            mode,
        );
    }
}

impl WasmExternalFunction {
    #[inline]
    pub unsafe fn func_ref(this: *const Self) -> internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject> {
        WasmFunctionData::func_ref(
            SharedFunctionInfo::wasm_function_data(JSFunction::shared(this as *const JSFunction).op_arrow()).op_arrow(),
        )
    }
}

impl WasmTypeInfo {
    /// WasmTypeInfo
    #[inline]
    pub unsafe fn canonical_type(this: *const Self) -> u32 { (*this).canonical_type_ }

    #[inline]
    pub unsafe fn set_canonical_type(this: *mut Self, value: u32) { (*this).canonical_type_ = value; }

    #[inline]
    pub unsafe fn canonical_element_type(this: *const Self) -> u32 { (*this).canonical_element_type_ }

    #[inline]
    pub unsafe fn set_canonical_element_type(this: *mut Self, value: u32) { (*this).canonical_element_type_ = value; }

    #[inline]
    pub unsafe fn supertypes_length(this: *const Self) -> i32 {
        (*this).supertypes_length_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_supertypes_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).supertypes_length_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn supertypes_i32(this: *const Self, i: i32) -> Tagged_Object {
        (*(Self::supertypes_const(this) as *const TaggedMember_Object).offset(i as isize)).internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn set_supertypes(this: *mut Self, i: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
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

    /// Only for WasmArrays.
    #[inline]
    pub unsafe fn element_type(this: *const Self) -> CanonicalValueType {
        CanonicalValueType::FromRawBitField(Self::canonical_element_type(this))
    }
}

impl WasmContinuationObject {
    #[inline]
    pub unsafe fn set_stack_obj(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmStackObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_WasmStackObject::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).stack_obj_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

impl WasmTableObject {
    /// WasmTableObject
    #[inline]
    pub unsafe fn entries(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).entries_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_entries(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).entries_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn current_length(this: *const Self) -> i32 {
        (*this).current_length_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_current_length(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).current_length_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn maximum_length(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Smi_HeapNumber_BigInt_Undefined, Tagged_Object> {
        (*this).maximum_length_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_maximum_length(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_HeapNumber_BigInt_Undefined, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_1eb5::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).maximum_length_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn raw_type(this: *const Self) -> i32 { (*this).raw_type_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_raw_type(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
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
    pub unsafe fn trusted_data(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_load_IsolateForSandbox_const_10bbf::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw const (*this).trusted_data_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw mut (*this).trusted_data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn has_trusted_data(this: *const Self) -> bool {
        !TrustedPointerMember::<WasmTrustedInstanceData>::is_empty(&raw const (*this).trusted_data_)
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
        );
    }

    #[inline]
    pub unsafe fn trusted_dispatch_table(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject> {
        TrustedPointerMember::<WasmDispatchTable>::internal_load_IsolateForSandbox_const_10bbf::<
            { kWasmDispatchTableTrustedPointerTag },
        >(&raw const (*this).trusted_dispatch_table_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_dispatch_table(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmDispatchTable>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmDispatchTableTrustedPointerTag },
        >(&raw mut (*this).trusted_dispatch_table_, &raw mut (*this).base.base.base, value, mode);
    }
}

impl WasmResumeData {
    /// WasmResumeData
    #[inline]
    pub unsafe fn trusted_suspender(
        this: *const Self,
        isolate: IsolateForSandbox,
    ) -> internal_Tagged_c3d49<WasmSuspenderObject, Tagged_HeapObject> {
        TrustedPointerMember::<WasmSuspenderObject>::internal_load_IsolateForSandbox_const_10bbf::<
            { kWasmSuspenderTrustedPointerTag },
        >(&raw const (*this).trusted_suspender_, isolate)
    }

    #[inline]
    pub unsafe fn set_trusted_suspender(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmSuspenderObject, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmSuspenderObject>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmSuspenderTrustedPointerTag },
        >(&raw mut (*this).trusted_suspender_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn on_resume(this: *const Self) -> i32 { (*this).on_resume_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn set_on_resume(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).on_resume_,
            this as *mut HeapObject,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        (*this).parent_.internal_load_const_c9841()
    }

    #[inline]
    pub unsafe fn set_parent(
        this: *mut Self,
        value: internal_Tagged_c3d49<Self, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_2e87::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).parent_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_parent(this: *const Self) -> bool { !(*this).parent_.internal_load_const_c9841().base.is_null() }

    #[inline]
    pub unsafe fn clear_parent(this: *mut Self) {
        TaggedMember_2e87::internal_store_HeapObject_ptr_T_WriteBarrierMode_ee807(
            &raw mut (*this).parent_,
            &raw mut (*this).base.base.base,
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new(),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn promise(this: *const Self) -> Tagged_Union_JSPromise_Undefined {
        (*this).promise_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_promise(this: *mut Self, value: Tagged_Union_JSPromise_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_JSPromise_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).promise_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn resume(this: *const Self) -> Tagged_JSObjectOrUndefined {
        (*this).resume_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_resume(this: *mut Self, value: Tagged_JSObjectOrUndefined, mode: WriteBarrierMode) {
        TaggedMember_JSObjectOrUndefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).resume_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_reject(this: *mut Self, value: Tagged_JSObjectOrUndefined, mode: WriteBarrierMode) {
        TaggedMember_JSObjectOrUndefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).reject_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl WasmTableObject {
    #[inline]
    pub unsafe fn type_(this: *mut Self, module: *const WasmModule) -> ValueType {
        let type_ = Self::unsafe_type(this);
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
        rt::check!(
            !module.is_null() && WasmModule::has_type(module, unsafe_.ref_index()),
            V8_Fatal,
            c"module != nullptr && module->has_type(unsafe.ref_index())"
        );
        WasmModule::canonical_type(module, unsafe_)
    }

    /// Use this when you don't care whether the type stored on the in-sandbox
    /// object might have been corrupted to contain an invalid type index.
    /// That implies that you can't even canonicalize the type!
    #[inline]
    pub unsafe fn unsafe_type(this: *mut Self) -> ValueType {
        // Various consumers of ValueKind (e.g. ValueKind::name()) use the raw enum
        // value as index into a global array. As such, if the index is corrupted
        // (which must be assumed, as it comes from within the sandbox), this can
        // lead to out-of-bounds reads outside the sandbox. While these are not
        // technically sandbox violations, we should still try to avoid them to keep
        // fuzzers happy. This SBXCHECK accomplishes that.
        let type_ = ValueType::FromRawBitField(Self::raw_type(this) as u32);
        rt::check!(type_.base.is_valid() && type_.base.is_ref(), V8_Fatal, c"type.is_valid() && type.is_ref()");
        type_
    }

    #[inline]
    pub unsafe fn is_in_bounds(this: *mut Self, entry_index: u32) -> bool {
        entry_index < Self::current_length(this) as u32
    }

    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { Self::address_type(this) == address_type::kI64 }

    /// Get the declared maximum as uint64_t or nullopt if no maximum was declared.
    #[inline]
    pub unsafe fn maximum_length_u64(this: *const Self) -> __Cr_optional_15d95<usize> {
        let max = Self::maximum_length(this).base;
        if IsUndefined(max) {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        if Self::is_table64(this) {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(BigInt::AsUint64(
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_HeapNumber_BigInt_Undefined, BigInt>(
                    Self::maximum_length(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<bool>(),
            ));
        }
        let value = Object::NumberValue_Tagged_Object(max);
        __Cr_optional_15d95::<usize>::new_f64_0(value)
    }
}

impl WasmMemoryObject {
    #[inline]
    pub unsafe fn has_maximum_pages(this: *mut Self) -> bool { Self::maximum_pages(this) >= 0 }

    #[inline]
    pub unsafe fn is_memory64(this: *const Self) -> bool { Self::address_type(this) == address_type::kI64 }
}

impl WasmObject {
    /// Returns boxed value of the object's field/element with given type and
    /// offset.
    #[inline]
    pub unsafe fn ReadValueAt(
        isolate: *mut Isolate,
        obj: DirectHandle<HeapObject>,
        type_: CanonicalValueType,
        offset: u32,
    ) -> DirectHandle<Object> {
        let field_address =
            HeapObject::GetFieldAddress(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(), offset as i32);
        match type_.base.kind() {
            kI8 => {
                let value = *Memory::<i8>(field_address);
                return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                    Smi::FromInt(value as i32),
                    isolate,
                ));
            }
            kI16 => {
                let value = *Memory::<i16>(field_address);
                return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                    Smi::FromInt(value as i32),
                    isolate,
                ));
            }
            kI32 => {
                let value = *Memory::<i32>(field_address);
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumberFromInt_0(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        value,
                    ),
                );
            }
            kI64 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<isize>(field_address);
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_Isolate(
                    isolate,
                    value,
                    allocation_type::kYoung,
                ));
            }
            kF16 => {
                let value = *Memory::<u16>(field_address);
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        fp16_ieee_to_fp32_value(value) as f64,
                    ),
                );
            }
            kF32 => {
                let value = *Memory::<f32>(field_address);
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        value as f64,
                    ),
                );
            }
            kF64 => {
                let value = base_ReadUnalignedValue_usize_28_77a81::<f64>(field_address);
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<0>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        value,
                    ),
                );
            }
            kS128 => {
                // TODO(v8:11804): implement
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
    #[inline]
    pub unsafe fn EncodeInstanceSizeInMap(instance_size: i32, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        // WasmStructs can be bigger than the {map.instance_size_in_words} field
        // can describe; yet we have to store the instance size somewhere on the
        // map so that the GC can read it without relying on any other objects
        // still being around. To solve this problem, we store the instance size
        // in two other fields that are otherwise unused for WasmStructs.
        Map::SetWasmByte1(map.op_arrow(), (instance_size.wrapping_shr(kObjectAlignmentBits as u32) & 0xff) as u8);
        Map::SetWasmByte2(map.op_arrow(), instance_size.wrapping_shr((8 + kObjectAlignmentBits) as u32) as u8);
    }

    #[inline]
    pub unsafe fn DecodeInstanceSizeFromMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        (Map::WasmByte2(map.op_arrow()) as i32).wrapping_shl((8 + kObjectAlignmentBits) as u32)
            | (Map::WasmByte1(map.op_arrow()) as i32).wrapping_shl(kObjectAlignmentBits as u32)
    }

    #[inline]
    pub unsafe fn GcSafeSize(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        Self::DecodeInstanceSizeFromMap(map)
    }

    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn RawFieldAddress(this: *mut Self, raw_offset: i32) -> usize {
        let offset = Self::kHeaderSize.wrapping_add(raw_offset);
        HeapObject::ptr(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject)
            .wrapping_add(offset as usize)
            .wrapping_sub(kHeapObjectTag as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::RawField} maybe?
    #[inline]
    pub unsafe fn RawField(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::RawFieldAddress(this, raw_offset))
    }

    #[inline]
    pub unsafe fn described_rtt(this: *const Self) -> internal_Tagged_c3d49<Map, Tagged_HeapObject> {
        let value = TaggedField_Map_8::internal_load_Tagged_HeapObject_i32_bc127::<8>(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            0,
        );
        value
    }

    #[inline]
    pub unsafe fn set_described_rtt(
        this: *mut Self,
        value: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedField_Map_8::store::<8>(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base, value);
        WriteBarrier::ForValue_Tagged_HeapObject::<Map>(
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
    /// Returns the address of the field at given offset.
    #[inline]
    pub unsafe fn RawFieldAddress(this: *mut Self, raw_offset: i32) -> usize {
        let offset = Self::kHeaderSize.wrapping_add(raw_offset);
        HeapObject::ptr(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).op_arrow() as *const HeapObject)
            .wrapping_add(offset as usize)
            .wrapping_sub(kHeapObjectTag as usize)
    }

    /// Returns the ObjectSlot for tagged value at given offset.
    /// TODO(jkummerow): Stop shadowing {HeapObject::RawField} maybe?
    #[inline]
    pub unsafe fn RawField(this: *mut Self, raw_offset: i32) -> CompressedObjectSlot {
        CompressedObjectSlot::new(Self::RawFieldAddress(this, raw_offset))
    }

    #[inline]
    pub unsafe fn js_wrapper(this: *const Self) -> Tagged_Union_WasmCustomMapWrapper_Null {
        (*this).js_wrapper_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_js_wrapper(
        this: *mut Self,
        wrapper: Tagged_Union_WasmCustomMapWrapper_Null,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_WasmCustomMapWrapper_Null::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).js_wrapper_,
            &raw mut (*this).base.base,
            wrapper,
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_for_wrapper(
        this: *const Self,
    ) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        (*this).native_context_for_wrapper_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_native_context_for_wrapper(
        this: *mut Self,
        context: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NativeContext::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).native_context_for_wrapper_,
            &raw mut (*this).base.base,
            context,
            mode,
        );
    }
}

impl WasmCustomMapWrapper {
    #[inline]
    pub unsafe fn wrapped(this: *const Self) -> internal_Tagged_c3d49<WasmCustomMap, Tagged_HeapObject> {
        (*this).wrapped_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_wrapped(
        this: *mut Self,
        custom_map: internal_Tagged_c3d49<WasmCustomMap, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_WasmCustomMap::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).wrapped_,
            &raw mut (*this).base.base.base,
            custom_map,
            mode,
        );
    }
}

impl WasmArray {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length_ }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn GcSafeElementType(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> CanonicalValueType {
        let raw = Cast_HeapObject_Object_Tagged(
            Map::constructor_or_back_pointer(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTypeInfo>(raw);
        WasmTypeInfo::element_type(type_info.op_arrow())
    }

    #[inline]
    pub unsafe fn HeaderSize_Tagged_Map(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        Self::HeaderSize(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InWritableSharedSpace(
            map.base,
        )))
    }

    #[inline]
    pub unsafe fn header_size(this: *const Self) -> i32 {
        Self::HeaderSize(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InWritableSharedSpace(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
        )))
    }

    #[inline]
    pub unsafe fn SizeFor(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>, length: i32) -> i32 {
        let element_size = Self::DecodeElementSizeFromMap(map);
        Self::HeaderSize_Tagged_Map(map)
            .wrapping_add(RoundUp_i32(element_size.wrapping_mul(length), kTaggedSize as isize))
    }

    #[inline]
    pub unsafe fn SizeFor_i32(element_size: i32, length: i32, is_shared: StrongAlias<SharedFlagTag, bool>) -> i32 {
        Self::HeaderSize(is_shared).wrapping_add(RoundUp_i32(element_size.wrapping_mul(length), kTaggedSize as isize))
    }

    /// Returns the offset/Address of the element at {index}.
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

    /// Get the {ObjectSlot} corresponding to the element at {index}. Requires that
    /// this is a reference array.
    #[inline]
    pub unsafe fn ElementSlot(this: *mut Self, index: u32) -> CompressedObjectSlot {
        HeapObject::RawField(
            &raw const (*this).base.base.base,
            Self::header_size(this).wrapping_add(kTaggedSize.wrapping_mul(index as i32)),
        )
    }

    /// Returns boxed value of the array's element.
    #[inline]
    pub unsafe fn GetElement_Isolate_ptr(
        isolate: *mut Isolate,
        array: DirectHandle<Self>,
        index: u32,
    ) -> DirectHandle<Object> {
        if index >= Self::length(array.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(
                HeapObject::map(array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            )
            .op_arrow(),
        );
        WasmObject::ReadValueAt(
            isolate,
            DirectHandle::<HeapObject>::new_T_669::<Self>(array),
            element_type,
            Self::element_offset(array.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index),
        )
    }

    #[inline]
    pub unsafe fn EncodeElementSizeInMap(element_size: i32, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) {
        Map::SetWasmByte1(map.op_arrow(), element_size as u8);
    }

    #[inline]
    pub unsafe fn DecodeElementSizeFromMap(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> i32 {
        Map::WasmByte1(map.op_arrow()) as i32
    }
}

impl WasmSuspenderObject {
    #[inline]
    pub unsafe fn stack(this: *const Self) -> *mut StackMemory {
        UnalignedValueMember::<usize, 8>::internal_value_const_7f954(&raw const (*this).stack_) as *mut StackMemory
    }

    #[inline]
    pub unsafe fn set_stack(this: *mut Self, value: *mut StackMemory) {
        UnalignedValueMember::<usize, 8>::set_value(&raw mut (*this).stack_, value as usize);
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
        HeapObject::InitExternalPointerField::<96>(
            this as *mut HeapObject,
            offset_of!(Self, stack_),
            isolate,
            the_value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl WasmTagObject {
    /// WasmTagObject
    #[inline]
    pub unsafe fn tag(this: *const Self) -> Tagged_HeapObject { (*this).tag_.internal_load_const_045f7() }

    #[inline]
    pub unsafe fn set_tag(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::store_Tagged_HeapObject(
            &raw mut (*this).tag_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn canonical_type_index(this: *const Self) -> i32 {
        (*this).canonical_type_index_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_canonical_type_index(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).canonical_type_index_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_trusted_data(
        this: *mut Self,
        value: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TrustedPointerMember::<WasmTrustedInstanceData>::internal_store_HeapObject_ptr_T_WriteBarrierMode_9fe3b::<
            { kWasmTrustedInstanceDataTrustedPointerTag },
        >(&raw mut (*this).trusted_data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn clear_trusted_data(this: *mut Self) {
        TrustedPointerMember::<WasmTrustedInstanceData>::clear(
            &raw mut (*this).trusted_data_,
            &raw mut (*this).base.base.base,
        );
    }
}

impl WasmExceptionTag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, index: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).wasm_exception_tag_map());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).index_, Smi::FromInt(index));
    }
}

impl WasmSuspendingObject {
    #[inline]
    pub unsafe fn callable(this: *const Self) -> internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject> {
        (*this).callable_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_callable(
        this: *mut Self,
        value: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_JSReceiver::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).callable_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl WasmFastApiCallData {
    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::store_Tagged_HeapObject(
            &raw mut (*this).signature_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_callback_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(&raw mut (*this).callback_data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn set_cached_map(this: *mut Self, value: Tagged_Union_Null_Weak_Map, mode: WriteBarrierMode) {
        TaggedMember_Union_Null_Weak_Map::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            &raw mut (*this).cached_map_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

/// Utilities for handling "uses" lists. We reserve one slot for the
/// used length, then store pairs of (instance, table_index).
pub const kReservedSlotOffset: i32 = 1;

pub unsafe fn SetUsedLength(uses: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>, length: i32) {
    // {set} includes a DCHECK for sufficient capacity.
    TaggedArrayBase_0a70::set_536f(uses.op_arrow() as *mut TaggedArrayBase_0a70, 0, Smi::FromInt(length));
}

pub unsafe fn GetUsedLength(uses: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>) -> i32 {
    if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
        uses.op_arrow() as *const TrustedFixedArrayBase
    )) == 0
    {
        return 0;
    }
    internal_Cast_T_SourceLocation_520_c6a5f::<Union_Smi_5528>(
        TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(uses.op_arrow() as *const TaggedArrayBase_0a70, 0),
        SourceLocation::CurrentIfDebug(),
    )
    .value()
}

pub unsafe fn SetEntry(
    uses: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    slot_index: i32,
    user: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    table_index: i32,
) {
    TaggedArrayBase_0a70::set_Tagged_8d14(
        uses.op_arrow() as *mut TaggedArrayBase_0a70,
        slot_index as u32,
        Tagged_8d14::internal_new_T_674_249b7::<WasmTrustedInstanceData>(MakeWeak::<WasmTrustedInstanceData>(user)),
        kDefaultMode,
    );
    TaggedArrayBase_0a70::set_536f(
        uses.op_arrow() as *mut TaggedArrayBase_0a70,
        slot_index.wrapping_add(1) as u32,
        Smi::FromInt(table_index),
    );
}

/// These are two separate functions because GCMole produces bogus warnings
/// when we return a std::pair<A, B> and call it as `auto [a, b] = ...`.
pub unsafe fn GetInstance(
    uses: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    slot_index: i32,
) -> internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject> {
    TrustedCast_Tagged_HeapObject::<WasmTrustedInstanceData>(
        TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
            uses.op_arrow() as *const TaggedArrayBase_0a70,
            slot_index as u32,
        )
        .base
        .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
        SourceLocation::CurrentIfDebug(),
    )
}

pub unsafe fn GetTableIndex(
    uses: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    slot_index: i32,
) -> i32 {
    internal_Cast_T_SourceLocation_520_c6a5f::<Union_Smi_5528>(
        TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
            uses.op_arrow() as *const TaggedArrayBase_0a70,
            slot_index.wrapping_add(1) as u32,
        ),
        SourceLocation::CurrentIfDebug(),
    )
    .value()
}

pub unsafe fn CopyEntry(
    dst: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    dst_index: i32,
    src: internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject>,
    src_index: i32,
) {
    // There shouldn't be a reason to copy cleared entries.
    TaggedArrayBase_0a70::set_Tagged_8d14(
        dst.op_arrow() as *mut TaggedArrayBase_0a70,
        dst_index as u32,
        TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
            src.op_arrow() as *const TaggedArrayBase_0a70,
            src_index as u32,
        ),
        kDefaultMode,
    );
    TaggedArrayBase_0a70::set_Tagged_8d14(
        dst.op_arrow() as *mut TaggedArrayBase_0a70,
        dst_index.wrapping_add(1) as u32,
        TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
            src.op_arrow() as *const TaggedArrayBase_0a70,
            src_index.wrapping_add(1) as u32,
        ),
        kDefaultMode,
    );
}

/// Allocates a Wasm JS wrapper object using `maybe_map` (e.g. a derived map
/// when constructed via `new` in JS), or falls back to `default_constructor`'s
/// initial map for internal allocations.
pub unsafe fn NewWasmJSObject(
    isolate: *mut Isolate,
    maybe_map: MaybeDirectHandle<Map>,
    default_constructor: DirectHandle<JSFunction>,
    allocation: AllocationType,
) -> DirectHandle<JSObject> {
    let mut map = DirectHandle::<Map>::new();
    if !maybe_map.internal_ToHandle_T_const_282_87837(&raw mut map) {
        map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            JSFunction::initial_map(default_constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    }
    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
        Isolate::factory(isolate),
        map,
        allocation,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

impl WasmModuleObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        script: DirectHandle<Script>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let module_object = internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            NewWasmJSObject(
                isolate,
                maybe_map,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::wasm_module_constructor(isolate)),
                allocation_type::kYoung,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_managed_native_module(
            module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<CppGCManaged<NativeModule>>(
                Script::wasm_managed_native_module(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_script(
            module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            script.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        module_object
    }

    /// Extract a portion of the wire bytes as UTF-8 string, optionally
    /// internalized. (Prefer to internalize early if the string will be used for a
    /// property lookup anyway.)
    pub unsafe fn ExtractUtf8StringFromModuleBytes(
        isolate: *mut Isolate,
        wire_bytes: base_Vector_d161b<u8>,
        ref_: WireBytesRef,
        internalize: InternalizeString,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> DirectHandle<String_> {
        let name_vec = wire_bytes.SubVector(ref_.offset() as usize, ref_.end_offset() as usize);
        // UTF8 validation happens at decode time.
        let factory = Isolate::factory(isolate);
        DirectHandle::<String_>::internal_new_T_674_f08ef(if internalize {
            Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8>::new_T(name_vec.begin() as *const i8, name_vec.size()),
            )
        } else {
            Factory::NewStringFromUtf8_Vector_const_u8_UnicodeConfig_AllocationType(
                factory,
                name_vec,
                UnicodeConfig::new_Utf8Variant_SharedFlag_SharedFlag(
                    utf8_variant::kLossyUtf8,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    shared,
                ),
                allocation_type::kYoung,
            )
            .ToHandleChecked()
        })
    }

    /// Get the module name, if set. Returns an empty handle otherwise.
    pub unsafe fn GetModuleNameOrNull(
        isolate: *mut Isolate,
        module_object: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String_> {
        let mut native_module =
            Self::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        if !(*module).name.is_set() {
            return MaybeDirectHandle::<String_>::new();
        }
        MaybeDirectHandle::<String_>::new_T_259::<String_>(Self::ExtractUtf8StringFromModuleBytes(
            isolate,
            NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)),
            (*module).name,
            kNoInternalize,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ))
    }

    /// Get the function name of the function identified by the given index.
    /// Returns a null handle if the function is unnamed or the name is not a valid
    /// UTF-8 string.
    pub unsafe fn GetFunctionNameOrNull(
        isolate: *mut Isolate,
        module_object: DirectHandle<Self>,
        func_index: u32,
    ) -> MaybeDirectHandle<String_> {
        let mut native_module =
            Self::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
        let name = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(
                &raw mut native_module,
            ))),
            func_index,
        );
        if !name.is_set() {
            return MaybeDirectHandle::<String_>::new();
        }
        MaybeDirectHandle::<String_>::new_T_259::<String_>(Self::ExtractUtf8StringFromModuleBytes(
            isolate,
            NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module)),
            name,
            kNoInternalize,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ))
    }

    /// Get the raw bytes of the function name of the function identified by the
    /// given index.
    /// Meant to be used for debugging or frame printing.
    /// Does not allocate, hence gc-safe.
    pub unsafe fn GetRawFunctionName(this: *mut Self, func_index: i32) -> base_Vector_d161b<u8> {
        if func_index == kAnonymousFuncIndex {
            return base_Vector_d161b::<u8>::new_T_usize(std::ptr::null::<u8>(), 0);
        }
        let mut native_mod = Self::native_module(this);
        let _native_mod = rt::guard(&raw mut native_mod);
        let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_mod));
        let wire_bytes = ModuleWireBytes::new(NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(
            &raw mut native_mod,
        )));
        let name_ref = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
            wire_bytes,
            func_index as u32,
        );
        let name = ModuleWireBytes::GetNameOrNull(&raw const wire_bytes, name_ref);
        base_Vector_d161b::<u8>::base_cast_T_189_0723f::<i8>(name)
    }
}

pub unsafe fn UpdateDispatchTableMultiple(
    isolate: *mut Isolate,
    dispatch_table: DirectHandle<WasmDispatchTable>,
    start_index: i32,
    count: i32,
    internal: DirectHandle<WasmInternalFunction>,
) {
    let func_index =
        WasmInternalFunction::function_index(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if func_index >= 0 {
        let target_instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            WasmInternalFunction::instance_data(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let module =
            WasmTrustedInstanceData::module(target_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _cmp = CmpLTImpl_u32_usize(func_index as u32, vector_WasmFunction::size(&raw const (*module).functions));
        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(func_index)>>(func_index) < static_cast<std::make_unsigned_t<decltype(module->functions.size())>>(module->functions.size())");
        let wasm_function = vector_WasmFunction::data_const(&raw const (*module).functions).offset(func_index as isize);
        for i in 0..count {
            // V8_ENABLE_DRUMBRAKE
            WasmTableObject::UpdateDispatchTable_WasmFunction_ptr(
                isolate,
                dispatch_table,
                start_index.wrapping_add(i),
                wasm_function,
                target_instance_data,
            );
        }
    } else {
        let capi_function = DirectHandle::<WasmCapiFunction>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSFunction, Undefined>, WasmCapiFunction>(
                WasmInternalFunction::external(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        type_: ValueType,
        canonical_type: CanonicalValueType,
        initial: u32,
        has_maximum: bool,
        maximum: usize,
        initial_value: DirectHandle<Object>,
        address_type: AddressType,
        out_dispatch_table: *mut DirectHandle<WasmDispatchTable>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        rt::check!(type_.base.is_ref(), V8_Fatal, c"type.is_ref()");
        let entries = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                initial,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        for i in 0..initial {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                entries.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                initial_value.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
        }
        let is_function_table = canonical_type.IsFunctionType();
        let dispatch_table: DirectHandle<WasmDispatchTable> = if is_function_table {
            Factory::NewWasmDispatchTable(Isolate::factory(isolate), initial as i32, canonical_type)
        } else {
            DirectHandle::<WasmDispatchTable>::internal_new_T_674_f08ef(Factory::empty_wasm_dispatch_table(
                Isolate::factory(isolate),
            ))
        };
        if is_function_table
            && initial > 0
            && !IsWasmNull(initial_value.internal_op_deref_const_1a7e3())
            && IsWasmFuncRef(initial_value.internal_op_deref_const_1a7e3())
        {
            let internal = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
                WasmFuncRef::internal(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                        initial_value.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ),
                isolate,
            );
            // The entries array was filled with *initial_value above, so this loop
            // only has to do the dispatch-table half.
            UpdateDispatchTableMultiple(isolate, dispatch_table, 0, initial as i32, internal);
        }
        let mut max = DirectHandle::<Union_Smi_Undefined_HeapNumber_BigInt>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if has_maximum {
            if address_type == address_type::kI32 {
                max = DirectHandle::<Union_Smi_Undefined_HeapNumber_BigInt>::internal_new_T_674_84c5b::<
                    internal_Union_e13b5<Smi, HeapNumber>,
                >(FactoryBase::<Factory>::NewNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    maximum as f64,
                ));
            } else {
                max = DirectHandle::<Union_Smi_Undefined_HeapNumber_BigInt>::internal_new_T_674_84c5b::<BigInt>(
                    BigInt::FromUint64_Isolate(isolate, maximum, allocation_type::kYoung),
                );
            }
        }
        let table_ctor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_table_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let table_obj = internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            NewWasmJSObject(isolate, maybe_map, table_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                trusted_data.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        Self::set_entries(
            table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entries.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_current_length(table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), initial as i32);
        Self::set_maximum_length(
            table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_351e1::<Union_Smi_HeapNumber_BigInt_Undefined, Tagged_Object>::internal_new_T_674_ebd87::<
                Union_Smi_Undefined_HeapNumber_BigInt,
            >(max.internal_op_deref_const_8c205()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_raw_type(
            table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            type_.base.raw_bit_field() as i32,
        );
        Self::set_address_type(table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), address_type);
        Self::set_padding_for_address_type_0(table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_padding_for_address_type_1(table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_trusted_dispatch_table(
            table_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            dispatch_table.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        if !out_dispatch_table.is_null() {
            *out_dispatch_table = dispatch_table;
        }
        table_obj
    }

    pub unsafe fn Grow(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        mut dispatch_table: DirectHandle<WasmDispatchTable>,
        count: u32,
        init_value: DirectHandle<Object>,
    ) -> i32 {
        let old_size = Self::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        if count == 0 {
            // Degenerate case: nothing to do.
            return old_size as i32;
        }
        // Check if growing by {count} is valid.
        let mut static_max_size = max_table_size() as usize;
        let max_size = *min_usize(
            &raw const static_max_size,
            &__Cr_optional_15d95::<usize>::value_or(
                &mut Self::maximum_length_u64(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &raw mut static_max_size,
            ),
        ) as u32;
        let _cmp = CmpLEImpl_u32_u32(old_size, max_size);
        rt::check!(_cmp, V8_Fatal, c"old_size <= max_size");
        if count > max_size.wrapping_sub(old_size) {
            return -1;
        }
        let new_size = old_size.wrapping_add(count);
        // Even with 2x over-allocation, there should not be an integer overflow.
        let old_capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        if new_size > old_capacity {
            let mut grow = new_size.wrapping_sub(old_capacity);
            // Grow at least by the old capacity, to implement exponential growing.
            grow = grow.max(old_capacity);
            // Never grow larger than the max size.
            grow = grow.min(max_size.wrapping_sub(old_capacity));
            let new_store = Factory::CopyFixedArrayAndGrow(
                Isolate::factory(isolate),
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
                    Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                ),
                grow,
                allocation_type::kYoung,
            );
            Self::set_entries(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_store.internal_op_deref_const_a21ff(),
                UPDATE_WRITE_BARRIER,
            );
        }
        let has_dispatch_table = !dispatch_table
            .is_identical_to::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                old_size,
                WasmDispatchTable::length(dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"old_size == dispatch_table->length()");
            dispatch_table = WasmDispatchTable::Grow(isolate, dispatch_table, new_size);
            Self::set_trusted_dispatch_table(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                dispatch_table.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // Only update the current length after all allocations of sub-objects
        // (in particular: the new dispatch table) are done, so that heap verification
        // can assert that the dispatch table's length matches the table's length.
        Self::set_current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), new_size as i32);
        for entry in old_size..new_size {
            Self::Set(isolate, table, dispatch_table, entry, init_value);
        }
        old_size as i32
    }

    /// Thin wrapper around {JsToWasmObject}.
    pub unsafe fn JSToWasmElement(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        entry: DirectHandle<Object>,
        error_message: *mut *const i8,
    ) -> MaybeDirectHandle<Object> {
        let module: *const WasmModule =
            if !Self::has_trusted_data(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                std::ptr::null::<WasmModule>()
            } else {
                WasmTrustedInstanceData::module(
                    Self::trusted_data(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    )
                    .op_arrow(),
                )
            };
        JSToWasmObject_WasmModule_ptr(
            isolate,
            module,
            entry,
            Self::type_(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), module),
            error_message,
        )
    }

    /// {entry} is either {WasmNull} or a {WasmFuncRef}.
    pub unsafe fn SetFunctionTableEntry(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        entry: DirectHandle<Object>,
    ) {
        if IsWasmNull(entry.internal_op_deref_const_1a7e3()) {
            WasmDispatchTable::Clear(
                dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry_index,
                WasmDispatchTable::kExistingEntry,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base,
                ),
                kDefaultMode,
            );
            return;
        }
        let internal = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
            WasmFuncRef::internal(
                CheckedCast_WasmFuncRef_Object_Tagged(
                    entry.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        UpdateDispatchTableMultiple(isolate, dispatch_table, entry_index, 1, internal);
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            entry.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
    }

    /// Note: This needs to be handlified because it can call {NewWasmImportData}.
    pub unsafe fn Set(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        index: u32,
        entry: DirectHandle<Object>,
    ) {
        // Callers need to perform bounds checks, type check, and error handling.
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let has_dispatch_table = !dispatch_table
            .is_identical_to::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate)));
        if has_dispatch_table {
            Self::SetFunctionTableEntry(isolate, table, dispatch_table, entry_index, entry);
        } else {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
                entry.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
        }
    }

    pub unsafe fn Get(isolate: *mut Isolate, table: DirectHandle<Self>, index: u32) -> DirectHandle<Object> {
        let entries = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // Callers need to perform bounds checks and error handling.
        // The FixedArray is addressed with int's.
        let entry_index = index as i32;
        let entry = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                entries.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                entry_index as u32,
            ),
            isolate,
        );
        if IsWasmNull(entry.internal_op_deref_const_1a7e3()) {
            return entry;
        }
        if IsWasmFuncRef(entry.internal_op_deref_const_1a7e3()) {
            return entry;
        }
        if !IsTuple2(entry.internal_op_deref_const_1a7e3()) {
            return entry;
        }
        // {entry} is a placeholder for lazy initialization.
        let tuple = internal_Cast_T_SourceLocation_520_cef79::<Object, Tuple2>(entry, SourceLocation::CurrentIfDebug());
        let trusted_instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            WasmInstanceObject::trusted_data(
                CheckedCast_WasmInstanceObject_Object_Tagged(
                    Tuple2::value1(tuple.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let function_index = CheckedCast_Smi_Object_Tagged(
            Tuple2::value2(tuple.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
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
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            entries.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(func_ref.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        DirectHandle::<Object>::new_T_669::<WasmFuncRef>(func_ref)
    }

    pub unsafe fn Fill(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        start: u32,
        entry: DirectHandle<Object>,
        count: u32,
    ) {
        // Bounds checks must be done by the caller.
        for i in 0..count {
            Self::Set(isolate, table, dispatch_table, start.wrapping_add(i), entry);
        }
    }
}

/// This should be checked on all code paths that write into WasmDispatchTables.
pub unsafe fn FunctionSigMatchesTable(sig_id: CanonicalTypeIndex, table_type: CanonicalValueType) -> bool {
    // This code will need updating.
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
    let canonical_index = table_type.ref_index();
    if sig_id.op_eq(canonical_index) {
        return true;
    }
    // (3) In the remaining cases, perform the full subtype check.
    TypeCanonicalizer::IsCanonicalSubtype(WasmEngine::type_canonicalizer(GetWasmEngine()), sig_id, table_type)
}

impl WasmTableObject {
    pub unsafe fn UpdateDispatchTable_WasmFunction_ptr(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        func: *const WasmFunction,
        target_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        // The function in the target instance was imported. Use its imports
        // table to look up the ref.
        // For wasm functions, just pass the target instance data.
        let implicit_arg: DirectHandle<TrustedObject> = if (*func).imported {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedObject>(
                internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(
                            target_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow(),
                        (*func).func_index as i32,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else {
            DirectHandle::<TrustedObject>::new_T_669::<WasmTrustedInstanceData>(target_instance_data)
        };
        let target_module =
            WasmTrustedInstanceData::module(target_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let sig_id = WasmModule::canonical_sig_id(target_module, (*func).sig_index);
        rt::check!(
            FunctionSigMatchesTable(
                sig_id,
                WasmDispatchTable::table_type(dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            ),
            V8_Fatal,
            c"FunctionSigMatchesTable(sig_id, dispatch_table->table_type())"
        );
        rt::local!(maybe_wrapper, optional_shared_ptr_WasmWrapperHandle);
        WasmDispatchTableForImports::MaybeGetWrapperHandle(
            maybe_wrapper,
            WasmTrustedInstanceData::dispatch_table_for_imports(
                target_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            (*func).func_index as i32,
        );
        let _maybe_wrapper = rt::guard(maybe_wrapper);
        if optional_shared_ptr_WasmWrapperHandle::__Cr_to_bool_const_a5a8d(maybe_wrapper) {
            WasmDispatchTable::SetForWrapper(
                dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry_index,
                CheckedCast_WasmImportData_a3c9(
                    implicit_arg.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                ),
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(
                    *optional_shared_ptr_WasmWrapperHandle::__Cr_op_deref_6c06b(maybe_wrapper),
                ),
                sig_id,
                WasmDispatchTable::kExistingEntry,
            );
        } else {
            WasmDispatchTable::SetForNonWrapper(
                dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                entry_index,
                CheckedCast_1ea2(implicit_arg.internal_op_deref_const_6bcd5(), SourceLocation::CurrentIfDebug()),
                WasmTrustedInstanceData::GetCallTarget(
                    target_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*func).func_index,
                ),
                sig_id,
                WasmDispatchTable::kExistingEntry,
            );
        }
    }

    pub unsafe fn UpdateDispatchTable(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<WasmDispatchTable>,
        entry_index: i32,
        capi_function: DirectHandle<WasmCapiFunction>,
    ) {
        let func_data = DirectHandle::<WasmCapiFunctionData>::internal_new_T_Isolate_ptr_439a9(
            SharedFunctionInfo::wasm_capi_function_data(
                JSFunction::shared(
                    capi_function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction
                )
                .op_arrow(),
            ),
            isolate,
        );
        let sig = WasmInternalFunction::sig(
            WasmFunctionData::internal(
                func_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
            )
            .op_arrow(),
        );
        let cache = GetWasmImportWrapperCache();
        let kind = import_call_kind::kWasmToCapi;
        let param_count =
            Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
        let mut wrapper_handle = WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::GetCompiled(
            cache as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
            isolate,
            ImportWrapperCacheKey::new(kind, sig, param_count, kNoSuspend),
        );
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let implicit_arg = internal_TrustedCast_T_SourceLocation_390_30c0d::<
            internal_Union_e13b5<WasmTrustedInstanceData, WasmImportData>,
            WasmImportData,
        >(
            WasmInternalFunction::implicit_arg(
                WasmFunctionData::internal(
                    func_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
                )
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            FunctionSigMatchesTable(
                CanonicalSig::index(sig),
                WasmDispatchTable::table_type(dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            ),
            V8_Fatal,
            c"FunctionSigMatchesTable(sig->index(), dispatch_table->table_type())"
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTable::SetForWrapper(
            dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            entry_index,
            implicit_arg,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
            CanonicalSig::index(sig),
            WasmDispatchTable::kExistingEntry,
        );
    }

    pub unsafe fn SetFunctionTablePlaceholder(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        entry_index: i32,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_index: i32,
    ) {
        // Put (instance, func_index) as a Tuple2 into the entry_index.
        // The {WasmExportedFunction} will be created lazily.
        // Allocate directly in old space as the tuples are typically long-lived, and
        // we create many of them, which would result in lots of GC when initializing
        // large tables.
        // TODO(42204563): Avoid crashing if the instance object is not available.
        rt::check!(
            WasmTrustedInstanceData::has_instance_object(
                trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"trusted_instance_data->has_instance_object()"
        );
        let tuple = Factory::NewTuple2(
            Isolate::factory(isolate),
            DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                WasmInstanceObject,
            >(
                WasmTrustedInstanceData::instance_object(
                    trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                isolate,
            )),
            DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::FromInt(func_index), isolate)),
            allocation_type::kOld,
        );
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            Self::entries(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            entry_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(tuple.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }
}

impl WasmSuspendingObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let suspending_ctor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_suspending_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let suspending_obj = internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            NewWasmJSObject(isolate, maybe_map, suspending_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_callable(
            suspending_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            callable.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        suspending_obj
    }
}

pub unsafe fn SetInstanceMemory(
    trusted_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
    memory_index: u32,
) {
    let _backing_store = rt::guard(&raw mut backing_store);
    let module = WasmTrustedInstanceData::module(trusted_instance_data.op_arrow());
    let memory = vector_WasmMemory::op_index_const(&raw const (*module).memories, memory_index as usize);
    let use_trap_handler = (*memory).bounds_checks == kTrapHandler;
    // ArrayBuffers allocated for Wasm do always have a BackingStore.
    rt::check!(
        !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<BackingStore>(backing_store, std::ptr::null_mut::<rt::c_void>()),
        V8_Fatal,
        c"(backing_store) != nullptr"
    );
    rt::check!(BackingStore::is_wasm_memory(backing_store.op_arrow()), V8_Fatal, c"backing_store->is_wasm_memory()");
    // Wasm modules compiled to use the trap handler don't have bounds checks,
    // so they must have a memory that has guard regions.
    // Note: This CHECK can fail when in-sandbox corruption modified a
    // WasmMemoryObject. We currently believe that this would at worst
    // corrupt the contents of other Wasm memories or ArrayBuffers, but having
    // this CHECK in release mode is nice as an additional layer of defense.
    rt::check!(
        !use_trap_handler
            || *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(&BackingStore::has_guard_regions(
                backing_store.op_arrow()
            )),
        V8_Fatal,
        c"use_trap_handler implies backing_store->has_guard_regions()"
    );
    // For Wasm memories, use the actual BackingStore's start and length.
    // This allows us to use this method even when {buffer} hasn't been
    // updated yet after a {memory.grow} instruction on another thread.
    let byte_length = BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed);
    let base_address = BackingStore::buffer_start(backing_store.op_arrow()) as *mut u8;
    // We checked this before, but a malicious worker thread with an in-sandbox
    // corruption primitive could have modified it since then.
    let _cmp = CmpGEImpl_usize_usize(byte_length, (*memory).min_memory_size);
    rt::check!(_cmp, V8_Fatal, c"byte_length >= memory.min_memory_size");
    let p_1 = &raw const (*memory).is_shared;
    let a_2 = BackingStore::is_shared(backing_store.op_arrow());
    let _cmp = CmpEQImpl_SharedFlag_ref_SharedFlag_ref(*p_1, a_2);
    rt::check!(_cmp, V8_Fatal, c"memory.is_shared == backing_store->is_shared()");
    // For shared memories, store the address of the atomic byte_length_ so that
    // JIT bounds checks and memory.size can observe dynamic growth atomically.
    let size_or_address: usize = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*memory).is_shared) {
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
        maybe_buffer: MaybeDirectHandle<JSArrayBuffer>,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
        maximum: i32,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _backing_store = rt::guard(&raw mut backing_store);
        // Note: On serialization, we set up a `WasmMemoryObject` without AB and
        // without backing store; they are created and linked later.
        let byte_size: usize = if backing_store.__Cr_to_bool_const_8afed() {
            BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed)
        } else if !maybe_buffer.IsEmpty() {
            JSArrayBuffer::GetByteLength(
                maybe_buffer.ToHandleChecked().op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        } else {
            0
        };
        let managed_backing_store = DirectHandle::<CppGCManaged<BackingStore>>::internal_new_T_674_f08ef(
            CppGCManaged::<BackingStore>::Create_shared_ptr_BackingStore(
                isolate,
                byte_size,
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
                allocation_type::kOld,
            ),
        );
        let memory_ctor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_memory_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let memory_object = internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            NewWasmJSObject(isolate, maybe_map, memory_ctor, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_array_buffer(
            memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_JSArrayBuffer_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_backing_store(
            memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            managed_backing_store.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_maximum_pages(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), maximum);
        Self::set_address_type(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), address_type);
        Self::set_padding_for_flags_0(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_padding_for_flags_1(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_instances(
            memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<WeakArrayList, Tagged_HeapObject>::internal_new_T_768_ad19d::<WeakArrayList>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_weak_array_list(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let mut buffer = DirectHandle::<JSArrayBuffer>::new();
        if maybe_buffer.internal_ToHandle_T_const_282_87837(&raw mut buffer) {
            Self::SetNewBuffer(isolate, memory_object, buffer);
        } else if backing_store.__Cr_to_bool_const_8afed()
            && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(backing_store.op_arrow()))
        {
            // Only Wasm memory can be shared (in contrast to asm.js memory).
            GlobalBackingStoreRegistry::AddSharedWasmMemoryObject(
                isolate,
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
                memory_object,
            );
        }
        memory_object
    }

    pub unsafe fn New(
        isolate: *mut Isolate,
        initial: i32,
        maximum: i32,
        shared: StrongAlias<SharedFlagTag, bool>,
        address_type: AddressType,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<Self> {
        let has_maximum = maximum != Self::kNoMaximum;
        let engine_maximum: i32 =
            if address_type == address_type::kI64 { max_mem64_pages() as i32 } else { max_mem32_pages() as i32 };
        if initial > engine_maximum {
            return MaybeDirectHandle::<Self>::new();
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
            return MaybeDirectHandle::<Self>::new();
        }
        MaybeDirectHandle::<Self>::new_T_259::<Self>(Self::New_MaybeDirectHandle_JSArrayBuffer(
            isolate,
            MaybeDirectHandle::<JSArrayBuffer>::new(),
            shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(&raw mut backing_store),
            maximum,
            address_type,
            maybe_map,
        ))
    }

    pub unsafe fn UseInInstance(
        isolate: *mut Isolate,
        memory: DirectHandle<Self>,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
        memory_index_in_instance: u32,
    ) {
        let mut backing_store = CppGCManaged_Ptr::<BackingStore>::internal_as_shared_ptr_8cdcb(
            &mut rt::scoped(Self::backing_store(memory.op_arrow().internal_op_arrow_const_e867b().op_arrow())).0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
            &raw const (*vector_WasmMemory::op_index_const(
                &raw const (*WasmTrustedInstanceData::module(
                    trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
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
            let managed_backing_store = TrustedManaged::<BackingStore>::From(
                isolate,
                0,
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
            );
            TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
                WasmTrustedInstanceData::shared_memory_backing_stores(
                    trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow() as *mut TaggedArrayBase_a8fc,
                memory_index_in_instance,
                Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<TrustedManaged<BackingStore>>(
                    managed_backing_store.internal_op_deref_const_6bcd5(),
                ),
                kDefaultMode,
            );
        } else {
            // Shared memories always grow in place, so only non-shared memories need to
            // track their using instances for updating on grow.
            let mut instances = DirectHandle::<WeakArrayList>::internal_new_T_Isolate_ptr_439a9(
                Self::instances(memory.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let weak_instance_object = MaybeObjectDirectHandle::Weak_Tagged_Object(
                Tagged_Object::new_TaggedImpl_1_usize(
                    WasmTrustedInstanceData::instance_object(
                        trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .base
                    .base,
                ),
                isolate,
            );
            instances = WeakArrayList::Append(isolate, instances, weak_instance_object, allocation_type::kYoung);
            Self::set_instances(
                memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                instances.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        }
        SetInstanceMemory(
            trusted_instance_data.internal_op_deref_const_6bcd5(),
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut backing_store),
            memory_index_in_instance,
        );
    }

    /// Assign a new (grown) buffer to this memory, also updating the shortcut
    /// fields of all instances that use this memory.
    pub unsafe fn SetNewBuffer(
        isolate: *mut Isolate,
        memory: DirectHandle<Self>,
        new_buffer: DirectHandle<JSArrayBuffer>,
    ) {
        let is_shared = JSArrayBuffer::is_shared(new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let is_resizable =
            JSArrayBuffer::is_resizable_by_js(new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
            if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable) {
                // GSABs read the byte length from the backing store. Fix this before
                // doing any allocation, as allocations can trigger GC and GC will fail
                // with a DCHECK if a byte length is still set.
                JSArrayBuffer::set_byte_length(new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
            }
            // Per spec, freeze the buffer. This cannot fail.
            JSReceiver::SetIntegrityLevel(
                isolate,
                DirectHandle::<JSReceiver>::new_T_669::<JSArrayBuffer>(new_buffer),
                FROZEN,
                kDontThrow,
            )
            .Check();
            // Only Wasm memory can be shared, and it always has a backing store.
            let mut backing_store =
                JSArrayBuffer::GetBackingStore(new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _backing_store = rt::guard(&raw mut backing_store);
            GlobalBackingStoreRegistry::AddSharedWasmMemoryObject(
                isolate,
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
                memory,
            );
        }
        if *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&raw const is_resizable) {
            Self::FixUpResizableArrayBuffer(
                memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_buffer.internal_op_deref_const_6bcd5(),
            );
        }
        Self::set_array_buffer(
            memory.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_JSArrayBuffer_Undefined::internal_new_T_674_418ab::<JSArrayBuffer>(
                new_buffer.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        // Memorize a link from the JSArrayBuffer to its owning WasmMemoryObject
        // instance.
        let symbol = DirectHandle::<Symbol>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_array_buffer_wasm_memory_symbol_5cf2d(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        Object::SetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSArrayBuffer>(new_buffer),
            DirectHandle::<Name>::new_T_669::<Symbol>(symbol),
            DirectHandle::<Object>::new_T_669::<Self>(memory),
            store_origin::kMaybeKeyed,
            v8_Nothing_135_f3b17(),
        )
        .Check();
    }

    /// Updates all WebAssembly instances that use this (non-shared) Memory, after
    /// growing the memory. Shared memories do not need to update instances because
    /// their buffer start and byte_length_ address never change.
    pub unsafe fn UpdateInstances(this: *mut Self, isolate: *mut Isolate) {
        // SetInstanceMemory has an SBXCHECK for this later.
        let instances = Self::instances(this);
        let instances_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakArrayList::length(instances.op_arrow()));
        for i in 0..instances_len {
            let elem = WeakArrayList::Get(instances.op_arrow(), i);
            if elem.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
                continue;
            }
            let instance_object = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<WasmInstanceObject>(
                elem.base.GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                SourceLocation::CurrentIfDebug(),
            );
            let trusted_data =
                WasmInstanceObject::trusted_data(instance_object.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
            // TODO(clemensb): Avoid the iteration by also remembering the memory index
            // if we ever see larger numbers of memories.
            let memory_objects = WasmTrustedInstanceData::memory_objects(trusted_data.op_arrow());
            let num_memories = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                memory_objects.op_arrow() as *const FixedArrayBase,
            ));
            for mem_idx in 0..num_memories {
                if TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    memory_objects.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    mem_idx,
                )
                .base
                .op_eq::<1>(internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base.base)
                {
                    SetInstanceMemory(
                        trusted_data,
                        CppGCManaged_Ptr::<BackingStore>::internal_as_shared_ptr_8cdcb(
                            &mut rt::scoped(Self::backing_store(this)).0,
                        ),
                        mem_idx,
                    );
                }
            }
        }
    }

    /// Fix up a resizable ArrayBuffer that exposes Wasm memory.
    ///
    /// Usually, an ArrayBuffer is setup from metadata on its BackingStore.
    /// However, ABs that are actually WebAssembly memories may have metadata that
    /// diverge from their BackingStore's.
    ///
    /// SABs' is_resizable_by_js may be true even when the BackingStore's
    /// equivalent field is false. This happens when there are both growable and
    /// non-growable SABs pointing to the same shared WebAssembly memory.
    ///
    /// AB and SABs' max_byte_length is the requested max passed to the
    /// WebAssembly.Memory constructor, while the BackingStore's max is an
    /// engine-determined heuristic that may be smaller.
    ///
    /// Both divergences are impossible for JS-created buffers.
    pub unsafe fn FixUpResizableArrayBuffer(
        this: *mut Self,
        new_buffer: internal_Tagged_c3d49<JSArrayBuffer, Tagged_HeapObject>,
    ) {
        // Unlike JS-created resizable buffers, Wasm memories' backing store maximum
        // may differ from the exposed maximum.
        let max_byte_length = (Self::maximum_pages(this) as usize).wrapping_mul(kWasmPageSize);
        JSArrayBuffer::set_max_byte_length(new_buffer.op_arrow(), max_byte_length);
    }

    /// Makes a new buffer backed by backing_store and update all the links.
    /// The resizability of the new AB is determined by the bit on the backing
    /// store, except if `override_resizable` is given (for shared ABs where the
    /// bit on the backing store is not authoritative).
    pub unsafe fn RefreshBuffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        mut backing_store: CppGCManaged_Ptr<BackingStore>,
        mut override_resizable: optional_ResizableFlag,
    ) -> DirectHandle<JSArrayBuffer> {
        let _backing_store = rt::guard(&raw mut backing_store);
        let bs_shared = BackingStore::is_shared(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store));
        let new_buffer: DirectHandle<JSArrayBuffer>;
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const bs_shared) {
            new_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(Factory::NewJSSharedArrayBuffer(
                Isolate::factory(isolate),
                CppGCManaged_Ptr::<BackingStore>::internal_as_shared_ptr_0c017(&raw mut backing_store),
            ));
            if override_resizable.base.base.base.base.base.__Cr_has_value_const_bef97() {
                JSArrayBuffer::set_is_resizable_by_js(
                    new_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    *optional_ResizableFlag::__Cr_op_deref_67575(&raw mut override_resizable),
                );
            }
        } else {
            new_buffer = DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(Factory::NewJSArrayBuffer(
                Isolate::factory(isolate),
                CppGCManaged_Ptr::<BackingStore>::internal_as_shared_ptr_8cdcb(&raw mut backing_store),
                allocation_type::kYoung,
            ));
        }
        Self::SetNewBuffer(isolate, memory_object, new_buffer);
        new_buffer
    }

    pub unsafe fn Grow(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        mut pages: u32,
        mode: GrowMode,
    ) -> i32 {
        let mut backing_store =
            Self::backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        let mut maybe_old_buffer = DirectHandle::<JSArrayBuffer>::new();
        let has_old_buffer = TryCast_JSArrayBuffer_b885(
            internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<JSArrayBuffer, Undefined>>(
                Self::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            &raw mut maybe_old_buffer,
        );
        // Check for maximum memory size.
        // Note: The {wasm::max_mem_pages()} limit is already checked in
        // {BackingStore::CopyWasmMemory}, and is irrelevant for
        // {GrowWasmMemoryInPlace} because memory is never allocated with more
        // capacity than that limit.
        let old_size = BackingStore::byte_length(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
            memory_order_seq_cst,
        );
        let mut old_pages = old_size / kWasmPageSize;
        let mut max_pages = if Self::is_memory64(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            max_mem64_pages()
        } else {
            max_mem32_pages()
        } as usize;
        if Self::has_maximum_pages(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            max_pages = max_pages
                .min(Self::maximum_pages(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as usize);
        }
        if if mode == grow_mode::kGrowTo {
            pages as usize > max_pages
        } else {
            pages as usize > max_pages.wrapping_sub(old_pages)
        } {
            return -1;
        }
        let must_grow_in_place = *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
        )) || *StrongAlias::<HasGuardRegionsTag, bool>::to_bool_ref(
            &BackingStore::has_guard_regions(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store)),
        ) || *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(
            &BackingStore::is_resizable_by_js(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store)),
        ) || pages == 0;
        // Disallow growing unshared memories during API interrupts (such as
        // inspector pauses or debugger stepping). Growing and relocating the memory
        // backing store at this point would invalidate cached memory base pointers in
        // compiled loop code, leading to a Use-after-Free, and even in-place growth
        // of unshared memories would invalidate cached memory sizes in compiled loop
        // code.
        if Isolate::is_executing_api_interrupt(isolate)
            && !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(CppGCManaged_Ptr::<
                BackingStore,
            >::op_arrow(
                &raw mut backing_store
            )))
            && if mode == grow_mode::kGrowTo { pages as usize > old_pages } else { pages != 0 }
        {
            return -1;
        }
        let try_grow_in_place = must_grow_in_place || !(*v8_flags.p()).stress_wasm_memory_moving.to_bool();
        let mut result_inplace: __Cr_optional_15d95<usize> = if try_grow_in_place {
            BackingStore::GrowWasmMemoryInPlace(
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                isolate,
                pages as usize,
                max_pages,
                mode,
            )
        } else {
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
        };
        if must_grow_in_place && !result_inplace.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // There are different limits per platform, thus crash if the correctness
            // fuzzer is running.
            if (*v8_flags.p()).correctness_fuzzer_suppressions.to_bool() {
                FatalNoSecurityImpact(c"could not grow wasm memory".as_ptr(), rt::va!());
            }
            return -1;
        }
        if mode == grow_mode::kGrowTo {
            old_pages = *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result_inplace);
            if old_pages > pages as usize {
                return old_pages as i32;
            }
            pages = pages.wrapping_sub(old_pages as u32);
        }
        // Handle shared memory first.
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
        )) {
            BackingStore::BroadcastSharedWasmMemoryGrow(
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                isolate,
            );
            if pages > 0 {
                if has_old_buffer
                    && !*StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                        maybe_old_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                {
                    // Independent of potential concurrent grows in other threads: After we
                    // grew the shared memory, broadcasting should have reset the
                    // ArrayBuffer so we reallocate it on the next access to the `buffer`
                    // property of the Wasm memory.
                    rt::check!(
                        IsUndefined_Tagged_HeapObject(
                            Self::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                                .base
                        ),
                        V8_Fatal,
                        c"IsUndefined(memory_object->array_buffer())"
                    );
                }
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged::<BackingStore>::UpdateEstimatedSize(
                    Self::managed_backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    bit_ceil_usize(BackingStore::byte_length(
                        CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                        memory_order_relaxed,
                    )),
                    isolate,
                );
            }
            // As {old_pages} was read racefully, we return here the synchronized
            // value provided by {GrowWasmMemoryInPlace}, to provide the atomic
            // read-modify-write behavior required by the spec.
            // success
            return *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result_inplace) as i32;
        }
        let new_pages = old_pages.wrapping_add(pages as usize);
        // Check for overflow (should be excluded via {max_pages} above).
        // Check if the non-shared memory could grow in-place.
        if result_inplace.base.base.base.base.base.__Cr_has_value_const_bef97() {
            if has_old_buffer
                && *StrongAlias::<ResizableFlagTag, bool>::to_bool_ref(&JSArrayBuffer::is_resizable_by_js(
                    maybe_old_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
            {
                JSArrayBuffer::set_byte_length(
                    maybe_old_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    new_pages.wrapping_mul(kWasmPageSize),
                );
            } else if has_old_buffer {
                JSArrayBuffer::Detach(maybe_old_buffer, true, DirectHandle::<Object>::new()).Check();
                Self::set_array_buffer(
                    memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Tagged_Union_JSArrayBuffer_Undefined::internal_new_T_674_75701::<Undefined>(
                        ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            }
            Self::UpdateInstances(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
            if pages > 0 {
                // Report the grown memory size rounded up to the next power of two to
                // avoid triggering too many GCs when growing memory in a loop.
                CppGCManaged::<BackingStore>::UpdateEstimatedSize(
                    Self::managed_backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    bit_ceil_usize(BackingStore::byte_length(
                        CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                        memory_order_relaxed,
                    )),
                    isolate,
                );
            }
            // success
            return *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result_inplace) as i32;
        }
        // We should only try growing by copying if we actually grow.
        // Try allocating a new backing store and copying.
        // To avoid overall quadratic complexity of many small grow operations, we
        // grow by at least 0.5 MB + 12.5% of the existing memory size.
        // These numbers are kept small because we must be careful about address
        // space consumption on 32-bit platforms.
        let min_growth = old_pages.wrapping_add(8).wrapping_add(old_pages >> 3);
        // First apply {min_growth}, then {max_pages}. The order is important, because
        // {min_growth} can be bigger than {max_pages}, and in that case we want to
        // cap to {max_pages}.
        let new_capacity = max_pages.min(new_pages.max(min_growth));
        let mut new_backing_store = BackingStore::CopyWasmMemory(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
            isolate,
            new_pages,
            new_capacity,
            if Self::is_memory64(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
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
        CppGCManaged::<BackingStore>::SetManagedObject::<{ TypeIdForManaged::<BackingStore>::internal_value_5c5bd }>(
            Self::managed_backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(&raw mut new_backing_store),
            isolate,
            bit_ceil_usize(new_byte_length),
        );
        if has_old_buffer {
            JSArrayBuffer::Detach(maybe_old_buffer, true, DirectHandle::<Object>::new()).Check();
            Self::set_array_buffer(
                memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Tagged_Union_JSArrayBuffer_Undefined::internal_new_T_674_75701::<Undefined>(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        Self::UpdateInstances(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        // success
        old_pages as i32
    }

    pub unsafe fn GetArrayBuffer(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
    ) -> DirectHandle<JSArrayBuffer> {
        let buffer: DirectHandle<JSArrayBuffer> = if IsUndefined_Tagged_HeapObject(
            Self::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            Self::RefreshBuffer(
                isolate,
                memory_object,
                Self::backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                optional_ResizableFlag::__Cr_new_0c043(),
            )
        } else {
            DirectHandle::<JSArrayBuffer>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<
                JSArrayBuffer,
            >(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSArrayBuffer, Undefined>, JSArrayBuffer>(
                    Self::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ))
        };
        buffer
    }

    /// Changes resizability of the attached ArrayBuffer.
    /// Detaches the existing buffer if it is not shared.
    pub unsafe fn ChangeArrayBufferResizability(
        isolate: *mut Isolate,
        memory_object: DirectHandle<Self>,
        new_resizability: StrongAlias<ResizableFlagTag, bool>,
    ) -> DirectHandle<JSArrayBuffer> {
        let mut buffer = DirectHandle::<JSArrayBuffer>::new();
        if TryCast_JSArrayBuffer_b885(
            internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<JSArrayBuffer, Undefined>>(
                Self::array_buffer(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            ),
            &raw mut buffer,
        ) && base_op_eq_T_T_b5b25::<ResizableFlagTag>(
            JSArrayBuffer::is_resizable_by_js(buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            new_resizability,
        ) {
            // The existing AB meets the requirement.
            return buffer;
        }
        let mut backing_store =
            Self::backing_store(memory_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _backing_store = rt::guard(&raw mut backing_store);
        // For shared memory the flag on the backing store is not authoritative.
        // Since the AB is never detached, we just update the AB and use that as the
        // authoritative source of resizability.
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&BackingStore::is_shared(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
        )) {
            return Self::RefreshBuffer(
                isolate,
                memory_object,
                CppGCManaged_Ptr::<BackingStore>::new_Ptr_ref(&raw mut backing_store),
                optional_ResizableFlag::__Cr_new_T_389_124fd(new_resizability),
            );
        }
        // Potentially update the bit on the backing store and detach the old buffer.
        if !base_op_eq_T_T_b5b25::<ResizableFlagTag>(
            BackingStore::is_resizable_by_js(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store)),
            new_resizability,
        ) {
            BackingStore::MakeWasmMemoryResizableByJS(
                CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut backing_store),
                new_resizability,
            );
            if !buffer.is_null() {
                JSArrayBuffer::Detach(buffer, true, DirectHandle::<Object>::new()).Check();
            }
        }
        // Finally make a new buffer which uses the potentially updated bit on the
        // backing store.
        Self::RefreshBuffer(
            isolate,
            memory_object,
            CppGCManaged_Ptr::<BackingStore>::new_Ptr_ref(&raw mut backing_store),
            optional_ResizableFlag::__Cr_new_0c043(),
        )
    }
}

impl WasmGlobalObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_buffer: MaybeDirectHandle_Union_ByteArray_FixedArray,
        type_: ValueType,
        mut offset: i32,
        is_mutable: bool,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> MaybeDirectHandle<Self> {
        let global_ctor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_global_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let mut buffer = DirectHandle_Union_ByteArray_FixedArray::new();
        if !maybe_buffer.internal_ToHandle_T_const_282_87837(&raw mut buffer) {
            // If no buffer was provided, create one.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, offset);
            rt::check!(_cmp, V8_Fatal, c"0 == offset");
            if type_.base.is_ref() {
                offset = WasmGlobalObject_New_kMinRefOffsetFromTaggedBuffer;
                buffer = DirectHandle_Union_ByteArray_FixedArray::internal_new_T_674_84c5b::<FixedArray>(
                    FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        1,
                        allocation_type::kOld,
                        AllocationHint::new(),
                    ),
                );
            } else {
                offset = WasmGlobalObject_New_kMinNumOffsetFromTaggedBuffer;
                let byte_buffer = DirectHandle::<ByteArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        type_.base.value_kind_size() as u32,
                        allocation_type::kOld,
                        kTaggedAligned,
                    ),
                );
                fill_u8_ptr_i32(
                    PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
                        byte_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut PrimitiveArrayBase_ByteArray_u8,
                    ),
                    PrimitiveArrayBase_ByteArray_u8::internal_end_3258b(
                        byte_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut PrimitiveArrayBase_ByteArray_u8,
                    ),
                    &0,
                );
                buffer = DirectHandle_Union_ByteArray_FixedArray::new_T_669::<ByteArray>(byte_buffer);
            }
        }
        // `offset` needs to be within the data part of `buffer`.
        let global_obj = internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(
            NewWasmJSObject(isolate, maybe_map, global_ctor, allocation_type::kYoung),
            SourceLocation::CurrentIfDebug(),
        );
        // Disallow GC until all fields have acceptable types.
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                trusted_data.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        Self::set_unsafe_type(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), type_);
        Self::set_offset(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), offset);
        Self::set_is_mutable(global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), is_mutable as i32);
        Self::set_buffer(
            global_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            buffer.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(global_obj)
    }
}

pub const WasmGlobalObject_New_kMinRefOffsetFromTaggedBuffer: i32 = 7;

pub const WasmGlobalObject_New_kMinNumOffsetFromTaggedBuffer: i32 = 7;

impl ImportedFunctionEntry {
    pub unsafe fn SetWasmToWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
        suspend: Suspend,
        sig: *const CanonicalSig,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let import_data = Factory::NewWasmImportData(
            Isolate::factory(isolate),
            DirectHandle::<HeapObject>::new_T_669::<JSReceiver>(callable),
            suspend,
            MaybeDirectHandle::<WasmTrustedInstanceData>::new_T_259::<WasmTrustedInstanceData>(
                (*this).importing_instance_data_,
            ),
            sig,
        );
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::SetForWrapper(
            dispatch_table.op_arrow(),
            (*this).index_,
            import_data.internal_op_deref_const_6bcd5(),
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle),
            WasmDispatchTable::kNewEntry,
        );
    }

    /// Initialize this entry as a call to a re-exported JS function, reusing the
    /// existing WasmImportData and import wrapper from the exporting instance.
    pub unsafe fn SetReexportedJSFunction(
        this: *mut Self,
        import_data: internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::SetForWrapper(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
            import_data,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle),
            WasmDispatchTable::kNewEntry,
        );
    }

    /// Initialize this entry as a Wasm to Wasm call.
    pub unsafe fn SetWasmToWasm(
        this: *mut Self,
        target_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        call_target: WasmCodePointer,
    ) {
        let dispatch_table = WasmTrustedInstanceData::dispatch_table_for_imports(
            (*this).importing_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        // V8_ENABLE_DRUMBRAKE
        WasmDispatchTableForImports::SetForNonWrapper(
            dispatch_table.op_arrow(),
            (*this).index_,
            target_instance_data,
            call_target,
            WasmDispatchTable::kExistingEntry,
        );
    }

    /// Returns an empty Tagged<Object>() if no callable is available, a JSReceiver
    /// otherwise.
    pub unsafe fn maybe_callable(this: *mut Self) -> Tagged_Object {
        let data = Self::implicit_arg(this);
        if !Is_WasmImportData_Object(data) {
            return Tagged_Object::new();
        }
        let import_data = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmImportData>(
            data,
            SourceLocation::CurrentIfDebug(),
        );
        Tagged_Object::new_TaggedImpl_1_usize(WasmImportData::callable(import_data.op_arrow()).base.base)
    }

    pub unsafe fn callable(this: *mut Self) -> internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Undefined>, JSReceiver>(
            WasmImportData::callable(
                internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<WasmImportData>(
                    Self::implicit_arg(this),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn implicit_arg(this: *mut Self) -> Tagged_Object {
        WasmDispatchTableForImports::implicit_arg(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
        )
    }

    pub unsafe fn target(this: *mut Self) -> WasmCodePointer {
        WasmDispatchTableForImports::target(
            WasmTrustedInstanceData::dispatch_table_for_imports(
                (*this).importing_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .op_arrow(),
            (*this).index_,
        )
    }
}

impl WasmTrustedInstanceData {
    /// Sets memory base and size/address for {memory_index}.
    /// For unshared memories, {size_or_address} is the byte length.
    /// For shared memories, it is the Address of the backing store's atomic
    /// byte_length_ (std::atomic<size_t>*), and shared_memory_backing_stores()
    /// must already hold the corresponding TrustedManaged<BackingStore> at
    /// {memory_index}. To read the actual byte length, callers must use
    /// memory_size(index).
    pub unsafe fn SetRawMemory(this: *mut Self, memory_index: u32, mem_start: *mut u8, size_or_address: usize) {
        let _cmp =
            CmpLTImpl_u32_usize(memory_index, vector_WasmMemory::size(&raw const (*Self::module(this)).memories));
        rt::check!(_cmp, V8_Fatal, c"memory_index < module()->memories.size()");
        if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(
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
            // Verify that the shared BackingStore is kept alive in trusted space.
            let _cmp = CmpLTImpl_u32_u32(
                memory_index,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    Self::shared_memory_backing_stores(this).op_arrow() as *const TrustedFixedArrayBase,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"memory_index < shared_memory_backing_stores()->ulength().value()");
            let backing_store_obj = TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                Self::shared_memory_backing_stores(this).op_arrow() as *const TaggedArrayBase_a8fc,
                memory_index,
            )
            .base;
            let _cmp = CmpEQImpl_usize_usize(
                size_or_address,
                BackingStore::byte_length_address(TrustedManaged::<BackingStore>::raw(
                    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedManaged<BackingStore>>(
                        backing_store_obj,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new(),
                )) as usize,
            );
            rt::check!(_cmp, V8_Fatal, c"size_or_address == reinterpret_cast<Address>( TrustedCast<TrustedManaged<BackingStore>>(backing_store_obj) ->raw(DisallowGarbageCollection{}) ->byte_length_address())");
        }
        // All memory bases and sizes (or addresses of atomic sizes for shared
        // memories) are stored in a TrustedFixedAddressArray.
        let bases_and_sizes = Self::memory_bases_and_sizes(this);
        FixedIntegerArrayBase::<usize, TrustedByteArray>::set_usize(
            bases_and_sizes.op_arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
            memory_index.wrapping_mul(2),
            mem_start as usize,
        );
        FixedIntegerArrayBase::<usize, TrustedByteArray>::set_usize(
            bases_and_sizes.op_arrow() as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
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
        module_object: DirectHandle<WasmModuleObject>,
        mut native_module: shared_ptr<NativeModule, *mut NativeModule>,
        maybe_instance_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let _native_module = rt::guard(&raw mut native_module);
        // We don't read the NativeModule from the WasmModuleObject here to guard
        // against swapping attacks.
        // Do first allocate all objects that will be stored in instance fields,
        // because otherwise we would have to allocate when the instance is not fully
        // initialized yet, which can lead to heap verification errors.
        let module = NativeModule::module(native_module.op_arrow());
        let num_imported_functions = (*module).num_imported_functions;
        let dispatch_table_for_imports =
            Factory::NewWasmDispatchTableForImports(Isolate::factory(isolate), num_imported_functions as i32);
        let well_known_imports = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                num_imported_functions,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let func_refs = FactoryBase::<Factory>::internal_NewFixedArrayWithZeroes_u32_AllocationType_5042a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            vector_WasmFunction::size(&raw const (*module).functions) as u32,
            allocation_type::kYoung,
        );
        let num_imported_mutable_globals = (*module).num_imported_mutable_globals;
        let imported_mutable_globals_buffers =
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FixedArray::New_Isolate(
                isolate,
                num_imported_mutable_globals,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
        let imported_mutable_globals_offsets =
            DirectHandle_FixedUInt32Array::internal_new_T_674_f08ef(FixedIntegerArrayBase::<u32, ByteArray>::New(
                isolate,
                num_imported_mutable_globals,
                &mut allocation_type::kYoung,
            ));
        let data_segments = TrustedPodArray::<WireBytesRef>::New(isolate, (*module).num_declared_data_segments);
        let num_memories = vector_WasmMemory::size(&raw const (*module).memories) as u32;
        let memory_objects = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                num_memories,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let memory_bases_and_sizes = TrustedFixedAddressArray::New(isolate, 2u32.wrapping_mul(num_memories));
        // TODO(clemensb): Should we have singleton empty dispatch table in the
        // trusted space?
        let empty_dispatch_table =
            Factory::NewWasmDispatchTable(Isolate::factory(isolate), 0, kWasmFuncRef.base.to_CanonicalValueType());
        let empty_protected_fixed_array = DirectHandle::<ProtectedFixedArray>::internal_new_T_674_f08ef(
            Factory::empty_protected_fixed_array(Isolate::factory(isolate)),
        );
        let has_shared_memory = any_of_b349(
            vector_WasmMemory::begin_const(&raw const (*module).memories),
            vector_WasmMemory::end_const(&raw const (*module).memories),
            WasmTrustedInstanceData_New_Lambda { _empty: 0 },
        );
        let shared_memory_backing_stores: DirectHandle<ProtectedFixedArray> = if has_shared_memory {
            DirectHandle::<ProtectedFixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewProtectedFixedArray_u32_39d13(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    num_memories,
                ),
            )
        } else {
            empty_protected_fixed_array
        };
        // Use the same memory estimate as the (untrusted) Managed in
        // WasmModuleObject. This is not security critical, and we at least always
        // read the memory estimation of *some* NativeModule here.
        let estimated_size = CppGCManagedBase::estimated_size(
            WasmModuleObject::managed_native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow() as *const CppGCManagedBase,
        );
        let trusted_managed_native_module = TrustedManaged::<NativeModule>::From_shared_ptr_NativeModule(
            isolate,
            estimated_size,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_d58d3(native_module),
        );
        // Now allocate the WasmTrustedInstanceData.
        // During this step, no more allocations should happen because the instance is
        // incomplete yet, so we should not trigger heap verification at this point.
        let trusted_data = Factory::NewWasmTrustedInstanceData(Isolate::factory(isolate));
        // Some constants:
        let empty_backing_store_buffer = EmptyBackingStoreBuffer() as *mut u8;
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let empty_fixed_array = internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<
            FixedArray,
        >(ro_roots.empty_fixed_array());
        Self::set_untagged_globals_buffer(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<ByteArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<ByteArray>(
                ro_roots.empty_byte_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tagged_globals_buffer(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ro_roots.empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tables(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                ro_roots.empty_fixed_array(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table_for_imports(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            dispatch_table_for_imports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_buffers(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            imported_mutable_globals_buffers.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_imported_mutable_globals_offsets(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            imported_mutable_globals_offsets.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_table0(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            empty_dispatch_table.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_dispatch_tables(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            empty_protected_fixed_array.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_data_segments(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            data_segments.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_element_segments(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            empty_fixed_array,
            UPDATE_WRITE_BARRIER,
        );
        Self::set_managed_native_module(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            trusted_managed_native_module.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_native_context(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Isolate::native_context(isolate).internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_jump_table_start(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            NativeModule::jump_table_start(native_module.op_arrow()),
        );
        Self::set_hook_on_function_call_address(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Debug::hook_on_function_call_address(Isolate::debug(isolate)),
        );
        Self::set_managed_object_maps(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_well_known_imports(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            well_known_imports.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_func_refs(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            func_refs.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_feedback_vectors(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_tiering_budget_array(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            NativeModule::tiering_budget_array(native_module.op_arrow()),
        );
        Self::set_break_on_entry(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Script::break_on_entry(
                WasmModuleObject::script(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ) as u8,
        );
        Self::InitDataSegmentArrays(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            native_module.get(),
        );
        Self::set_memory0_start(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            empty_backing_store_buffer,
        );
        Self::set_memory0_size_or_address(trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        Self::set_memory_objects(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            memory_objects.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_memory_bases_and_sizes(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            memory_bases_and_sizes.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_shared_memory_backing_stores(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            shared_memory_backing_stores.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..num_memories {
            FixedIntegerArrayBase::<usize, TrustedByteArray>::set_usize(
                memory_bases_and_sizes.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
                2u32.wrapping_mul(i),
                empty_backing_store_buffer as usize,
            );
            FixedIntegerArrayBase::<usize, TrustedByteArray>::set_usize(
                memory_bases_and_sizes.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut FixedIntegerArrayBase<usize, TrustedByteArray>,
                2u32.wrapping_mul(i).wrapping_add(1),
                0,
            );
        }
        // Publish WasmTrustedInstanceData now that all body fields are fully
        // initialized.
        ExposedTrustedObject::Publish(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut ExposedTrustedObject,
            isolate,
        );
        // Allocate the WasmInstanceObject (JS wrapper).
        let instance_cons = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_instance_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let instance_object = internal_Cast_T_SourceLocation_520_cef79::<JSObject, WasmInstanceObject>(
            NewWasmJSObject(isolate, maybe_instance_map, instance_cons, allocation_type::kOld),
            SourceLocation::CurrentIfDebug(),
        );
        WasmInstanceObject::set_trusted_data(
            instance_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            trusted_data.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        WasmInstanceObject::set_module_object(
            instance_object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            module_object.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_instance_object(
            trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            instance_object.internal_op_deref_const_6bcd5(),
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
        *StrongAlias::<SharedFlagTag, bool>::value_const(&raw const (*mem).is_shared)
    }
}

impl WasmTrustedInstanceData {
    pub unsafe fn InitDataSegmentArrays(this: *mut Self, native_module: *const NativeModule) {
        let module = NativeModule::module(native_module);
        let num_data_segments = (*module).num_declared_data_segments;
        // The number of declared data segments will be zero if there is no DataCount
        // section. These arrays will not be allocated nor initialized in that case,
        // since they cannot be used (since the validator checks that number of
        // declared data segments when validating the memory.init and memory.drop
        // instructions).
        for i in 0..num_data_segments {
            let segment = vector_WasmDataSegment::op_index_const(&raw const (*module).data_segments, i as usize);
            // Set the active segments to being already dropped, since memory.init on
            // a dropped passive segment and an active segment have the same
            // behavior.
            let length: u32 = if (*segment).active { 0 } else { (*segment).source.length() };
            PodArrayBase::<WireBytesRef, TrustedByteArray>::internal_set_u32_T_4b9f5(
                Self::data_segments(this).op_arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                i,
                &WireBytesRef::new_u32((*segment).source.offset(), length),
            );
        }
    }

    pub unsafe fn GetCallTarget(this: *mut Self, func_index: u32) -> WasmCodePointer {
        let native_module = Self::native_module(this);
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

    /// Copies table entries. Returns {false} if the ranges are out-of-bounds.
    pub unsafe fn CopyTableEntries(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        table_dst_index: u32,
        table_src_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> bool {
        let table_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            Self::tables(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const FixedArrayBase,
        ));
        let _cmp = CmpLTImpl_u32_u32(table_dst_index, table_len);
        rt::check!(_cmp, V8_Fatal, c"table_dst_index < table_len");
        let _cmp = CmpLTImpl_u32_u32(table_src_index, table_len);
        rt::check!(_cmp, V8_Fatal, c"table_src_index < table_len");
        let table_dst = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTableObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::tables(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_dst_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let table_src = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmTableObject>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::tables(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_src_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let max_dst =
            WasmTableObject::current_length(table_dst.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        let max_src =
            WasmTableObject::current_length(table_src.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        let copy_backward = src < dst;
        if !IsInBounds_u32(dst, count, max_dst) || !IsInBounds_u32(src, count, max_src) {
            return false;
        }
        // no-op
        if (dst == src && table_dst_index == table_src_index) || count == 0 {
            return true;
        }
        let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
            Self::dispatch_table(
                trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                table_dst_index,
            ),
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

    /// Loads a range of elements from element segment into a table.
    /// Returns the empty {Optional} if the operation succeeds, or an {Optional}
    /// with the error {MessageTemplate} if it fails.
    pub unsafe fn InitTableEntries(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        table_index: u32,
        segment_index: u32,
        dst: u32,
        src: u32,
        count: u32,
    ) -> __Cr_optional_15d95<i32> {
        let table_object = DirectHandle::<WasmTableObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::tables(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    table_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // If needed, try to lazily initialize the element segment.
        let opt_error = InitializeElementSegment(isolate, trusted_instance_data, segment_index, kOnlyInternalFunction);
        if opt_error.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return opt_error;
        }
        let elem_segment = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::element_segments(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    segment_index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !IsInBounds_usize(
            dst as usize,
            count as usize,
            WasmTableObject::current_length(table_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as usize,
        ) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(message_template::kWasmTrapTableOutOfBounds);
        }
        if !IsInBounds_usize(
            src as usize,
            count as usize,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                elem_segment.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )) as usize,
        ) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
                message_template::kWasmTrapElementSegmentOutOfBounds,
            );
        }
        let dispatch_table = DirectHandle::<WasmDispatchTable>::internal_new_T_Isolate_ptr_439a9(
            Self::dispatch_table(
                trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                table_index,
            ),
            isolate,
        );
        for i in 0..count as usize {
            WasmTableObject::Set(
                isolate,
                table_object,
                dispatch_table,
                (dst as usize).wrapping_add(i) as u32,
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        elem_segment.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        (src as usize).wrapping_add(i) as u32,
                    ),
                    isolate,
                ),
            );
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }

    /// Read a WasmFuncRef from the func_refs FixedArray. Returns true on success
    /// and writes the result in the output parameter. Returns false if no func_ref
    /// exists yet for this function. Use GetOrCreateFuncRef to always create one.
    pub unsafe fn try_get_func_ref(
        this: *mut Self,
        index: i32,
        result: *mut internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject>,
    ) -> bool {
        let val = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            Self::func_refs(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            index as u32,
        );
        if HeapObject::IsSmi_Object(val) {
            return false;
        }
        *result =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(val, SourceLocation::CurrentIfDebug());
        true
    }
}

#[inline(always)]
pub unsafe fn CreateExportedFunction(
    isolate: *mut Isolate,
    function_index: i32,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> DirectHandle<WasmExportedFunction> {
    let sig = WasmInternalFunction::sig(internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let wrapper_code = WasmExportedFunction::GetWrapper(isolate, sig);
    let arity = Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32;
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
    /// Acquires the {WasmFuncRef} for a given {function_index} from the cache of
    /// the given {trusted_instance_data}, or creates a new {WasmInternalFunction}
    /// and {WasmFuncRef} if it does not exist yet. The new objects are added to
    /// the cache of the {trusted_instance_data} immediately.
    /// {precreate_external}: Allocate the corresponding WasmExportedFunction
    /// immediately (which is slightly more efficient than letting
    /// {WasmInternalFunction::GetOrCreateExternal} do the work separately).
    pub unsafe fn GetOrCreateFuncRef(
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<Self>,
        function_index: i32,
        precreate_external: PrecreateExternal,
    ) -> DirectHandle<WasmFuncRef> {
        let _cmp = CmpLTImpl_u32_usize(
            function_index as u32,
            vector_WasmFunction::size(
                &raw const (*Self::module(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                    .functions,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(function_index)>>(function_index) < static_cast<std::make_unsigned_t<decltype(trusted_instance_data->module()->functions.size())>>(trusted_instance_data->module()->functions.size())");
        let mut existing_func_ref = internal_Tagged_c3d49::<WasmFuncRef, Tagged_HeapObject>::new();
        if Self::try_get_func_ref(
            trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            function_index,
            &raw mut existing_func_ref,
        ) {
            // Note: if {precreate_external}, we could add a check here that the
            // WasmExportedFunction exists as well. It's fine to skip that check on
            // this fast path, as {GetOrCreateExternal} will do what's necessary.
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmFuncRef>(existing_func_ref, isolate);
        }
        let module = Self::module(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let is_import = function_index < (*module).num_imported_functions as i32;
        let sig_id =
            (*vector_WasmFunction::op_index_const(&raw const (*module).functions, function_index as usize)).sig_index;
        let implicit_arg: DirectHandle<TrustedObject> = if is_import {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<TrustedObject>(
                internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                    WasmDispatchTableForImports::implicit_arg(
                        Self::dispatch_table_for_imports(
                            trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow(),
                        function_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else {
            DirectHandle::<TrustedObject>::new_T_669::<Self>(trusted_instance_data)
        };
        let canonical_sig_id = WasmModule::canonical_sig_id(module, sig_id);
        let sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), canonical_sig_id);
        // Imported Wasm functions and re-exported JS functions from another instance
        // should always have a cached func ref. Recreating the `WasmInternalFunction`
        // below does not work for them because `function_index` is an import index in
        // `trusted_instance_data`, which cannot be interpreted in the context of
        // another `WasmTrustedInstanceData`.
        if is_import {
            let mut import_data = internal_Tagged_c3d49::<WasmImportData, Tagged_HeapObject>::new();
            rt::check!(TryCast_WasmImportData_f5a7(implicit_arg.internal_op_deref_const_6bcd5(), &raw mut import_data) && WasmImportData::has_importing_instance_data(import_data.op_arrow()) && WasmImportData::importing_instance_data(import_data.op_arrow()).base.base.op_eq::<1>(trusted_instance_data.internal_op_deref_const_6bcd5().base.base) && WasmImportData::sig(import_data.op_arrow()) == sig, V8_Fatal, c"TryCast<WasmImportData>(*implicit_arg, &import_data) && import_data->has_importing_instance_data() && import_data->importing_instance_data() == *trusted_instance_data && import_data->sig() == sig");
        }
        // TODO(14034): Create funcref RTTs lazily?
        let rtt = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::managed_object_maps(
                        trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
            Self::GetCallTarget(
                trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                function_index as u32,
            ),
            sig,
        );
        let func_ref = Factory::NewWasmFuncRef(Isolate::factory(isolate), internal_function, rtt);
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            Self::func_refs(trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            function_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(func_ref.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        if precreate_external == kPrecreateExternal {
            CreateExportedFunction(isolate, function_index, func_ref, internal_function, trusted_instance_data);
        }
        func_ref
    }
}

impl WasmInternalFunction {
    /// Get the external function if it exists. Returns true and writes to the
    /// output parameter if an external function exists. Returns false otherwise.
    pub unsafe fn try_get_external(
        this: *mut Self,
        result: *mut internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>,
    ) -> bool {
        if IsUndefined_Tagged_HeapObject(Self::external(this).base) {
            return false;
        }
        *result = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSFunction, Undefined>, JSFunction>(
            Self::external(this),
            SourceLocation::CurrentIfDebug(),
        );
        true
    }

    pub unsafe fn GetOrCreateExternal(internal: DirectHandle<Self>) -> DirectHandle<JSFunction> {
        let isolate = Isolate::Current();
        let mut existing_external = internal_Tagged_c3d49::<JSFunction, Tagged_HeapObject>::new();
        if Self::try_get_external(
            internal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut existing_external,
        ) {
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSFunction>(existing_external, isolate);
        }
        // {this} can either be:
        // - a declared function, i.e. {implicit_arg()} is a WasmTrustedInstanceData,
        // - or an imported callable, i.e. {implicit_arg()} is a WasmImportData which
        //   refers to the importing instance.
        // It cannot be a C API function as for those, the external function is set at
        // creation.
        let instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
            Self::instance_data(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let function_index = Self::function_index(internal.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let func_ref = DirectHandle::<WasmFuncRef>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::func_refs(
                        instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    function_index as u32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        DirectHandle::<JSFunction>::new_T_669::<WasmExportedFunction>(CreateExportedFunction(
            isolate,
            function_index,
            func_ref,
            internal,
            instance_data,
        ))
    }
}

impl WasmExportedFunction {
    /// Returns the generic wrapper, or a cached compiled wrapper, or
    /// a freshly-compiled wrapper.
    pub unsafe fn GetWrapper(isolate: *mut Isolate, sig: *const CanonicalSig) -> DirectHandle<Code> {
        let entry = WasmExportWrapperCache::Get(isolate, CanonicalSig::index(sig));
        if !entry.base.is_null() {
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Code>(entry, isolate);
        }
        if CanUseGenericJsToWasmWrapper(sig) {
            if (*v8_flags.p()).stress_wasm_stack_switching.to_bool() {
                return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                    Isolate::builtins(isolate),
                    builtin::WasmStressSwitch,
                ));
            }
            return DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                Isolate::builtins(isolate),
                builtin::JSToWasmWrapper,
            ));
        }
        // Otherwise compile a wrapper.
        let compiled = JSToWasmWrapperCompilationUnit::CompileJSToWasmWrapper(isolate, sig);
        // This should have added an entry in the per-isolate cache.
        compiled
    }
}

impl WasmTrustedInstanceData {
    /// Get a raw pointer to the location where the given global is stored.
    pub unsafe fn GetGlobalStorage(
        this: *mut Self,
        global: *const WasmGlobal,
        p2: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> usize {
        if (*global).mutability && (*global).imported {
            let buffer = internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<
                internal_Union_e13b5<ByteArray, FixedArray>,
            >(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    Self::imported_mutable_globals_buffers(this).op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*global).mutable_imported_global_index,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let offset = FixedIntegerArrayBase::<u32, ByteArray>::internal_get_u32_const_3915d(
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
            TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(*(*global).index_in_buffer() as i32)
        } else {
            PrimitiveArrayBase_ByteArray_u8::internal_OffsetOfElementAt_i32_f163e(*(*global).index_in_buffer() as i32)
        };
        buffer.wrapping_add(offset as usize)
    }

    /// Get the value of a global.
    pub unsafe fn GetGlobalValue(this: *mut Self, isolate: *mut Isolate, global: *const WasmGlobal) -> WasmValue {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let storage = Self::GetGlobalStorage(this, global, &raw const no_gc);
        if (*global).type_.base.is_ref() {
            let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                CompressedObjectSlot::new(storage).load(),
                isolate,
            );
            return {
                rt::local!(v_1, WasmValue);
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
                rt::local!(v_2, WasmValue);
                WasmValue::ctor_i32(v_2, base_ReadUnalignedValue_usize_28_77a81::<i32>(storage));
                *v_2
            }
            kI64 => {
                rt::local!(v_3, WasmValue);
                WasmValue::ctor_isize(v_3, base_ReadUnalignedValue_usize_28_77a81::<isize>(storage));
                *v_3
            }
            kF32 => {
                rt::local!(v_4, WasmValue);
                WasmValue::ctor_f32(v_4, base_ReadUnalignedValue_usize_28_77a81::<f32>(storage));
                *v_4
            }
            kF64 => {
                rt::local!(v_5, WasmValue);
                WasmValue::ctor_f64(v_5, base_ReadUnalignedValue_usize_28_77a81::<f64>(storage));
                *v_5
            }
            kS128 => {
                rt::local!(v_6, WasmValue);
                WasmValue::ctor_Simd128(v_6, ReadUnalignedValue_Simd128(storage));
                *v_6
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

impl WasmStruct {
    pub unsafe fn GcSafeType(map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> *const CanonicalStructType {
        let raw = Cast_HeapObject_Object_Tagged(
            Map::constructor_or_back_pointer(map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        // The {WasmTypeInfo} might be in the middle of being moved, which is why we
        // can't read its map for a checked cast. But we can rely on its native type
        // pointer being intact in the old location.
        let type_info = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<WasmTypeInfo>(raw);
        TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), WasmTypeInfo::type_index(type_info.op_arrow()))
    }

    /// Only for structs whose type describes another type.
    /// TODO(jkummerow): To be replaced by WasmCustomMap::AllocateUninitialized.
    /// Allocates a Wasm Struct that is a descriptor for another type, leaving
    /// its fields uninitialized.
    /// Descriptor structs have a 1:1 relationship with the internal "RTT" (aka
    /// v8::internal::Map) of the struct type they are describing, so this RTT
    /// is allocated along with the descriptor below, and the links between them
    /// are set up. RTTs with custom descriptors always are subtypes of the
    /// canonical RTT for the same type, so that canonical RTT is installed as the
    /// super-RTT of the customized RTT.
    /// The RTT/map of the descriptor itself is provided by the caller as {map}.
    ///
    /// The eventual on-heap object structure will be something like the following,
    /// where (A) is the object returned by this function, and (B) is allocated
    /// along with it. There will likely be many instances of (C), and they will be
    /// allocated (much) later, by one or more {struct.new} instructions that
    /// take (A) as input and retrieve (B) from it.
    /// (D) is the {map} passed to this function.
    ///
    ///   Wasm struct (C):                    Wasm Descriptor Struct (A):
    ///   +-----------+                       +-----------+
    ///   | Map       |------\                | Map (D)   |
    ///   +-----------+      |                +-----------+
    ///   | hash      |      |                | hash      |
    ///   +-----------+      |       /--------| RTT       |
    ///   | fields... |      v  (B)  v        +-----------+
    ///   |           |   +-------------+     | fields... |
    ///   +-----------+   | Meta-map    |     |           |
    ///                   +-------------+     +-----------+
    ///                   | ...         |         ^
    ///                   | Descriptor  |---------/
    ///                   | ...         |
    ///                   +-------------+
    /// static
    pub unsafe fn AllocateDescriptorUninitialized(
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let module =
            WasmTrustedInstanceData::module(trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let type_ = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::managed_object_maps(
                        trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*type_).describes.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<NativeContext, NativeContext>(
                WasmTrustedInstanceData::native_context(
                    trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let num_supertypes = ((*WasmModule::type_(module, (*type_).describes)).subtyping_depth as i32).wrapping_add(1);
        let rtt = CreateStructMap(isolate, described_index, rtt_parent, num_supertypes, context);
        Map::set_immediate_supertype_map(
            rtt.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            rtt_parent.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        if (*v8_flags.p()).wasm_js_interop.to_bool()
            && !HeapObject::IsSmi_Object(first_field.internal_op_deref_const_1a7e3())
            && IsJSReceiver_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                first_field.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ))
        {
            let prototype =
                DirectHandle_JSPrototype::new_T_669::<JSReceiver>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    JSReceiver,
                >(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                        first_field.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ));
            Map::SetPrototype(isolate, rtt, prototype, true);
        }
        let descriptor = DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::NewWasmStructUninitialized(
            Isolate::factory(isolate),
            *(*type_).struct_type(),
            map,
            allocation_type::kOld,
        ));
        // The struct's body is uninitialized. As soon as we return, callers will
        // take care of that. Until then, no allocations are allowed.
        Self::set_described_rtt(
            descriptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            rtt.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Map::set_custom_descriptor(
            rtt.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            descriptor.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        descriptor
    }
}

impl WasmCustomMap {
    /// Allocates a Wasm Struct that is a descriptor for another type, leaving
    /// its fields uninitialized.
    /// Custom Descriptor structs are subtypes of Map, so they begin with all the
    /// inherited Map fields, and add their custom struct fields afterwards.
    /// RTTs with custom descriptors always are subtypes of the canonical RTT for
    /// the same type, so that canonical RTT is installed as the super-RTT.
    /// The RTT/map of the descriptor itself is provided by the caller as {map}.
    ///
    /// The eventual on-heap object structure will be something like the following,
    /// where (A) is the object returned by this function. There will likely be
    /// many instances of (C), and they will be allocated (much) later, by one or
    /// more {struct.new} instructions that take (A) as input.
    /// (D) is the {map} passed to this function.
    /// Notably, (D) encodes how big (A) is; its instance_size field will have
    /// the {kVariableSizeSentinel}, and it will use the {EncodeInstanceSizeInMap}
    /// machinery to store the actual instance size.
    ///
    ///   Wasm struct (C):          Wasm Custom Map (A):
    ///   +-----------+             +------------+
    ///   | Map       |------------>| Map (D)    |
    ///   +-----------+             +------------+
    ///   | hash      |             | ...        |
    ///   +-----------+             | Map fields |
    ///   | fields... |             | ...        |
    ///   |           |             +------------+
    ///   +-----------+             | fields...  |
    ///                             |            |
    ///                             +------------+
    /// static
    pub unsafe fn AllocateUninitialized(
        isolate: *mut Isolate,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        index: ModuleTypeIndex,
        map: DirectHandle<Map>,
        first_field: DirectHandle<Object>,
    ) -> DirectHandle<Self> {
        let module =
            WasmTrustedInstanceData::module(trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let type_ = WasmModule::type_(module, index);
        // TODO(jkummerow): Figure out support for shared objects.
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        let described_index = WasmModule::canonical_type_id(module, (*type_).describes);
        let rtt_parent = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::managed_object_maps(
                        trusted_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*type_).describes.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // There's always at least one supertype for {rtt_parent}.
        let described_type = WasmModule::type_(module, (*type_).describes);
        let num_supertypes = ((*described_type).subtyping_depth as i32).wrapping_add(1);
        let mut prototype = DirectHandle_JSPrototype::new();
        if (*v8_flags.p()).wasm_js_interop.to_bool()
            && !HeapObject::IsSmi_Object(first_field.internal_op_deref_const_1a7e3())
            && IsJSReceiver_Tagged_HeapObject(Cast_HeapObject_Object_Tagged(
                first_field.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ))
        {
            prototype =
                DirectHandle_JSPrototype::new_T_669::<JSReceiver>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                    JSReceiver,
                >(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSReceiver>(
                        first_field.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ));
            // Optimize {prototype} as prototype, so that {Map::SetPrototype} below
            // won't allocate while trying to do that implicitly.
            if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(prototype.internal_op_deref_const_5a375().base) {
                JSObject::OptimizeAsPrototype(
                    internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                        prototype,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    true,
                );
            }
        }
        let described_size: i32 = if TypeDefinition::is_descriptor(described_type) {
            Self::Size(*(*described_type).struct_type())
        } else {
            WasmStruct::Size(*(*described_type).struct_type())
        };
        let described_instance_type: InstanceType = if TypeDefinition::is_descriptor(described_type) {
            instance_types::WASM_CUSTOM_MAP_TYPE
        } else {
            instance_types::WASM_STRUCT_TYPE
        };
        let descriptor = DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::NewWasmCustomMapUninitialized(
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
            Map::SetPrototype(isolate, DirectHandle::<Map>::new_T_669::<Self>(descriptor), prototype, true);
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
        header_size.wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, index) as i32);
    let field_address = HeapObject::GetFieldAddress(obj, field_offset);
    match field_type.base.kind() {
        kI8 => {
            return {
                rt::local!(v_1, WasmValue);
                WasmValue::ctor(v_1, base_ReadUnalignedValue_usize_28_77a81::<i8>(field_address));
                *v_1
            };
        }
        kI16 => {
            return {
                rt::local!(v_2, WasmValue);
                WasmValue::ctor_i16(v_2, base_ReadUnalignedValue_usize_28_77a81::<i16>(field_address));
                *v_2
            };
        }
        kI32 => {
            return {
                rt::local!(v_3, WasmValue);
                WasmValue::ctor_i32(v_3, base_ReadUnalignedValue_usize_28_77a81::<i32>(field_address));
                *v_3
            };
        }
        kI64 => {
            return {
                rt::local!(v_4, WasmValue);
                WasmValue::ctor_isize(v_4, base_ReadUnalignedValue_usize_28_77a81::<isize>(field_address));
                *v_4
            };
        }
        kF32 => {
            return {
                rt::local!(v_5, WasmValue);
                WasmValue::ctor_f32(v_5, base_ReadUnalignedValue_usize_28_77a81::<f32>(field_address));
                *v_5
            };
        }
        kF64 => {
            return {
                rt::local!(v_6, WasmValue);
                WasmValue::ctor_f64(v_6, base_ReadUnalignedValue_usize_28_77a81::<f64>(field_address));
                *v_6
            };
        }
        kS128 => {
            return {
                rt::local!(v_7, WasmValue);
                WasmValue::ctor_Simd128(v_7, ReadUnalignedValue_Simd128(field_address));
                *v_7
            };
        }
        kF16 => {
            return {
                rt::local!(v_8, WasmValue);
                WasmValue::ctor_f32(
                    v_8,
                    fp16_ieee_to_fp32_value(base_ReadUnalignedValue_usize_28_77a81::<u16>(field_address)),
                );
                *v_8
            };
        }
        kRef | kRefNull => {
            let ref_ = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedField_Object::internal_load_Tagged_HeapObject_i32_07ce6(
                    Tagged_HeapObject::new_HeapObject_ptr(obj),
                    field_offset,
                ),
                Isolate::Current(),
            );
            return {
                rt::local!(v_9, WasmValue);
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

    /// Populates the {js_wrapper} slot with a suitable wrapper object.
    pub unsafe fn CreateJSWrapper(
        isolate: *mut Isolate,
        wasm_custom_map: DirectHandle<Self>,
    ) -> DirectHandle<WasmCustomMapWrapper> {
        let shared = WasmTypeInfo::type_(
            Map::wasm_type_info(wasm_custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Map)
                .op_arrow(),
        )
        .base
        .is_shared();
        // Create a fresh map because WasmCustomMaps are conceptually tied to
        // prototypes and shouldn't share their maps.
        let map_allocation: AllocationType = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            allocation_type::kSharedMap
        } else {
            allocation_type::kMap
        };
        let obj_allocation: AllocationType = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kOld
        };
        let meta_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            Context::meta_map(
                Self::native_context_for_wrapper(wasm_custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow() as *const Context,
            ),
            isolate,
        );
        let kNumProperties: i32 = 0;
        let kInstanceSize = WasmCustomMapWrapper::kHeaderSize;
        let map = Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            meta_map,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
            kInstanceSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            kNumProperties,
            map_allocation,
        );
        let wrapper =
            DirectHandle::<WasmCustomMapWrapper>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSObject,
                WasmCustomMapWrapper,
            >(
                Factory::NewJSObjectFromMap(
                    Isolate::factory(isolate),
                    map,
                    obj_allocation,
                    MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(
                        DirectHandle::<AllocationSite>::null(),
                    ),
                    new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
                ),
                SourceLocation::CurrentIfDebug(),
            ));
        WasmCustomMapWrapper::set_wrapped(
            wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            wasm_custom_map.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        let maybe_prototype = Map::prototype(
            HeapObject::map(wasm_custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        );
        if !IsNull_Tagged_HeapObject(maybe_prototype.base) {
            Map::set_prototype(
                HeapObject::map(wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
                maybe_prototype,
                UPDATE_WRITE_BARRIER,
            );
        }
        Map::set_is_extensible(
            HeapObject::map(wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
            false,
        );
        Self::set_js_wrapper(
            wasm_custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_WasmCustomMapWrapper_Null::internal_new_T_674_418ab::<WasmCustomMapWrapper>(
                wrapper.internal_op_deref_const_6bcd5(),
            ),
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
                    rt::local!(v_1, WasmValue);
                    WasmValue::ctor(v_1, base_ReadUnalignedValue_usize_28_77a81::<i8>(element_address));
                    *v_1
                };
            }
            kI16 => {
                return {
                    rt::local!(v_2, WasmValue);
                    WasmValue::ctor_i16(v_2, base_ReadUnalignedValue_usize_28_77a81::<i16>(element_address));
                    *v_2
                };
            }
            kI32 => {
                return {
                    rt::local!(v_3, WasmValue);
                    WasmValue::ctor_i32(v_3, base_ReadUnalignedValue_usize_28_77a81::<i32>(element_address));
                    *v_3
                };
            }
            kI64 => {
                return {
                    rt::local!(v_4, WasmValue);
                    WasmValue::ctor_isize(v_4, base_ReadUnalignedValue_usize_28_77a81::<isize>(element_address));
                    *v_4
                };
            }
            kF32 => {
                return {
                    rt::local!(v_5, WasmValue);
                    WasmValue::ctor_f32(v_5, base_ReadUnalignedValue_usize_28_77a81::<f32>(element_address));
                    *v_5
                };
            }
            kF64 => {
                return {
                    rt::local!(v_6, WasmValue);
                    WasmValue::ctor_f64(v_6, base_ReadUnalignedValue_usize_28_77a81::<f64>(element_address));
                    *v_6
                };
            }
            kS128 => {
                return {
                    rt::local!(v_7, WasmValue);
                    WasmValue::ctor_Simd128(v_7, ReadUnalignedValue_Simd128(element_address));
                    *v_7
                };
            }
            kF16 => {
                return {
                    rt::local!(v_8, WasmValue);
                    WasmValue::ctor_f32(
                        v_8,
                        fp16_ieee_to_fp32_value(base_ReadUnalignedValue_usize_28_77a81::<u16>(element_address)),
                    );
                    *v_8
                };
            }
            kRef | kRefNull => {
                let ref_ = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    TaggedField_Object::internal_load_Tagged_HeapObject_i32_07ce6(
                        Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
                        element_offset,
                    ),
                    Isolate::Current(),
                );
                return {
                    rt::local!(v_9, WasmValue);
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

    pub unsafe fn SetTaggedElement(this: *mut Self, index: u32, value: DirectHandle<Object>, mode: WriteBarrierMode) {
        TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this).base,
            Self::element_offset(this, index) as i32,
            value.internal_op_deref_const_1a7e3(),
        );
        WriteBarrier::ForValue_Object_Tagged_HeapObject(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base),
            HeapObject::RawMaybeWeakField(
                Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base).op_arrow(),
                Self::element_offset(this, index) as i32,
            ),
            value.internal_op_deref_const_1a7e3(),
            mode,
        );
    }
}

impl WasmTagObject {
    pub unsafe fn New(
        isolate: *mut Isolate,
        sig: *const Signature<ValueType>,
        type_index: CanonicalTypeIndex,
        tag: DirectHandle<HeapObject>,
        trusted_data: DirectHandle<WasmTrustedInstanceData>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let tag_cons = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_tag_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            isolate,
        );
        let tag_object = NewWasmJSObject(isolate, maybe_map, tag_cons, allocation_type::kOld);
        let tag_wrapper =
            internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(tag_object, SourceLocation::CurrentIfDebug());
        Self::set_canonical_type_index(
            tag_wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            type_index.base.index as i32,
        );
        Self::set_tag(
            tag_wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            tag.internal_op_deref_const_e170f(),
            UPDATE_WRITE_BARRIER,
        );
        if !trusted_data.is_null() {
            Self::set_trusted_data(
                tag_wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                trusted_data.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::clear_trusted_data(tag_wrapper.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        tag_wrapper
    }

    /// Checks whether the given {sig} has the same parameter types as the
    /// serialized signature stored within this tag object.
    pub unsafe fn MatchesSignature(this: *mut Self, expected_index: CanonicalTypeIndex) -> bool {
        CanonicalTypeIndex { base: TypeIndex { index: Self::canonical_type_index(this) as u32 } }.op_eq(expected_index)
    }
}

impl WasmCapiFunction {
    /// TODO(clemensb): Remove this accessor.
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
        let it = unordered_map_i32_shared_ptr_WasmWrapperHandle::__Cr_find_i32_ref_const_38bc7(
            &raw const (*this).wrappers_,
            &raw const index,
        );
        if __Cr_op_eq_T_T_7a4cb::<i32, shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>>(
            it,
            unordered_map_i32_shared_ptr_WasmWrapperHandle::end_const(&raw const (*this).wrappers_),
        ) {
            *ret = optional_shared_ptr_WasmWrapperHandle::__Cr_new_nullopt_t_77985(nullopt);
            return;
        }
        *ret = optional_shared_ptr_WasmWrapperHandle::new_798f((*it.op_arrow()).second);
    }

    pub unsafe fn Add(
        this: *mut Self,
        mut index: i32,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        unordered_map_i32_shared_ptr_WasmWrapperHandle::emplace_i32_ref_c3aa(
            &raw mut (*this).wrappers_,
            &raw mut index,
            &raw mut wrapper_handle,
        );
    }

    pub unsafe fn Remove(this: *mut Self, index: i32) {
        unordered_map_i32_shared_ptr_WasmWrapperHandle::__Cr_erase_i32_ref_04f3d(
            &raw mut (*this).wrappers_,
            &raw const index,
        );
    }
}

pub unsafe fn SetForNonWrapper_WasmDispatchTable(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    index: i32,
    implicit_arg: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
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
        HeapObject::WriteField::<u32>(
            dispatch_table.op_arrow() as *const HeapObject,
            (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
            call_target.value(),
        );
    }
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        internal_TrustedCast_T_SourceLocation_390_8b37f::<WasmTrustedInstanceData, TrustedObject>(
            implicit_arg,
            SourceLocation::CurrentIfDebug(),
        ),
    );
    WriteBarrier::ForValue_Tagged_HeapObject::<WasmTrustedInstanceData>(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            dispatch_table.op_arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField::<u32>(
        dispatch_table.op_arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        sig_id.base.index,
    );
}

pub unsafe fn SetForNonWrapper_WasmDispatchTableForImports(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject>,
    index: i32,
    implicit_arg: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    call_target: WasmCodePointer,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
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
        HeapObject::WriteField::<u32>(
            dispatch_table.op_arrow() as *const HeapObject,
            (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
            call_target.value(),
        );
    }
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        internal_TrustedCast_T_SourceLocation_390_8b37f::<WasmTrustedInstanceData, TrustedObject>(
            implicit_arg,
            SourceLocation::CurrentIfDebug(),
        ),
    );
    WriteBarrier::ForValue_Tagged_HeapObject::<WasmTrustedInstanceData>(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            dispatch_table.op_arrow() as *const HeapObject,
            offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        ),
        implicit_arg,
        UPDATE_WRITE_BARRIER,
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls that don't go to a WasmToJS wrapper.
    /// Wrappers are special since we own the CPT entries for the wrappers.
    /// {implicit_arg} has to be a WasmTrustedInstanceData.
    pub unsafe fn SetForNonWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        call_target: WasmCodePointer,
        sig_id: CanonicalTypeIndex,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        SetForNonWrapper_WasmDispatchTable(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            implicit_arg,
            call_target,
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    /// Set an entry for indirect calls that don't go to a WasmToJS wrapper.
    /// Wrappers are special since we own the CPT entries for the wrappers.
    /// {implicit_arg} has to be a WasmTrustedInstanceData.
    pub unsafe fn SetForNonWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
        call_target: WasmCodePointer,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        SetForNonWrapper_WasmDispatchTableForImports(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            implicit_arg,
            call_target,
            CanonicalTypeIndex::Invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn SetForWrapper_WasmDispatchTable(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    index: i32,
    implicit_arg: internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
    mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    rt::check!(
        FlagValues::wasm_jitless.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.op_arrow())
            || !WasmCode::is_dying_const(WasmWrapperHandle::code(wrapper_handle.op_arrow())),
        V8_Fatal,
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTable::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTable::OffsetOf(index);
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
        internal_TrustedCast_T_SourceLocation_390_8b37f::<WasmImportData, TrustedObject>(
            implicit_arg,
            SourceLocation::CurrentIfDebug(),
        ),
    );
    WriteBarrier::ForValue_Tagged_HeapObject::<WasmImportData>(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            dispatch_table.op_arrow() as *const HeapObject,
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
        HeapObject::WriteField::<u32>(
            dispatch_table.op_arrow() as *const HeapObject,
            (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
            WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()).value(),
        );
        WasmDispatchTableData::Add(
            WasmDispatchTable::offheap_data(dispatch_table.op_arrow()),
            index,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField::<u32>(
        dispatch_table.op_arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        sig_id.base.index,
    );
}

pub unsafe fn SetForWrapper_WasmDispatchTableForImports(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject>,
    index: i32,
    implicit_arg: internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
    mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
    sig_id: CanonicalTypeIndex,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
    let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
    rt::check!(
        FlagValues::wasm_jitless.to_bool()
            || !WasmWrapperHandle::has_code(wrapper_handle.op_arrow())
            || !WasmCode::is_dying_const(WasmWrapperHandle::code(wrapper_handle.op_arrow())),
        V8_Fatal,
        c"v8_flags.wasm_jitless || !wrapper_handle->has_code() || !wrapper_handle->code()->is_dying()"
    );
    let _cmp = CmpLTImpl_u32_u32(index as u32, WasmDispatchTableForImports::length(dispatch_table.op_arrow()) as u32);
    rt::check!(_cmp, V8_Fatal, c"static_cast<std::make_unsigned_t<decltype(index)>>(index) < static_cast<std::make_unsigned_t<decltype(dispatch_table->length())>>(dispatch_table->length())");
    let offset = WasmDispatchTableForImports::OffsetOf(index);
    TrustedObject::WriteProtectedPointerField(
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTableForImports::kImplicitArgBias as i32),
        internal_TrustedCast_T_SourceLocation_390_8b37f::<WasmImportData, TrustedObject>(
            implicit_arg,
            SourceLocation::CurrentIfDebug(),
        ),
    );
    WriteBarrier::ForValue_Tagged_HeapObject::<WasmImportData>(
        dispatch_table.base,
        HeapObject::RawMaybeWeakField(
            dispatch_table.op_arrow() as *const HeapObject,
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
        HeapObject::WriteField::<u32>(
            dispatch_table.op_arrow() as *const HeapObject,
            (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
            WasmWrapperHandle::code_pointer(wrapper_handle.op_arrow()).value(),
        );
        WasmDispatchTableData::Add(
            WasmDispatchTableForImports::offheap_data(dispatch_table.op_arrow()),
            index,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle),
        );
    }
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn SetForWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
        sig_id: CanonicalTypeIndex,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        SetForWrapper_WasmDispatchTable(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            implicit_arg,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
            sig_id,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    /// Set an entry for indirect calls to a WasmToJS wrapper.
    pub unsafe fn SetForWrapper(
        this: *mut Self,
        index: i32,
        implicit_arg: internal_Tagged_c3d49<WasmImportData, Tagged_HeapObject>,
        mut wrapper_handle: shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle>,
        new_or_existing: WasmDispatchTable_NewOrExistingEntry,
    ) {
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        // V8_ENABLE_DRUMBRAKE
        SetForWrapper_WasmDispatchTableForImports(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            implicit_arg,
            shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_8c1f9(&raw mut wrapper_handle),
            CanonicalTypeIndex::Invalid(),
            new_or_existing,
        );
    }
}

pub unsafe fn DispatchTableClear_WasmDispatchTable(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTable, Tagged_HeapObject>,
    index: i32,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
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
        dispatch_table.op_arrow() as *mut TrustedObject,
        offset.wrapping_add(WasmDispatchTable::kImplicitArgBias as i32),
    );
    HeapObject::WriteField::<u32>(
        dispatch_table.op_arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::kTargetBias),
        kInvalidWasmCodePointer.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
    HeapObject::WriteField::<i32>(
        dispatch_table.op_arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTable::kSigBias),
        -1,
    );
}

pub unsafe fn DispatchTableClear_WasmDispatchTableForImports(
    dispatch_table: internal_Tagged_c3d49<WasmDispatchTableForImports, Tagged_HeapObject>,
    index: i32,
    new_or_existing: WasmDispatchTable_NewOrExistingEntry,
) {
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
    HeapObject::WriteField::<u32>(
        dispatch_table.op_arrow() as *const HeapObject,
        (offset as usize).wrapping_add(WasmDispatchTableForImports::kTargetBias),
        kInvalidWasmCodePointer.value(),
    );
    // WasmDispatchTableForImports does not store signatures (no kSigBias).
}

impl WasmDispatchTable {
    pub unsafe fn Clear(this: *mut Self, index: i32, new_or_existing: WasmDispatchTable_NewOrExistingEntry) {
        if new_or_existing == Self::kExistingEntry {
            rt::check!(Self::table_type(this).base.is_nullable(), V8_Fatal, c"table_type().is_nullable()");
        }
        DispatchTableClear_WasmDispatchTable(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            new_or_existing,
        );
    }
}

impl WasmDispatchTableForImports {
    pub unsafe fn Clear(this: *mut Self, index: i32, new_or_existing: WasmDispatchTable_NewOrExistingEntry) {
        DispatchTableClear_WasmDispatchTableForImports(
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
            index,
            new_or_existing,
        );
    }

    pub unsafe fn MaybeGetWrapperHandle(ret: *mut optional_shared_ptr_WasmWrapperHandle, this: *mut Self, index: i32) {
        WasmDispatchTableData::MaybeGetWrapperHandle(ret, Self::offheap_data(this), index);
    }
}

impl WasmDispatchTable {
    pub unsafe fn AddUse(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<Self>,
        instance: DirectHandle<WasmTrustedInstanceData>,
        table_index: i32,
    ) {
        let uses = Self::MaybeGrowUsesList(isolate, dispatch_table);
        let cursor = GetUsedLength(uses);
        // {MaybeGrowUsesList} ensures that we have enough capacity.
        SetEntry(uses, cursor, instance.internal_op_deref_const_6bcd5(), table_index);
        SetUsedLength(uses, cursor.wrapping_add(2));
    }

    /// Internal helpers for management of the uses list. These could be factored
    /// out into a class similar to WeakArrayList if there are additional use
    /// cases for them.
    /// The first slot in the list is the used length. After that, we store
    /// pairs of <instance, table_index>.
    pub unsafe fn MaybeGrowUsesList(
        isolate: *mut Isolate,
        dispatch_table: DirectHandle<Self>,
    ) -> internal_Tagged_c3d49<ProtectedWeakFixedArray, Tagged_HeapObject> {
        let mut uses = Self::protected_uses(dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            uses.op_arrow() as *const TrustedFixedArrayBase,
        ));
        if capacity == 0 {
            let kInitialLength: u32 = 3; // 1 slot + 1 pair.
            let new_uses = DirectHandle::<ProtectedWeakFixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewProtectedWeakFixedArray_u32_49e0a(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    kInitialLength,
                ),
            );
            SetUsedLength(new_uses.internal_op_deref_const_6bcd5(), kReservedSlotOffset);
            Self::set_protected_uses(
                dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                new_uses.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            return new_uses.internal_op_deref_const_6bcd5();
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
                if TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(uses.op_arrow() as *const TaggedArrayBase_0a70, i)
                    .base
                    .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                {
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
        let uses_handle = DirectHandle::<ProtectedWeakFixedArray>::internal_new_T_Isolate_ptr_439a9(uses, isolate);
        uses = internal_Tagged_c3d49::<ProtectedWeakFixedArray, Tagged_HeapObject>::new();
        let old_entries = capacity >> 1; // Two slots per entry.
        let new_entries = old_entries.wrapping_add(1).max(old_entries.wrapping_add(old_entries >> 1));
        let new_capacity = new_entries.wrapping_mul(2).wrapping_add(kReservedSlotOffset as u32);
        let new_uses = DirectHandle::<ProtectedWeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewProtectedWeakFixedArray_u32_49e0a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_capacity,
            ),
        );
        // The allocation could have triggered GC, freeing more entries.
        // The previous compaction's {write_cursor} is the new upper bound on
        // existing entries.
        used_length = write_cursor;
        uses = uses_handle.internal_op_deref_const_6bcd5();
        write_cursor = kReservedSlotOffset as u32;
        let mut i = kReservedSlotOffset as u32;
        while i < used_length {
            'next: {
                if TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(uses.op_arrow() as *const TaggedArrayBase_0a70, i)
                    .base
                    .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                {
                    break 'next;
                }
                CopyEntry(new_uses.internal_op_deref_const_6bcd5(), write_cursor as i32, uses, i as i32);
                write_cursor = write_cursor.wrapping_add(2);
            }
            i = i.wrapping_add(2);
        }
        SetUsedLength(new_uses.internal_op_deref_const_6bcd5(), write_cursor as i32);
        Self::set_protected_uses(
            dispatch_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            new_uses.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        new_uses.internal_op_deref_const_6bcd5()
    }

    pub unsafe fn Grow(isolate: *mut Isolate, old_table: DirectHandle<Self>, new_length: u32) -> DirectHandle<Self> {
        let old_length = Self::length(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        // This method should only be called if we actually grow. For sandbox
        // purposes we also want to ensure tables can never shrink below their
        // static minimum size.
        let _cmp = CmpLTImpl_u32_u32(old_length, new_length);
        rt::check!(_cmp, V8_Fatal, c"old_length < new_length");
        // We should never try to grow the empty dispatch table; it has a too generic
        // type.
        rt::check!(
            !old_table.is_identical_to::<Self>(Factory::empty_wasm_dispatch_table(Isolate::factory(isolate))),
            V8_Fatal,
            c"!old_table.is_identical_to( isolate->factory()->empty_wasm_dispatch_table())"
        );
        let old_capacity = Self::capacity(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32;
        // Catch possible corruption. {new_length} is computed from untrusted data.
        let _cmp = CmpLEImpl_u32_u32(new_length, max_table_size());
        rt::check!(_cmp, V8_Fatal, c"new_length <= wasm::max_table_size()");
        // {old_length} and {old_capacity} are read from trusted space, so we trust
        // them. The DCHECKs give fuzzers a chance to catch potential bugs.
        if new_length < old_capacity {
            Release_Store_i32(
                HeapObject::ptr(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .wrapping_add(Self::kLengthOffset)
                    .wrapping_sub(kHeapObjectTag as usize) as *mut i32,
                new_length as i32,
            );
            // All fields within the old capacity are already cleared (see below).
            return old_table;
        }
        // Grow table exponentially to guarantee amortized constant allocation and gc
        // time.
        let limit = (Self::kMaxLength as u32).min(max_table_size());
        let max_grow = limit.wrapping_sub(old_capacity);
        let min_grow = new_length.wrapping_sub(old_capacity);
        let _cmp = CmpLEImpl_u32_u32(min_grow, max_grow);
        rt::check!(_cmp, V8_Fatal, c"min_grow <= max_grow");
        // Grow by old capacity, and at least by 8. Clamp to min_grow and max_grow.
        let exponential_grow = old_capacity.max(8);
        let grow = *clamp_u32(&raw const exponential_grow, &raw const min_grow, &raw const max_grow);
        let new_capacity = old_capacity.wrapping_add(grow);
        let new_table = Factory::NewWasmDispatchTable(
            Isolate::factory(isolate),
            new_capacity as i32,
            Self::table_type(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        // Writing non-atomically is fine here because this is a freshly allocated
        // object.
        HeapObject::WriteField::<i32>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            Self::kLengthOffset,
            new_length as i32,
        );
        for i in 0..old_length {
            let call_target = Self::target(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i as i32);
            let implicit_arg =
                Self::implicit_arg(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i as i32);
            if implicit_arg.base.op_eq::<1>(Smi::zero().base) {
                DispatchTableClear_WasmDispatchTable(
                    new_table.internal_op_deref_const_6bcd5(),
                    i as i32,
                    Self::kNewEntry,
                );
                continue;
            }
            let offset = Self::OffsetOf(i as i32);
            if !FlagValues::wasm_jitless.to_bool() {
                HeapObject::WriteField::<u32>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                    (offset as usize).wrapping_add(Self::kTargetBias),
                    call_target.value(),
                );
            }
            TrustedObject::WriteProtectedPointerField(
                new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TrustedObject,
                offset.wrapping_add(Self::kImplicitArgBias as i32),
                internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                    implicit_arg,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
            WriteBarrier::ForValue_Object_Tagged_HeapObject(
                new_table.internal_op_deref_const_6bcd5().base,
                HeapObject::RawMaybeWeakField(
                    new_table.internal_op_deref_const_6bcd5().op_arrow() as *const HeapObject,
                    offset.wrapping_add(Self::kImplicitArgBias as i32),
                ),
                implicit_arg,
                UPDATE_WRITE_BARRIER,
            );
            HeapObject::WriteField::<u32>(
                new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                (offset as usize).wrapping_add(Self::kSigBias),
                Self::sig(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i as i32).base.index,
            );
        }
        if Self::has_protected_offheap_data(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            unordered_map_i32_shared_ptr_WasmWrapperHandle::op_assign_unordered_map_i32_shared_ptr_WasmWrapperHandle_ref(&raw mut (*Self::offheap_data(new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow())).wrappers_, &raw mut (*Self::offheap_data(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow())).wrappers_);
        }
        // Update users.
        let uses = Self::protected_uses(old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::set_protected_uses(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            uses,
            UPDATE_WRITE_BARRIER,
        );
        let used_length = GetUsedLength(uses);
        let mut i = kReservedSlotOffset;
        while i < used_length {
            'next: {
                if TaggedArrayBase_0a70::internal_get_u32_const_1d3fa(
                    uses.op_arrow() as *const TaggedArrayBase_0a70,
                    i as u32,
                )
                .base
                .IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                {
                    break 'next;
                }
                let instance = GetInstance(uses, i);
                let table_index = GetTableIndex(uses, i);
                TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
                    WasmTrustedInstanceData::dispatch_tables(instance.op_arrow()).op_arrow()
                        as *mut TaggedArrayBase_a8fc,
                    table_index as u32,
                    Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<Self>(
                        new_table.internal_op_deref_const_6bcd5(),
                    ),
                    kDefaultMode,
                );
                if table_index == 0 {
                    WasmTrustedInstanceData::set_dispatch_table0(
                        instance.op_arrow(),
                        new_table.internal_op_deref_const_6bcd5(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        // Make the old table inaccessible to avoid dangling uses via in-sandbox
        // corruption.
        ExposedTrustedObject::Unpublish(
            old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut ExposedTrustedObject,
            IsolateForSandbox::new_Isolate(isolate),
        );
        // As an additional layer of defense against stale pointers from other
        // trusted objects, we also clear the old table.
        Self::set_protected_uses(
            old_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Factory::empty_protected_weak_fixed_array(Isolate::factory(isolate)).internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        for i in 0..old_length {
            // Note: We pass `kNewEntry` here since the offheap data was already moved
            // to the new table and we do not want to update anything there.
            DispatchTableClear_WasmDispatchTable(old_table.internal_op_deref_const_6bcd5(), i as i32, Self::kNewEntry);
        }
        new_table
    }
}

impl WasmCapiFunction {
    /// Checks whether the given {sig} has the same parameter types as the
    /// serialized signature stored within this C-API function object.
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
    pub unsafe fn New(
        isolate: *mut Isolate,
        exception_tag: DirectHandle<WasmExceptionTag>,
        size: i32,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let values = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                size as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        Self::New_DirectHandle_FixedArray(isolate, exception_tag, values, maybe_map)
    }

    pub unsafe fn New_DirectHandle_FixedArray(
        isolate: *mut Isolate,
        exception_tag: DirectHandle<WasmExceptionTag>,
        values: DirectHandle<FixedArray>,
        maybe_map: MaybeDirectHandle<Map>,
    ) -> DirectHandle<Self> {
        let exception_cons = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
            Context::wasm_exception_constructor(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        let exception = NewWasmJSObject(isolate, maybe_map, exception_cons, allocation_type::kYoung);
        JSObject::InObjectPropertyPutAtIndex(
            exception.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::kTagIndex as i32,
            Tagged_Object::new_TaggedImpl_1_usize(exception_tag.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        JSObject::InObjectPropertyPutAtIndex(
            exception.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::kValuesIndex as i32,
            Tagged_Object::new_TaggedImpl_1_usize(values.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
        internal_Cast_T_SourceLocation_520_cef79::<JSObject, Self>(exception, SourceLocation::CurrentIfDebug())
    }

    /// The below getters return {undefined} in case the given exception package
    /// does not carry the requested values (i.e. is of a different type).
    pub unsafe fn GetExceptionTag(
        isolate: *mut Isolate,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object> {
        let mut tag = DirectHandle::<Object>::new();
        if JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(exception_package),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_wasm_exception_tag_symbol_08f39(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut tag)
        {
            return tag;
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }

    pub unsafe fn GetExceptionValues(
        isolate: *mut Isolate,
        exception_package: DirectHandle<Self>,
    ) -> DirectHandle<Object> {
        let mut values = DirectHandle::<Object>::new();
        if JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            DirectHandle::<JSReceiver>::new_T_669::<Self>(exception_package),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
                FactoryBase::<Factory>::internal_wasm_exception_values_symbol_d2964(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_ToHandle_T_const_35_257d1(&raw mut values)
        {
            return values;
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        )
    }
}

pub unsafe fn EncodeI32ExceptionValue(encoded_values: DirectHandle<FixedArray>, encoded_index: *mut u32, value: u32) {
    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        encoded_values.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        {
            let v_1 = *encoded_index;
            *encoded_index = v_1.wrapping_add(1);
            v_1
        },
        Smi::FromInt((value >> 16) as i32),
    );
    TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
        encoded_values.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        {
            let v_2 = *encoded_index;
            *encoded_index = v_2.wrapping_add(1);
            v_2
        },
        Smi::FromInt((value & 0xffff) as i32),
    );
}

pub unsafe fn EncodeI64ExceptionValue(encoded_values: DirectHandle<FixedArray>, encoded_index: *mut u32, value: usize) {
    EncodeI32ExceptionValue(encoded_values, encoded_index, (value >> 32) as u32);
    EncodeI32ExceptionValue(encoded_values, encoded_index, value as u32);
}

pub unsafe fn DecodeI32ExceptionValue(
    encoded_values: DirectHandle<FixedArray>,
    encoded_index: *mut u32,
    value: *mut u32,
) {
    let msb = Cast_Smi_Object_Tagged(
        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            encoded_values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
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
        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            encoded_values.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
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
    encoded_values: DirectHandle<FixedArray>,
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
    /// Determines the size of the array holding all encoded exception values.
    pub unsafe fn GetEncodedSize_WasmModule_ptr(module: *const WasmModule, tag: *const WasmTag) -> u32 {
        let index = WasmModule::canonical_sig_id(module, (*tag).sig_index);
        let csig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), index);
        Self::GetEncodedSize(csig)
    }

    pub unsafe fn GetEncodedSize(sig: *const CanonicalSig) -> u32 {
        let mut encoded_size: u32 = 0;
        for i in 0..Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) {
            match Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i).base.kind()
            {
                kI32 | kF32 => {
                    encoded_size = encoded_size.wrapping_add(2);
                }
                kI64 | kF64 => {
                    encoded_size = encoded_size.wrapping_add(4);
                }
                kS128 => {
                    encoded_size = encoded_size.wrapping_add(8);
                }
                kRef | kRefNull => {
                    encoded_size = encoded_size.wrapping_add(1);
                }
                kVoid | kTop | kBottom | kI8 | kI16 | kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        encoded_size
    }
}

impl WasmExportedFunction {
    pub unsafe fn IsWasmExportedFunction(object: Tagged_Object) -> bool {
        if !IsJSFunction(object) {
            return false;
        }
        let js_function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            object,
            SourceLocation::CurrentIfDebug(),
        );
        let isolate = GetCurrentIsolateForSandbox();
        let code = JSFunction::code(js_function.op_arrow(), isolate);
        // V8_ENABLE_DRUMBRAKE
        if code_kind::JS_TO_WASM_FUNCTION != Code::kind(code.op_arrow())
            && Code::builtin_id(code.op_arrow()) != builtin::JSToWasmWrapper
            && Code::builtin_id(code.op_arrow()) != builtin::WasmStressSwitch
        {
            return false;
        }
        let mut function_data = internal_Tagged_c3d49::<WasmExportedFunctionData, Tagged_HeapObject>::new();
        let has_function_data = TryCast_d8c6(
            SharedFunctionInfo::GetTrustedData(JSFunction::shared(js_function.op_arrow()).op_arrow(), isolate),
            &raw mut function_data,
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
        let js_function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            object,
            SourceLocation::CurrentIfDebug(),
        );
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
        embedder_data: DirectHandle<CppGCManagedBase>,
        sig: *const CanonicalSig,
    ) -> DirectHandle<Self> {
        // TODO(jkummerow): Install a JavaScript wrapper. For now, calling
        // these functions directly is unsupported; they can only be called
        // from Wasm code.

        // To support simulator builds, we potentially have to redirect the
        // call target (which is an address pointing into the C++ binary).
        call_target =
            ExternalReference::address(&ExternalReference::Create_usize(call_target, ExternalReference::BUILTIN_CALL));
        let rtt =
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_wasm_func_ref_map_eeb8e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        let fun_data =
            Factory::NewWasmCapiFunctionData(Isolate::factory(isolate), call_target, embedder_data, rtt, sig);
        let shared = Factory::NewSharedFunctionInfoForWasmCapiFunction(Isolate::factory(isolate), fun_data);
        let result: DirectHandle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                shared,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
            );
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
                Factory_JSFunctionBuilder::set_code(
                    t_1,
                    DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
                        Isolate::builtins(isolate),
                        builtin::Illegal,
                    )),
                ),
            ))
        };
        WasmInternalFunction::set_external(
            WasmFunctionData::internal(
                fun_data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
            )
            .op_arrow(),
            Tagged_Union_JSFunction_Undefined::internal_new_T_674_418ab::<JSFunction>(
                result.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        internal_Cast_T_SourceLocation_520_cef79::<JSFunction, Self>(result, SourceLocation::CurrentIfDebug())
    }
}

pub unsafe fn CreateJSFunctionForWasmWrapper(
    isolate: *mut Isolate,
    instance_data: DirectHandle<WasmTrustedInstanceData>,
    func_ref: DirectHandle<WasmFuncRef>,
    internal_function: DirectHandle<WasmInternalFunction>,
    arity: i32,
    wrapper: DirectHandle<Code>,
    func_index: i32,
    promise: Promise,
) -> DirectHandle<JSFunction> {
    let factory = Isolate::factory(isolate);
    let function_data = Factory::NewWasmExportedFunctionData(
        factory,
        instance_data,
        func_ref,
        internal_function,
        (*v8_flags.p()).wasm_wrapper_tiering_budget.to_i32(),
        promise,
    );
    let name =
        DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::SizeToString(factory, func_index as usize, true));
    let shared = Factory::NewSharedFunctionInfoForWasmExportedFunction(factory, name, function_data, arity, kAdapt);
    let function_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::wasm_exported_function_map(isolate));
    let context = DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate));
    let js_function: DirectHandle<JSFunction> = {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            t_1,
            isolate,
            shared,
            DirectHandle::<Context>::new_T_669::<NativeContext>(context),
        );
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory_JSFunctionBuilder::Build(
            Factory_JSFunctionBuilder::set_code(Factory_JSFunctionBuilder::set_map(t_1, function_map), wrapper),
        ))
    };
    // According to the spec, exported and promising functions should not have a
    // [[Construct]] method.
    if WasmTrustedInstanceData::has_instance_object(instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    {
        SharedFunctionInfo::set_script(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            WasmModuleObject::script(
                WasmTrustedInstanceData::module_object(
                    instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow(),
            )
            .base,
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    } else {
        SharedFunctionInfo::set_script(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base,
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
    }
    js_function
}

impl WasmExportedFunction {
    pub unsafe fn New(
        isolate: *mut Isolate,
        instance_data: DirectHandle<WasmTrustedInstanceData>,
        func_ref: DirectHandle<WasmFuncRef>,
        internal_function: DirectHandle<WasmInternalFunction>,
        arity: i32,
        export_wrapper: DirectHandle<Code>,
        func_index: i32,
    ) -> DirectHandle<Self> {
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
            internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_JSFunction_Undefined::internal_new_T_674_418ab::<JSFunction>(
                js_function.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        internal_Cast_T_SourceLocation_520_cef79::<JSFunction, Self>(js_function, SourceLocation::CurrentIfDebug())
    }
}

/// Creates a JS wrapper function for `WebAssembly.promising(wasm_fn)`. Unlike
/// `WasmExportedFunction`, the returned function is a plain JS function rather
/// than a WebAssembly Exported Function.
pub unsafe fn NewPromisingWasmFunction(
    isolate: *mut Isolate,
    data: DirectHandle<WasmExportedFunctionData>,
) -> DirectHandle<JSFunction> {
    let instance_data = DirectHandle::<WasmTrustedInstanceData>::internal_new_T_Isolate_ptr_439a9(
        WasmExportedFunctionData::instance_data(data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let func_ref = DirectHandle::<WasmFuncRef>::internal_new_T_Isolate_ptr_439a9(
        WasmFunctionData::func_ref(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
        ),
        isolate,
    );
    let internal_function = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
        WasmFunctionData::internal(
            data.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const WasmFunctionData
        ),
        isolate,
    );
    let sig = WasmInternalFunction::sig(internal_function.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let wrapper: DirectHandle<Code> = if IsJSCompatibleSignature(sig) {
        DirectHandle::<Code>::internal_new_T_674_f08ef(Builtins::code_handle(
            Isolate::builtins(isolate),
            builtin::WasmPromising,
        ))
    } else {
        WasmExportedFunction::GetWrapper(isolate, sig)
    };
    CreateJSFunctionForWasmWrapper(
        isolate,
        instance_data,
        func_ref,
        internal_function,
        Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32,
        wrapper,
        WasmExportedFunctionData::function_index(data.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        kPromise,
    )
}

impl WasmExportedFunction {
    /// Return a null-terminated string with the debug name in the form
    /// 'js-to-wasm:<sig>'.
    pub unsafe fn GetDebugName(sig: *const CanonicalSig) -> unique_ptr_i8_array {
        // prefix + parameters + delimiter + returns + zero byte
        let len: usize = 11usize
            .wrapping_add(Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>).size())
            .wrapping_add(2);
        let mut buffer = rt::room!(UniqueArray<i8, *mut i8>);
        UniqueArray::<i8, *mut i8>::base_New_usize_ecb4d(&raw mut buffer, len);
        let _buffer = rt::guard(&raw mut buffer);
        rt::memcpy_inline(
            UniqueArray::<i8, *mut i8>::begin(&raw const buffer) as *mut rt::c_void,
            WasmExportedFunction_GetDebugName_kPrefix.p() as *const rt::c_void,
            11usize,
        );
        PrintSignature(
            base_Vector_02473::<i8>::new_T_59(UniqueArray::<i8, *mut i8>::base_subspan_usize_usize_const_a4915(
                &raw const buffer,
                11,
                dynamic_extent,
            )),
            sig,
            b':' as i8,
        );
        UniqueArray::<i8, *mut i8>::base_ReleaseData_a075d(&raw mut buffer)
    }
}

pub static WasmExportedFunction_GetDebugName_kPrefix: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"js-to-wasm:"));

pub unsafe fn CreateStructMap(
    isolate: *mut Isolate,
    struct_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
    opt_native_context: DirectHandle<NativeContext>,
) -> DirectHandle<Map> {
    let type_ = TypeCanonicalizer::LookupStruct(GetTypeCanonicalizer(), struct_index);
    let shared = TypeCanonicalizer::IsShared(GetTypeCanonicalizer(), struct_index);
    let inobject_properties: i32 = 0;
    // We have to use the variable size sentinel because the instance size
    // stored directly in a Map is capped at 255 pointer sizes.
    let map_instance_size = kVariableSizeSentinel;
    let real_instance_size: i32;
    let instance_type: InstanceType;
    if StructTypeBase::is_descriptor(type_ as *const StructTypeBase)
        && (*v8_flags.p()).wasm_merged_descriptors.to_bool()
    {
        instance_type = instance_types::WASM_CUSTOM_MAP_TYPE;
        real_instance_size = WasmCustomMap::Size_CanonicalStructType_ptr(type_);
    } else {
        instance_type = instance_types::WASM_STRUCT_TYPE;
        real_instance_size = WasmStruct::Size_CanonicalStructType_ptr(type_);
    }
    // TODO(jkummerow): If NO_ELEMENTS were supported, we could use that here.
    let elements_kind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = kWasmBottom.base.to_CanonicalValueType();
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
    // TODO(manoskouk): Combine `shared` with contextful maps.
    let map: DirectHandle<Map> = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
        Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_meta_map_46546(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kSharedMap,
        )
    } else if opt_native_context.is_null() {
        DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        ))
    } else {
        Factory::NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
            Isolate::factory(isolate),
            opt_native_context,
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        )
    };
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.internal_op_deref_const_6bcd5().base, shared));
    Map::set_wasm_type_info(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        type_info.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    Map::set_is_extensible(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
    WasmStruct::EncodeInstanceSizeInMap(real_instance_size, map.internal_op_deref_const_6bcd5());
    map
}

pub unsafe fn CreateArrayMap(
    isolate: *mut Isolate,
    array_index: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let type_ = TypeCanonicalizer::LookupArray(GetTypeCanonicalizer(), array_index);
    let element_type = (*type_).element_type();
    let shared = TypeCanonicalizer::IsShared(GetTypeCanonicalizer(), array_index);
    let inobject_properties: i32 = 0;
    let map_instance_size = kVariableSizeSentinel;
    let instance_type = instance_types::WASM_ARRAY_TYPE;
    let elements_kind = TERMINAL_FAST_ELEMENTS_KIND;
    let heaptype = CanonicalValueType::Ref(array_index, shared, ref_type_kind::kArray);
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        element_type,
        opt_rtt_parent,
        num_supertypes,
        shared,
    );
    let map: DirectHandle<Map> = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
        Factory::NewMapWithMetaMap(
            Isolate::factory(isolate),
            DirectHandle::<Map>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_meta_map_46546(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kSharedMap,
        )
    } else {
        DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextlessMap(
            Isolate::factory(isolate),
            instance_type,
            map_instance_size,
            elements_kind,
            inobject_properties,
            allocation_type::kMap,
        ))
    };
    let _publish_guard =
        rt::scoped(SharedObjectConditionalSafePublishGuard::new(map.internal_op_deref_const_6bcd5().base, shared));
    Map::set_wasm_type_info(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        type_info.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    Map::SetInstanceDescriptors(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        FactoryBase::<Factory>::internal_empty_descriptor_array_f51e2(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )
        .internal_op_deref_const_a21ff(),
        0,
        SKIP_WRITE_BARRIER,
    );
    Map::set_is_extensible(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
    WasmArray::EncodeElementSizeInMap(element_type.base.value_kind_size() as i32, map.internal_op_deref_const_6bcd5());
    map
}

pub unsafe fn CreateFuncRefMap(
    isolate: *mut Isolate,
    type_: CanonicalTypeIndex,
    opt_rtt_parent: DirectHandle<Map>,
    num_supertypes: i32,
) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_FUNC_REF_TYPE;
    let elements_kind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = kWasmBottom.base.to_CanonicalValueType();
    let heaptype = CanonicalValueType::Ref(
        type_,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kFunction,
    );
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        opt_rtt_parent,
        num_supertypes,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
    );
    let kInstanceSize = WasmFuncRef::kSize;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextlessMap(
        Isolate::factory(isolate),
        instance_type,
        kInstanceSize,
        elements_kind,
        inobject_properties,
        allocation_type::kMap,
    ));
    Map::set_wasm_type_info(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        type_info.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    map
}

pub unsafe fn CreateContRefMap(isolate: *mut Isolate, type_: CanonicalTypeIndex) -> DirectHandle<Map> {
    let inobject_properties: i32 = 0;
    let instance_type = instance_types::WASM_CONTINUATION_OBJECT_TYPE;
    let elements_kind = TERMINAL_FAST_ELEMENTS_KIND;
    let no_array_element = kWasmBottom.base.to_CanonicalValueType();
    let heaptype = CanonicalValueType::Ref(
        type_,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ref_type_kind::kCont,
    );
    let type_info = Factory::NewWasmTypeInfo(
        Isolate::factory(isolate),
        heaptype,
        no_array_element,
        DirectHandle::<Map>::new(),
        0,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
    );
    let kInstanceSize = WasmContinuationObject::kSize;
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextlessMap(
        Isolate::factory(isolate),
        instance_type,
        kInstanceSize,
        elements_kind,
        inobject_properties,
        allocation_type::kMap,
    ));
    Map::set_wasm_type_info(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        type_info.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    map
}

impl WasmExternalFunction {
    pub unsafe fn IsWasmExternalFunction(object: Tagged_Object) -> bool {
        WasmExportedFunction::IsWasmExportedFunction(object) || WasmCapiFunction::IsWasmCapiFunction(object)
    }
}

impl WasmExceptionTag {
    pub unsafe fn New(isolate: *mut Isolate, mut index: i32) -> DirectHandle<Self> {
        FactoryBase::<Factory>::New_WasmExceptionTag_1_i32_ref(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            &raw mut index,
        )
    }
}

/// Tries to canonicalize a HeapNumber to an i31ref Smi. If it fails, tries to
/// share the input if necessary; otherwise returns the original HeapNumber.
pub unsafe fn CanonicalizeHeapNumber(
    number: DirectHandle<Object>,
    isolate: *mut Isolate,
    is_shared: StrongAlias<SharedFlagTag, bool>,
) -> DirectHandle<Object> {
    let heap_number =
        internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(number, SourceLocation::CurrentIfDebug());
    let double_value = HeapNumber::value(heap_number.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if double_value >= kInt31MinValue as f64
        && double_value <= kInt31MaxValue as f64
        && !IsMinusZero(double_value)
        && double_value == FastI2D(FastD2I(double_value))
    {
        return DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
            Smi::FromInt(FastD2I(double_value)),
            isolate,
        ));
    }
    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
        && !HeapLayout::InAnySharedSpace(heap_number.internal_op_deref_const_6bcd5().base)
    {
        return DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber_5(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                double_value,
            ),
        );
    }
    number
}

/// Tries to canonicalize a Smi into an i31 Smi. Returns a HeapNumber if it
/// fails.
pub unsafe fn CanonicalizeSmi(
    smi: DirectHandle<Object>,
    isolate: *mut Isolate,
    is_shared: StrongAlias<SharedFlagTag, bool>,
) -> DirectHandle<Object> {
    smi
}

#[inline]
pub unsafe fn CheckExpectedSharedness(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if (*v8_flags.p()).wasm_shared.to_bool()
        && value
            .internal_op_deref_const_1a7e3()
            .base
            .IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    {
        let heap_obj = value.internal_op_deref_const_1a7e3().base.cast_HeapObject();
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&expected.base.is_shared())
            && !HeapLayout::InAnySharedSpace(heap_obj)
        {
            *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
            return false;
        } else if !*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&expected.base.is_shared())
            && HeapLayout::InWritableSharedSpace(heap_obj)
        {
            *error_message = c"shared object is not allowed for unshared heap types".as_ptr();
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn ConvertToSharedIfExpected(
    isolate: *mut Isolate,
    value: *mut DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> bool {
    if (*v8_flags.p()).wasm_shared.to_bool()
        && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&expected.base.is_shared())
        && (*value)
            .internal_op_deref_const_1a7e3()
            .base
            .IsHeapObject::<{ TaggedImpl::<1, usize>::internal_kCanBeWeak_5d8ac }>()
    {
        let heap_obj = (*value).internal_op_deref_const_1a7e3().base.cast_HeapObject();
        if !HeapLayout::InAnySharedSpace(heap_obj) {
            if !Object::Share_Object_DirectHandle(isolate, *value, kDontThrow)
                .internal_ToHandle_T_const_282_87837(value)
            {
                *error_message = c"unshared object is not allowed for shared heap types".as_ptr();
                return false;
            }
        }
    }
    true
}

#[inline]
pub unsafe fn UnwrapCustomMap(isolate: *mut Isolate, value: DirectHandle<Object>) -> DirectHandle<WasmCustomMap> {
    let obj = internal_Cast_T_SourceLocation_520_cef79::<Object, WasmCustomMapWrapper>(
        value,
        SourceLocation::CurrentIfDebug(),
    );
    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmCustomMap>(
        WasmCustomMapWrapper::wrapped(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    )
}

/// Takes a {value} in the JS representation and typechecks it according to
/// {expected}. If the typecheck succeeds, returns the wasm representation of the
/// object; otherwise, returns the empty handle.
pub unsafe fn JSToWasmObject(
    isolate: *mut Isolate,
    mut value: DirectHandle<Object>,
    expected: CanonicalValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle<Object> {
    if expected.base.is_nullable() && IsNull(value.internal_op_deref_const_1a7e3()) {
        if expected.base.is_abstract_ref() {
            match expected.base.generic_kind() {
                generic_kind::kStringViewWtf8 => {
                    *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kStringViewWtf16 => {
                    *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kStringViewIter => {
                    *error_message = c"stringview_iter has no JS representation".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kExn => {
                    *error_message = c"invalid type (ref null exn)".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kNoExn => {
                    *error_message = c"invalid type (ref null noexn)".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kNoCont => {
                    *error_message = c"invalid type (ref null nocont)".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kCont => {
                    *error_message = c"invalid type (ref null cont)".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                generic_kind::kWaitqueue => {
                    *error_message = c"waitqueue has no JS representation".as_ptr();
                    return MaybeDirectHandle::<Object>::new();
                }
                _ => {}
            }
        }
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(if expected.base.use_wasm_null() {
            DirectHandle::<Object>::internal_new_T_674_84c5b::<WasmNull>(
                FactoryBase::<Factory>::internal_wasm_null_b62c8(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            )
        } else {
            value
        });
    }
    if expected.base.has_index() {
        let canonical_index = expected.ref_index();
        let type_canonicalizer = WasmEngine::type_canonicalizer(GetWasmEngine());
        if WasmExportedFunction::IsWasmExportedFunction(value.internal_op_deref_const_1a7e3()) {
            let function = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExportedFunction>(
                value.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            );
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
                return MaybeDirectHandle::<Object>::new();
            }
            return MaybeDirectHandle::<Object>::new_T_259::<WasmFuncRef>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmFuncRef>(
                    WasmExternalFunction::func_ref(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExternalFunction>(
                            value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    isolate,
                ),
            );
        } else if WasmCapiFunction::IsWasmCapiFunction(value.internal_op_deref_const_1a7e3()) {
            if !WasmCapiFunction::MatchesSignature(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmCapiFunction>(
                    value.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                canonical_index,
            ) {
                *error_message = c"assigned C API function has to be a subtype of the expected type".as_ptr();
                return MaybeDirectHandle::<Object>::new();
            }
            return MaybeDirectHandle::<Object>::new_T_259::<WasmFuncRef>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmFuncRef>(
                    WasmExternalFunction::func_ref(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExternalFunction>(
                            value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    isolate,
                ),
            );
        } else if IsWasmStruct(value.internal_op_deref_const_1a7e3())
            || IsWasmArray(value.internal_op_deref_const_1a7e3())
        {
            let wasm_obj =
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmObject>(value, SourceLocation::CurrentIfDebug());
            let type_info = Map::wasm_type_info(
                HeapObject::map(wasm_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let actual_type = WasmTypeInfo::type_index(type_info.op_arrow());
            if !TypeCanonicalizer::IsCanonicalSubtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle::<Object>::new();
            }
            return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
        } else if IsWasmCustomMapWrapper(value.internal_op_deref_const_1a7e3()) {
            let wasm_obj = UnwrapCustomMap(isolate, value);
            let type_info = Map::wasm_type_info(
                HeapObject::map(wasm_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let actual_type = WasmTypeInfo::type_index(type_info.op_arrow());
            if !TypeCanonicalizer::IsCanonicalSubtype(type_canonicalizer, actual_type, expected) {
                *error_message = c"object is not a subtype of expected type".as_ptr();
                return MaybeDirectHandle::<Object>::new();
            }
            return MaybeDirectHandle::<Object>::new_T_259::<WasmCustomMap>(wasm_obj);
        } else {
            *error_message = c"JS object does not match expected wasm type".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
    }
    match expected.base.generic_kind() {
        generic_kind::kFunc => {
            if !WasmExternalFunction::IsWasmExternalFunction(value.internal_op_deref_const_1a7e3()) {
                *error_message = c"function-typed object must be null (if nullable) or a Wasm function object".as_ptr();
                return MaybeDirectHandle::<Object>::new();
            }
            return MaybeDirectHandle::<Object>::new_T_259::<WasmFuncRef>(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<WasmFuncRef>(
                    WasmExternalFunction::func_ref(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmExternalFunction>(
                            value.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    isolate,
                ),
            );
        }
        generic_kind::kExtern => {
            if !ConvertToSharedIfExpected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle::<Object>::new();
            }
            if !IsNull(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            }
            *error_message = c"null is not allowed for (ref extern)".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kAny => {
            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(CanonicalizeSmi(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if IsHeapNumber(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(CanonicalizeHeapNumber(
                    value,
                    isolate,
                    expected.base.is_shared(),
                ));
            }
            if !ConvertToSharedIfExpected(isolate, &raw mut value, expected, error_message) {
                return MaybeDirectHandle::<Object>::new();
            }
            if IsWasmCustomMapWrapper(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<WasmCustomMap>(UnwrapCustomMap(isolate, value));
            }
            if !IsNull(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            }
            *error_message = c"null is not allowed for (ref any)".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kExn => {
            *error_message = c"invalid type (ref exn)".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kCont => {
            *error_message = c"invalid type (ref cont)".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kStruct => {
            if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::<Object>::new();
            }
            if IsWasmStruct(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            }
            if IsWasmCustomMapWrapper(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<WasmCustomMap>(UnwrapCustomMap(isolate, value));
            }
            *error_message = c"structref object must be null (if nullable) or a wasm struct".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kArray => {
            if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                return MaybeDirectHandle::<Object>::new();
            }
            if IsWasmArray(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            }
            *error_message = c"arrayref object must be null (if nullable) or a wasm array".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kEq => {
            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                let truncated = CanonicalizeSmi(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.internal_op_deref_const_1a7e3()) {
                    return MaybeDirectHandle::<Object>::new_T_259::<Object>(truncated);
                }
            } else if IsHeapNumber(value.internal_op_deref_const_1a7e3()) {
                let truncated = CanonicalizeHeapNumber(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.internal_op_deref_const_1a7e3()) {
                    return MaybeDirectHandle::<Object>::new_T_259::<Object>(truncated);
                }
            } else if IsWasmStruct(value.internal_op_deref_const_1a7e3())
                || IsWasmArray(value.internal_op_deref_const_1a7e3())
            {
                if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::<Object>::new();
                }
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            } else if IsWasmCustomMapWrapper(value.internal_op_deref_const_1a7e3()) {
                if !CheckExpectedSharedness(isolate, value, expected, error_message) {
                    return MaybeDirectHandle::<Object>::new();
                }
                return MaybeDirectHandle::<Object>::new_T_259::<WasmCustomMap>(UnwrapCustomMap(isolate, value));
            }
            *error_message = c"eqref object must be null (if nullable), or a wasm struct/array, or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kI31 => {
            if IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3()) {
                let truncated = CanonicalizeSmi(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.internal_op_deref_const_1a7e3()) {
                    return MaybeDirectHandle::<Object>::new_T_259::<Object>(truncated);
                }
            } else if IsHeapNumber(value.internal_op_deref_const_1a7e3()) {
                let truncated = CanonicalizeHeapNumber(value, isolate, expected.base.is_shared());
                if IsSmi_Tagged_Object(truncated.internal_op_deref_const_1a7e3()) {
                    return MaybeDirectHandle::<Object>::new_T_259::<Object>(truncated);
                }
            }
            *error_message = c"i31ref object must be null (if nullable) or a Number that fits in i31ref range".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kString => {
            if IsString(value.internal_op_deref_const_1a7e3()) {
                return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
            }
            *error_message = c"wrong type (expected a string)".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kStringViewWtf8 => {
            *error_message = c"stringview_wtf8 has no JS representation".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kStringViewWtf16 => {
            *error_message = c"stringview_wtf16 has no JS representation".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kStringViewIter => {
            *error_message = c"stringview_iter has no JS representation".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kWaitqueue => {
            *error_message = c"waitqueue has no JS representation".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kNoFunc
        | generic_kind::kNoExtern
        | generic_kind::kNoExn
        | generic_kind::kNoCont
        | generic_kind::kNoWaitqueue
        | generic_kind::kNone => {
            *error_message = c"only null allowed for null types".as_ptr();
            return MaybeDirectHandle::<Object>::new();
        }
        generic_kind::kVoid | generic_kind::kTop | generic_kind::kBottom | generic_kind::kExternString => {}
        _ => {}
    }
    // Safely catch any corrupted values read from the sandbox. As of this
    // writing, callers ensure as well that no invalid types get here, but
    // it doesn't hurt to be explicit for future robustness.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Utility which canonicalizes {expected} in addition.
pub unsafe fn JSToWasmObject_WasmModule_ptr(
    isolate: *mut Isolate,
    module: *const WasmModule,
    value: DirectHandle<Object>,
    unsafe_expected_type: ValueType,
    error_message: *mut *const i8,
) -> MaybeDirectHandle<Object> {
    let canonical: CanonicalValueType = if unsafe_expected_type.base.has_index() {
        rt::check!(
            !module.is_null() && WasmModule::has_type(module, unsafe_expected_type.ref_index()),
            V8_Fatal,
            c"module != nullptr && module->has_type(unsafe_expected_type.ref_index())"
        );
        WasmModule::canonical_type(module, unsafe_expected_type)
    } else {
        // Some code paths did check this before, but to be on the safe side we
        // check again here.
        rt::check!(unsafe_expected_type.base.is_valid(), V8_Fatal, c"unsafe_expected_type.is_valid()");
        CanonicalValueType { base: unsafe_expected_type.base }
    };
    JSToWasmObject(isolate, value, canonical, error_message)
}

/// Takes a {value} in the Wasm representation and transforms it to the
/// respective JS representation. The caller is responsible for not providing an
/// object which cannot be transformed to JS.
pub unsafe fn WasmToJSObject(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    unshare_strings: UnshareStringsMode,
) -> DirectHandle<Object> {
    if IsWasmNull(value.internal_op_deref_const_1a7e3()) {
        return DirectHandle::<Object>::new_T_669::<ReadOnly<Null>>(internal_direct_handle_T_Isolate_ptr_140_2837b::<
            Null,
        >(
            ReadOnlyRoots::new_Isolate_ptr(isolate).null_value(),
            isolate,
        ));
    }
    if IsWasmFuncRef(value.internal_op_deref_const_1a7e3()) {
        let internal = DirectHandle::<WasmInternalFunction>::internal_new_T_Isolate_ptr_439a9(
            WasmFuncRef::internal(
                internal_Cast_T_SourceLocation_520_cef79::<Object, WasmFuncRef>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
            isolate,
        );
        let mut external = internal_Tagged_c3d49::<JSFunction, Tagged_HeapObject>::new();
        if WasmInternalFunction::try_get_external(
            internal.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            &raw mut external,
        ) {
            return DirectHandle::<Object>::new_T_669::<JSFunction>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
                JSFunction,
            >(external, isolate));
        }
        // Slow path:
        return DirectHandle::<Object>::new_T_669::<JSFunction>(WasmInternalFunction::GetOrCreateExternal(internal));
    }
    if IsString(value.internal_op_deref_const_1a7e3()) {
        if unshare_strings {
            let string =
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(value, SourceLocation::CurrentIfDebug());
            if HeapLayout::InWritableSharedSpace(string.internal_op_deref_const_6bcd5().base) {
                return DirectHandle::<Object>::new_T_669::<String_>(String_::Unshare_String__DirectHandle(
                    isolate, string,
                ));
            }
        }
    } else if IsWasmCustomMap(value.internal_op_deref_const_1a7e3()) {
        let map =
            internal_Cast_T_SourceLocation_520_cef79::<Object, WasmCustomMap>(value, SourceLocation::CurrentIfDebug());
        let maybe_wrapper = Tagged_Object::new_TaggedImpl_1_usize(
            WasmCustomMap::js_wrapper(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if !IsNull(maybe_wrapper) {
            return direct_handle_Object(maybe_wrapper, isolate);
        }
        return DirectHandle::<Object>::new_T_669::<WasmCustomMapWrapper>(WasmCustomMap::CreateJSWrapper(isolate, map));
    }
    value
}

pub type OnResume = i32;
pub mod on_resume {
    pub const kContinue: i32 = 0;
    pub const kThrow: i32 = 1;
}

/// Generated "constructor" functions (per the Custom Descriptors proposal)
/// store the exported Wasm function they're calling in a context slot.
/// We use the first slot in a context with one slot.
pub const kConstructorFunctionContextSlot: i32 = Context::MIN_CONTEXT_SLOTS as i32;

pub const kConstructorFunctionContextLength: i32 = kConstructorFunctionContextSlot + 1;

/// Same trick for generated method wrappers.
pub const kMethodWrapperContextSlot: i32 = Context::MIN_CONTEXT_SLOTS as i32;

pub const kMethodWrapperContextLength: i32 = kMethodWrapperContextSlot + 1;

/// A helper for an entry for an imported function, indexed statically.
/// The underlying storage in the instance is used by generated code to
/// call imported functions at runtime.
/// Each entry is either:
///   - Wasm to Wrapper, which has fields
///      - object = a WasmImportData
///      - target = entrypoint to import wrapper code
///   - Wasm to Wasm, which has fields
///      - object = target instance data
///      - target = entrypoint for the function
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportedFunctionEntry {
    pub importing_instance_data_: DirectHandle<WasmTrustedInstanceData>,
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
    pub trusted_dispatch_table_: TrustedPointerMember<WasmDispatchTable>,
    pub trusted_data_: TrustedPointerMember<WasmTrustedInstanceData>,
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
    /// Weak list of instances using this memory (populated only for non-shared
    /// memories, since shared memories always grow in place).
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
    pub trusted_data_: TrustedPointerMember<WasmTrustedInstanceData>,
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

pub static WasmTrustedInstanceData_kTaggedFieldOffsets: rt::Const<__Cr_array_b7f31<u16, 13>> =
    rt::Const::new(__Cr_array_b7f31::<u16, 13> {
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

pub static WasmTrustedInstanceData_kTaggedFieldNames: rt::Const<__Cr_array_b7f31<*const i8, 13>> =
    rt::Const::new(__Cr_array_b7f31::<*const i8, 13> {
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

pub static WasmTrustedInstanceData_kProtectedFieldOffsets: rt::Const<__Cr_array_b7f31<u16, 8>> =
    rt::Const::new(__Cr_array_b7f31::<u16, 8> {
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

pub static WasmTrustedInstanceData_kProtectedFieldNames: rt::Const<__Cr_array_b7f31<*const i8, 8>> =
    rt::Const::new(__Cr_array_b7f31::<*const i8, 8> {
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
    pub trusted_data_: TrustedPointerMember<WasmTrustedInstanceData>,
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
    pub trusted_data_: TrustedPointerMember<WasmTrustedInstanceData>,
}

impl WasmTagObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

/// Off-heap data object owned by a WasmDispatchTable. Owns the {shared_ptr}s
/// which manage the lifetimes of the {WasmWrapperHandle}s.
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
        unordered_map_i32_shared_ptr_WasmWrapperHandle::__Cr_dtor_30203(&raw mut (*this).wrappers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDispatchTable {
    pub base: ExposedTrustedObject,
}

/// Indicate whether we are modifying an existing entry (for which we might
/// have to update the ref count), or if we are initializing a slot for the
/// first time (in which case we should not read the uninitialized memory).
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

    // Entries consist of
    // - target (WasmCodePointer == entry in WasmCodePointerTable),

    // - function_index (uint32_t) (located in place of target pointer),

    /// - sig (canonical type index == uint32_t),
    /// - implicit_arg (protected pointer, tagged sized).
    pub const kTargetBias: usize = 0;

    pub const kSigBias: usize = Self::kTargetBias + kUInt32Size as usize;

    pub const kImplicitArgBias: usize = Self::kSigBias + kUInt32Size as usize;

    pub const kEntrySize: usize = Self::kImplicitArgBias + kTaggedSize as usize;

    /// The total byte size must still fit in an integer.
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

    // Entries consist of
    // - target (WasmCodePointer == entry in WasmCodePointerTable),

    // - function_index (uint32_t) (located in place of target pointer),

    /// - implicit_arg (protected pointer, tagged sized).
    pub const kTargetBias: usize = 0;

    pub const kEntryPaddingSize: usize = 0;

    pub const kImplicitArgBias: usize = Self::kTargetBias + Self::kEntryPaddingSize + kUInt32Size as usize;

    pub const kEntrySize: usize = Self::kImplicitArgBias + kTaggedSize as usize;

    /// The total byte size must still fit in an integer.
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

/// In-object fields.
pub type WasmExceptionPackage_Enum = u32;
impl WasmExceptionPackage {
    pub const kTagIndex: WasmExceptionPackage_Enum = 0;
    pub const kValuesIndex: WasmExceptionPackage_Enum = 1;
    pub const kInObjectFieldCount: WasmExceptionPackage_Enum = 2;

    pub const kSize: i32 = JSObject::kHeaderSize + kTaggedSize * Self::kInObjectFieldCount as i32;
}

/// A Wasm function that is wrapped and exported to JavaScript.
/// Representation of WebAssembly.Function JavaScript-level object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExportedFunction {
    pub base: JSFunction,
}

/// An external function exposed to Wasm via the C/C++ API.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCapiFunction {
    pub base: JSFunction,
}

/// Any external function that can be imported/exported in modules. This abstract
/// class just dispatches to the following concrete classes:
///  - {WasmExportedFunction}: A proper Wasm function exported from a module.
///  - {WasmCapiFunction}: A function constructed via the C/C++ API.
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
    pub c_wrapper_code_: TrustedPointerMember<Code>,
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
    pub sig_: UnalignedValueMember<usize, 8>,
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
    pub sig_: UnalignedValueMember<usize, 8>,
}

impl WasmInternalFunction {
    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFuncRef {
    pub base: HeapObject,
    pub trusted_internal_: TrustedPointerMember<WasmInternalFunction>,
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
    pub trusted_suspender_: TrustedPointerMember<WasmSuspenderObject>,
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
    /// Position used for storing "on entry" breakpoints (a.k.a. instrumentation
    /// breakpoints). This would be an illegal position for any other breakpoint.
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
    /// To save memory, we could store the NativeContext in the {js_wrapper} field
    /// before allocating the wrapper, but that would make checking for the
    /// wrapper's presence more expensive.
    /// We currently also need the NC for prototype chain validity cells.
    /// TODO(jkummerow): Find a more elegant solution.
    pub native_context_for_wrapper_: TaggedMember_NativeContext,
}

impl WasmCustomMap {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

impl WasmStruct {
    /// Useful for both WasmStruct and WasmCustomMap; {type} distinguishes.
    #[inline]
    pub unsafe fn FieldOffset(type_: *const StructType, field_index: i32) -> i32 {
        let header_size: i32 = if StructTypeBase::is_descriptor(type_ as *const StructTypeBase)
            && (*v8_flags.p()).wasm_merged_descriptors.to_bool()
        {
            WasmCustomMap::kHeaderSize
        } else {
            Self::kHeaderSize
        };
        header_size
            .wrapping_add(StructTypeBase::field_offset(type_ as *const StructTypeBase, field_index as u32) as i32)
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

    /// Unshared WasmArrays have a 12-byte header (when kTaggedSize == 4). Shared
    /// WasmArrays are allocated with 8-byte alignment (`kDoubleAligned`, which is
    /// also the only alignment supported by Large Object Space) and pad their
    /// header to a multiple of 8 bytes (`kDoubleSize`, i.e. 16 bytes when
    /// kTaggedSize == 4), so that their elements are 8-byte aligned as required
    /// for atomic 8-byte-wide accesses on some platforms.
    #[inline]
    pub unsafe fn HeaderSize(is_shared: StrongAlias<SharedFlagTag, bool>) -> i32 {
        (if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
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
                (PlatformSmiTagging::kSmiMaxValue as i32).wrapping_sub(Self::HeaderSize(StrongAlias::<
                    SharedFlagTag,
                    bool,
                >::base_new_T_68e01(
                    true
                ))) as u32,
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
    pub stack_: UnalignedValueMember<usize, 8>,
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
    pub stack_: internal_ExternalPointerMember_b9afb,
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
    /// TODO(manoskouk): Make it smaller if able and needed.
    pub const kSize: i32 = 64 * KB;
}

pub type UnshareStringsMode = bool;
pub const kKeepSharedStrings: UnshareStringsMode = false;
pub const kUnshareStrings: UnshareStringsMode = true;
