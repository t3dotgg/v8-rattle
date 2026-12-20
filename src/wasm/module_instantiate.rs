// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/module-instantiate.cc, src/wasm/module-instantiate.h

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo, c_function_info_int64_representation,
    c_type_info_flags, c_type_info_type,
};
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_maybe::{Just_bool_148, Maybe_bool};
use crate::include::v8_metrics::{Recorder_ContextId, WasmModuleInstantiated};
use crate::include::v8_platform::{Platform, Task, task_priority};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill::fill_u8_ptr_i32;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::shared_ptr::{shared_ptr_NativeModule, shared_ptr_WasmWrapperHandle, weak_ptr_NativeModule};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::source_location::{__Cr_source_location___impl_value_794e1, source_location};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::variant::variant_WasmValue_MessageTemplate;
use crate::src::base::bounds::IsInBounds_usize;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::{SafeHeapObjectSize, SharedFlag, op_eq_SharedFlag_ref};
use crate::src::base::vector::{
    Vector_const_DirectHandle_Object, Vector_const_u8,
    base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_490ec,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::{MachineType, machine_semantic};
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType, FixedSizeSignature_ValueType_1, FunctionSig, MachineSignature,
    SignatureBuilder_MachineSignature_MachineType, Signature_CanonicalValueType,
};
use crate::src::common::assert_scope::DisallowJavascriptExecution;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kAcquireLoad, kAdapt, kDontThrow, kTaggedAligned, language_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::fast_api_calls::CanOptimizeFastSignature;
use crate::src::copies::base::logging::{CmpEQImpl_803f, CmpEQImpl_db87, CmpGEImpl_i32_u32, CmpLTImpl_i32_u32};
use crate::src::copies::lib::__algorithm::equal::equal_0429;
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, make_unique_WriteOutPGOTask_c1e9};
use crate::src::copies::lib::__optional::comparison::op_eq_CFunctionWithSignature;
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_shared_ptr_WasmWrapperHandle, optional_CFunctionWithSignature,
    optional_DisallowSandboxAccess, optional_MessageTemplate, optional_ParkedMutexGuard,
    optional_shared_ptr_WasmWrapperHandle,
};
use crate::src::copies::lib::__utility::pair::{get_0_HeapType_u32, get_0_u32_u32, get_1_HeapType_u32, get_1_u32_u32};
use crate::src::copies::lib::__vector::vector::{
    vector_CanonicalTypeIndex, vector_TypeDefinition, vector_WasmDataSegment, vector_WasmElemSegment,
    vector_WasmExport, vector_WasmFunction, vector_WasmGlobal, vector_WasmImport, vector_WasmMemory, vector_WasmTable,
    vector_WasmTag, vector_WellKnownImport,
};
use crate::src::copies::lib::tuple::{
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_08067,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_27c1d,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_2a3ae,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_5a668,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_69598,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_931c4,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_a189d,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_b544a,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_cdc22,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_e0a95,
    __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_eb256,
    get_0_const_i8_ptr_Builtin_i32, get_1_const_i8_ptr_Builtin_i32, get_2_const_i8_ptr_Builtin_i32,
    tuple_const_i8_ptr_Builtin_i32,
};
use crate::src::copies::lib::unordered_map::{op_eq___hash_map_iterator_78b7_ref, unordered_map_i32_Handle_Object};
use crate::src::diagnostics::code_tracer::CodeTracer_Scope;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handle_scope_implementer::HandleScopeImplementer;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandleVector_WasmTagObject, DirectHandle_ByteArray, DirectHandle_Context,
    DirectHandle_FixedArray, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext,
    DirectHandle_Object, DirectHandle_ProtectedFixedArray, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    DirectHandle_TrustedFixedArray, DirectHandle_WasmDispatchTable, DirectHandle_WasmFunctionData,
    DirectHandle_WasmGlobalObject, DirectHandle_WasmInstanceObject, DirectHandle_WasmInternalFunction,
    DirectHandle_WasmMemoryObject, DirectHandle_WasmModuleObject, DirectHandle_WasmTableObject,
    DirectHandle_WasmTrustedInstanceData, DirectHandle_WeakArrayList, DirectHandle_WeakFixedArray, HandleScope,
    direct_handle_JSAny, direct_handle_JSFunction, direct_handle_JSReceiver, direct_handle_Map,
    direct_handle_Union_ByteArray_FixedArray, direct_handle_WasmFuncRef_Tagged_WasmFuncRef,
    direct_handle_WasmFunctionData, direct_handle_WasmInstanceObject, direct_handle_WasmMemoryObject,
    direct_handle_WasmTrustedInstanceData, direct_handle_WeakFixedArray, handle_JSReceiver,
    indirect_handle_Object_Isolate_ptr,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_Object, MaybeDirectHandle_String_,
    MaybeDirectHandle_Union_ByteArray_FixedArray, MaybeDirectHandle_WasmInstanceObject,
    MaybeDirectHandle_WasmMemoryObject, MaybeObjectDirectHandle,
};
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, TimedHistogram};
use crate::src::logging::metrics::Recorder;
use crate::src::numbers::conversions::{DoubleToFloat32, DoubleToInt32};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_3f5c, Cast_45a6, Cast_BigInt_Object_Tagged, Cast_HeapObject_Object_Tagged, Cast_JSAny_Object_Handle,
    Cast_JSAny_Object_Tagged, Cast_JSBoundFunction_be18, Cast_JSFunction_JSCallable_Tagged,
    Cast_JSFunction_JSReceiver_Tagged, Cast_JSFunction_Object_Tagged, Cast_JSFunction_d281,
    Cast_JSReceiver_Object_DirectHandle, Cast_Map_Object_Tagged, Cast_Object_FixedArray_Tagged,
    Cast_WasmCapiFunction_1faa, Cast_WasmGlobalObject_256b, Cast_WasmMemoryObject_Object_Tagged,
    Cast_WasmMemoryObject_a17e, Cast_WasmTableObject_Object_Tagged, Cast_WasmTableObject_f679, Cast_WasmTagObject_5810,
    Cast_c5d4, TrustedCast_04f7, TrustedCast_WasmImportData_Object_Tagged, TryCast_3311,
    TryCast_JSReceiver_Object_DirectHandle, TryCast_WasmFunctionData_8de0, TryCast_affb,
};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{
    TaggedArrayBase_FixedArray_Object, TaggedArrayBase_WeakFixedArray_MaybeObject, TaggedArrayBase_a8fc,
    TaggedArrayBase_bb52, WeakArrayList,
};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedUInt32Array, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::function_kind::{IsClassConstructor, function_kind};
use crate::src::objects::heap_object::{
    HeapObject, IsBigInt, IsJSBoundFunction_Tagged_HeapObject, IsJSFunction, IsJSFunction_Tagged_HeapObject,
    IsWasmGlobalObject, IsWasmMemoryObject, IsWasmSuspendingObject, IsWasmSuspendingObject_Tagged_HeapObject,
    IsWasmTableObject, IsWasmTagObject,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::managed::{CppGCManaged_BackingStore_Ptr, CppGCManaged_NativeModule_Ptr};
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsCallable, KEEP_INOBJECT_PROPERTIES, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{FROZEN, PropertyDetails, property_constness, property_kind};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    MakeWeak_Map, Tagged_FunctionTemplateInfo, Tagged_JSReceiver, Tagged_MaybeObject, Tagged_Object,
    Tagged_SharedFunctionInfo, Tagged_Union_ByteArray_FixedArray, Tagged_Union_Smi_TrustedObject,
    Tagged_WasmDispatchTable, Tagged_WasmExportedFunctionData, Tagged_WasmFuncRef, Tagged_WasmFunctionData,
};
use crate::src::objects::tagged_impl::ShortPrint_1_usize__IO_FILE_ptr;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::utils::utils::{PrintF, PrintF__IO_FILE_ptr};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::constant_expression::{
    ConstantExpression, EvaluateConstantExpression, constant_expression_kind, is_error, to_error, to_value,
};
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::decoder::{Decoder, Decoder_NoName};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{Populate, WasmFullDecoder_a2bc, read_heap_type_FullValidationTag};
use crate::src::wasm::pgo::DumpProfileToFile;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, EquivalentNumericSig, HeapType, ModuleTypeIndex, TypeIndex, ValueTypeBase,
    generic_kind, kBottom, kExact, kF16, kF32, kF64, kI16, kI32, kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid,
    kWasmExternRef, kWasmF32, kWasmF64, kWasmFuncRef, kWasmI32, kWasmI64, kWasmS128, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    kExternalExactFunction, kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable, kExternalTag,
    kWasmPageSize,
};
use crate::src::wasm::wasm_engine::{GetWasmImportWrapperCache, GetWasmStackEntryWrapperCache};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures, compile_time_import};
use crate::src::wasm::wasm_import_wrapper_cache::{ImportWrapperCacheKey, WasmImportWrapperCache};
use crate::src::wasm::wasm_module::{
    AddressTypeToStr, TypeDefinition, WasmElemSegment, WasmFunction, WasmGlobal, WasmImport, WasmMemory, WasmModule,
    WasmModuleSignatureStorage, WasmTable, WasmTag,
};
use crate::src::wasm::wasm_objects::{
    CreateArrayMap, CreateContRefMap, CreateFuncRefMap, CreateStructMap, ImportedFunctionEntry,
    JSToWasmObject_WasmModule_ptr, WasmCapiFunction, WasmDispatchTable, WasmDispatchTableForImports, WasmExceptionTag,
    WasmExportedFunctionData, WasmExternalFunction, WasmFuncRef, WasmFunctionData, WasmGlobalObject, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmSuspendingObject,
    WasmTableObject, WasmTagObject, WasmTrustedInstanceData, kInternalize, kNoInternalize,
};
use crate::src::wasm::wasm_opcodes::{
    IsJSCompatibleSignature, WasmOpcode, kExprEnd, kExprRefFunc, kExprRefNull, kSig_d_d, kSig_d_dd,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_subtyping::{
    EquivalentTypes_WasmModule_ptr, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr,
    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::wasm::wasm_wrapper_cache::{
    WasmWrapperCache_ImportWrapperCacheKey, WasmWrapperCache_StackEntryWrapperCacheKey,
};
use crate::src::wasm::well_known_imports::{
    IsCompileTimeImport, WellKnownImport, WellKnownImportName, WellKnownImportsList, well_known_import,
};
use crate::src::zone::zone::Zone;

pub unsafe fn CreateMapForType(
    isolate: *mut Isolate,
    module: *const WasmModule,
    type_index: ModuleTypeIndex,
    maps: DirectHandle_FixedArray,
) {
    let canonical_type_index = WasmModule::canonical_type_id(module, type_index);
    // Try to find the canonical map for this type in the isolate store.
    let canonical_rtts = direct_handle_WeakFixedArray(Heap::wasm_canonical_rtts(Isolate::heap(isolate)), isolate);
    let maybe_canonical_map = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
        canonical_rtts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
        canonical_type_index.base.index,
    );
    if !maybe_canonical_map.base.IsCleared() {
        TaggedArrayBase_FixedArray_Object::set(
            maps.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            type_index.base.index,
            Tagged_Object::new_TaggedImpl_1_usize(maybe_canonical_map.base.GetHeapObjectAssumeWeak().base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        return;
    }
    let type_ = *WasmModule::type_(module, type_index);
    let mut shared_space_isolate = std::ptr::null_mut::<Isolate>();
    // Another thread may cause shared GC while holding this mutex. We have to use
    // a safepoint-aware MutexGuard here, otherwise the GC might wait forever on
    // this blocked thread.
    let mut lock = optional_ParkedMutexGuard::new();
    let _lock = rt::guard(&raw mut lock);
    if *SharedFlag::to_bool_ref(&raw const type_.is_shared) {
        shared_space_isolate = Isolate::shared_space_isolate(isolate);
        optional_ParkedMutexGuard::emplace_LocalIsolate_ptr_Mutex_ptr_0(
            &raw mut lock,
            &mut Isolate::main_thread_local_isolate(isolate),
            &mut Isolate::wasm_shared_canonical_types_mutex(shared_space_isolate),
        );
        let shared_canonical_rtts = DirectHandle_WeakFixedArray::new_Tagged_WeakFixedArray(
            Heap::wasm_shared_canonical_rtts(Isolate::heap(shared_space_isolate)),
            isolate,
        );
        let maybe_shared_canonical_map = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            shared_canonical_rtts.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            canonical_type_index.base.index,
        );
        if !maybe_shared_canonical_map.base.IsCleared() {
            TaggedArrayBase_WeakFixedArray_MaybeObject::set(
                canonical_rtts.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
                canonical_type_index.base.index,
                maybe_shared_canonical_map,
                TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                maps.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                type_index.base.index,
                Tagged_Object::new_TaggedImpl_1_usize(maybe_shared_canonical_map.base.GetHeapObjectAssumeWeak().base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            return;
        }
    }
    let num_supertypes = type_.subtyping_depth as i32;
    let mut rtt_parent = DirectHandle_Map::new();
    let supertype = WasmModule::supertype(module, type_index);
    if supertype.base.valid() {
        rtt_parent = direct_handle_Map(
            Cast_Map_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    maps.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    supertype.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    }
    let mut map = DirectHandle_Map::new();
    match type_.kind {
        TypeDefinition::kStruct => {
            let context_independent = DirectHandle_NativeContext::new();
            map = CreateStructMap(isolate, canonical_type_index, rtt_parent, num_supertypes, context_independent);
        }
        TypeDefinition::kArray => {
            map = CreateArrayMap(isolate, canonical_type_index, rtt_parent, num_supertypes);
        }
        TypeDefinition::kFunction => {
            map = CreateFuncRefMap(isolate, canonical_type_index, rtt_parent, num_supertypes);
        }
        TypeDefinition::kCont => {
            map = CreateContRefMap(isolate, canonical_type_index);
        }
        _ => {}
    }
    TaggedArrayBase_WeakFixedArray_MaybeObject::set(
        canonical_rtts.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
        canonical_type_index.base.index,
        Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(map.op_deref())),
        TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
    );
    TaggedArrayBase_FixedArray_Object::set(
        maps.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        type_index.base.index,
        Tagged_Object::new_TaggedImpl_1_usize(map.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    if *SharedFlag::to_bool_ref(&raw const type_.is_shared) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            Heap::wasm_shared_canonical_rtts(Isolate::heap(shared_space_isolate)).op_arrow()
                as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            canonical_type_index.base.index,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(map.op_deref())),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }
}

pub unsafe fn CompareWithNormalizedCType(
    info: CTypeInfo,
    expected: CanonicalValueType,
    int64_rep: CFunctionInfo_Int64Representation,
) -> bool {
    let t = MachineType::TypeForCType(info);
    // Wasm representation of bool is i32 instead of i1.
    if t.semantic() == machine_semantic::kBool {
        return kWasmI32.op_eq_CanonicalValueType(expected);
    }
    if info.GetType() == c_type_info_type::kSeqOneByteString {
        // WebAssembly does not support one byte strings in fast API calls as
        // runtime type checks are not supported so far.
        return false;
    }
    if t.op_eq(MachineType::Int64()) || t.op_eq(MachineType::Uint64()) {
        if int64_rep == c_function_info_int64_representation::kBigInt {
            return kWasmI64.op_eq_CanonicalValueType(expected);
        }
        return kWasmI32.op_eq_CanonicalValueType(expected)
            || kWasmF32.op_eq_CanonicalValueType(expected)
            || kWasmF64.op_eq_CanonicalValueType(expected);
    }
    t.representation() == expected.base.machine_representation()
}

pub type ReceiverKind = i32;
pub mod receiver_kind {
    pub const kFirstParamIsReceiver: i32 = 0;
    pub const kAnyReceiver: i32 = 1;
}

pub unsafe fn IsFastCallSupportedSignature(sig: *const CFunctionInfo) -> bool {
    if (*CFunctionInfo::ReturnInfo(sig)).GetType() == c_type_info_type::kPointer {
        return false;
    }
    let mut i: u32 = 0;
    while i < (*sig).ArgumentCount() {
        // In WebAssembly, we don't support any flags on arguments.
        let flags: u8 = (*CFunctionInfo::ArgumentInfo(sig, i)).GetFlags();
        if flags != 0 {
            return false;
        }
        if (*CFunctionInfo::ArgumentInfo(sig, i)).GetType() == c_type_info_type::kPointer {
            return false;
        }
        i = i.wrapping_add(1);
    }
    CanOptimizeFastSignature(sig)
}

pub unsafe fn FindSupportedWasmFastApiFunction(
    isolate: *mut Isolate,
    expected_sig: *const CanonicalSig,
    mut shared: Tagged_SharedFunctionInfo,
    api_func_data: Tagged_FunctionTemplateInfo,
    receiver_kind: ReceiverKind,
    only_first_allowed: bool,
) -> optional_CFunctionWithSignature {
    let c_funcs_count = FunctionTemplateInfo::GetCFunctionsCount(api_func_data.op_arrow());
    if c_funcs_count == 0 {
        return optional_CFunctionWithSignature::new(nullopt);
    }
    if receiver_kind == receiver_kind::kAnyReceiver
        && !FunctionTemplateInfo::accept_any_receiver(api_func_data.op_arrow())
    {
        return optional_CFunctionWithSignature::new(nullopt);
    }
    if receiver_kind == receiver_kind::kAnyReceiver
        && !IsUndefined_Tagged_HeapObject(FunctionTemplateInfo::signature(api_func_data.op_arrow()).base)
    {
        // TODO(wasm): CFunctionInfo* signature check.
        return optional_CFunctionWithSignature::new(nullopt);
    }
    let log_imported_function_mismatch = FindSupportedWasmFastApiFunction_Lambda { shared: &raw mut shared, isolate };
    // C functions only have one return value.
    if Signature_CanonicalValueType::return_count(expected_sig as *const Signature_CanonicalValueType) > 1 {
        // Here and below, we log when the function we call is declared as an Api
        // function but we cannot optimize the call, which might be unexpected. In
        // that case we use the "slow" path making a normal Wasm->JS call and
        // calling the "slow" callback specified in FunctionTemplate::New().
        FindSupportedWasmFastApiFunction_Lambda::call(
            &raw const log_imported_function_mismatch,
            0,
            c"too many return values".as_ptr(),
        );
        return optional_CFunctionWithSignature::new(nullopt);
    }
    for c_func_id in 0..c_funcs_count {
        if only_first_allowed && c_func_id > 0 {
            break;
        }
        let c_func = FunctionTemplateInfo::GetCFunction(api_func_data.op_arrow(), c_func_id);
        let info = c_func.signature;
        if !IsFastCallSupportedSignature(info) {
            FindSupportedWasmFastApiFunction_Lambda::call(
                &raw const log_imported_function_mismatch,
                c_func_id,
                c"signature not supported by the fast API".as_ptr(),
            );
            continue;
        }
        let return_info = *CFunctionInfo::ReturnInfo(info);
        // Unsupported if return type doesn't match.
        if Signature_CanonicalValueType::return_count(expected_sig as *const Signature_CanonicalValueType) == 0
            && return_info.GetType() != c_type_info_type::kVoid
        {
            FindSupportedWasmFastApiFunction_Lambda::call(
                &raw const log_imported_function_mismatch,
                c_func_id,
                c"too few return values".as_ptr(),
            );
            continue;
        }
        // Unsupported if return type doesn't match.
        if Signature_CanonicalValueType::return_count(expected_sig as *const Signature_CanonicalValueType) == 1 {
            if return_info.GetType() == c_type_info_type::kVoid {
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"too many return values".as_ptr(),
                );
                continue;
            }
            let a_2 = Signature_CanonicalValueType::GetReturn(expected_sig as *const Signature_CanonicalValueType, 0);
            let a_3 = (*info).GetInt64Representation();
            if !CompareWithNormalizedCType(return_info, a_2, a_3) {
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"mismatching return value".as_ptr(),
                );
                continue;
            }
        }
        if receiver_kind == receiver_kind::kFirstParamIsReceiver {
            if Signature_CanonicalValueType::parameter_count(expected_sig as *const Signature_CanonicalValueType) < 1 {
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"at least one parameter is needed as the receiver".as_ptr(),
                );
                continue;
            }
            if !Signature_CanonicalValueType::GetParam(expected_sig as *const Signature_CanonicalValueType, 0)
                .base
                .is_ref()
            {
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"the receiver has to be a reference".as_ptr(),
                );
                continue;
            }
        }
        let param_offset: i32 = if receiver_kind == receiver_kind::kFirstParamIsReceiver { 1 } else { 0 };
        // Unsupported if arity doesn't match.
        if Signature_CanonicalValueType::parameter_count(expected_sig as *const Signature_CanonicalValueType)
            .wrapping_sub(param_offset as usize)
            != (*info).ArgumentCount().wrapping_sub(1) as usize
        {
            FindSupportedWasmFastApiFunction_Lambda::call(
                &raw const log_imported_function_mismatch,
                c_func_id,
                c"mismatched arity".as_ptr(),
            );
            continue;
        }
        // Unsupported if any argument types don't match.
        let mut param_mismatch: bool = false;
        let mut i: u32 = 0;
        while (i as usize)
            < Signature_CanonicalValueType::parameter_count(expected_sig as *const Signature_CanonicalValueType)
                .wrapping_sub(param_offset as usize)
        {
            let sig_index = i.wrapping_add(param_offset as u32) as i32;
            // Arg 0 is the receiver, skip over it since either the receiver does not
            // matter, or we already checked it above.
            let arg = *CFunctionInfo::ArgumentInfo(info, i.wrapping_add(1));
            let a_5 = Signature_CanonicalValueType::GetParam(
                expected_sig as *const Signature_CanonicalValueType,
                sig_index as usize,
            );
            let a_6 = (*info).GetInt64Representation();
            if !CompareWithNormalizedCType(arg, a_5, a_6) {
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"parameter type mismatch".as_ptr(),
                );
                param_mismatch = true;
                break;
            }
            if (arg.GetFlags() & c_type_info_flags::kClampBit) != 0 {
                // TODO(crbug.com/445104991): Support clamped arguments.
                FindSupportedWasmFastApiFunction_Lambda::call(
                    &raw const log_imported_function_mismatch,
                    c_func_id,
                    c"clamp not supported".as_ptr(),
                );
                param_mismatch = true;
                break;
            }
            i = i.wrapping_add(1);
        }
        if param_mismatch {
            continue;
        }
        return optional_CFunctionWithSignature::new_const_CFunctionWithSignature_0(c_func);
    }
    optional_CFunctionWithSignature::new(nullopt)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindSupportedWasmFastApiFunction_Lambda {
    pub shared: *mut Tagged_SharedFunctionInfo,
    pub isolate: *mut Isolate,
}

impl FindSupportedWasmFastApiFunction_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, func_index: u32, reason: *const i8) {
        if (*v8_flags.p()).trace_opt.to_bool() {
            let mut scope = CodeTracer_Scope::new(Isolate::GetCodeTracer((*this).isolate));
            let _scope = rt::guard(&raw mut scope);
            PrintF__IO_FILE_ptr(
                CodeTracer_Scope::file(&raw const scope),
                c"[disabled optimization for ".as_ptr(),
                rt::va!(),
            );
            ShortPrint_1_usize__IO_FILE_ptr((*(*this).shared).base.base, CodeTracer_Scope::file(&raw const scope));
            PrintF__IO_FILE_ptr(CodeTracer_Scope::file(&raw const scope), c" for C function %u, reason: the signature of the imported function in the Wasm module doesn't match that of the Fast API function (%s)]\n".as_ptr(), rt::va!(func_index, reason));
        }
    }
}

pub unsafe fn ResolveBoundJSFastApiFunction(
    expected_sig: *const CanonicalSig,
    callable: DirectHandle_JSReceiver,
) -> bool {
    let isolate = Isolate::Current();
    let mut target = DirectHandle_JSFunction::new();
    if IsJSBoundFunction_Tagged_HeapObject(callable.op_deref().base) {
        let bound_target = Cast_JSBoundFunction_be18(callable, SourceLocation::CurrentIfDebug());
        // Nested bound functions and arguments not supported yet.
        if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*JSBoundFunction::bound_arguments(bound_target.op_arrow().op_arrow().op_arrow()).op_arrow())
                .base
                .base,
        )) > 0
        {
            return false;
        }
        if IsJSBoundFunction_Tagged_HeapObject(
            JSBoundFunction::bound_target_function(bound_target.op_arrow().op_arrow().op_arrow()).base,
        ) {
            return false;
        }
        let bound_target_function = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Tagged_JSReceiver::new_JSCallable(JSBoundFunction::bound_target_function(
                bound_target.op_arrow().op_arrow().op_arrow(),
            )),
            isolate,
        );
        if !IsJSFunction_Tagged_HeapObject(bound_target_function.op_deref().base) {
            return false;
        }
        target = Cast_JSFunction_d281(bound_target_function, SourceLocation::CurrentIfDebug());
    } else if IsJSFunction_Tagged_HeapObject(callable.op_deref().base) {
        target = Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug());
    } else {
        return false;
    }
    let shared = JSFunction::shared(target.op_arrow().op_arrow().op_arrow());
    if !SharedFunctionInfo::IsApiFunction(shared.op_arrow()) {
        return false;
    }
    // The fast API call wrapper currently does not support function overloading.
    // Therefore, if the matching function is not function 0, the fast API cannot
    // be used.
    (*v8_flags.p()).wasm_unsafe_fast_api_wrapper.to_bool()
        && !op_eq_CFunctionWithSignature(
            &FindSupportedWasmFastApiFunction(
                isolate,
                expected_sig,
                shared,
                SharedFunctionInfo::api_func_data(shared.op_arrow()),
                receiver_kind::kAnyReceiver,
                true,
            ),
            nullopt,
        )
}

pub unsafe fn IsStringRef(type_: CanonicalValueType) -> bool {
    // We could use {type == kWasmStringRef} for simplicity, but that would
    // reject non-nullable types.
    type_.base.is_abstract_ref()
        && !*SharedFlag::to_bool_ref(&type_.base.is_shared())
        && type_.base.generic_kind() == generic_kind::kString
}

pub unsafe fn IsExternRef(type_: CanonicalValueType) -> bool {
    // We could use {type == kWasmExternRef} for simplicity, but that would
    // reject non-nullable types.
    type_.base.is_abstract_ref()
        && !*SharedFlag::to_bool_ref(&type_.base.is_shared())
        && type_.base.generic_kind() == generic_kind::kExtern
}

pub unsafe fn IsStringOrExternRef(type_: CanonicalValueType) -> bool { IsStringRef(type_) || IsExternRef(type_) }

pub unsafe fn IsDataViewGetterSig(sig: *const CanonicalSig, return_type: CanonicalValueType) -> bool {
    Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 3
        && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
        && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            0,
        ))
        && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            1,
        ))
        && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            2,
        ))
        && Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, 0).op_eq(return_type)
}

pub unsafe fn IsDataViewSetterSig(sig: *const CanonicalSig, value_type: CanonicalValueType) -> bool {
    Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 4
        && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 0
        && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            0,
        ))
        && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            1,
        ))
        && Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 2).op_eq(value_type)
        && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
            sig as *const Signature_CanonicalValueType,
            3,
        ))
}

pub unsafe fn GetFunctionSigForFastApiImport(
    storage: *mut WasmModuleSignatureStorage,
    info: *const CFunctionInfo,
) -> *const MachineSignature {
    let arg_count: u32 = (*info).ArgumentCount();
    let ret_count =
        if (*CFunctionInfo::ReturnInfo(info)).GetType() == c_type_info_type::kVoid { 0i32 } else { 1i32 } as u32;
    let param_offset: u32 = 1;
    let mut sig_builder = SignatureBuilder_MachineSignature_MachineType::new_WasmModuleSignatureStorage(
        storage,
        ret_count as usize,
        arg_count.wrapping_sub(param_offset) as usize,
    );
    if ret_count != 0 {
        SignatureBuilder_MachineSignature_MachineType::AddReturn(
            &raw mut sig_builder,
            MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(info)),
        );
    }
    for i in param_offset..arg_count {
        SignatureBuilder_MachineSignature_MachineType::AddParam(
            &raw mut sig_builder,
            MachineType::TypeForCType(*CFunctionInfo::ArgumentInfo(info, i)),
        );
    }
    SignatureBuilder_MachineSignature_MachineType::Get(&raw const sig_builder)
}

// This detects imports of the forms:
// - `Function.prototype.call.bind(foo)`, where `foo` is something that has a
//   Builtin id.
// - JSFunction with Builtin id (e.g. `parseFloat`, `Math.sin`).
pub unsafe fn CheckForWellKnownImport(
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    func_index: i32,
    callable: DirectHandle_JSReceiver,
    sig: *const CanonicalSig,
) -> WellKnownImport {
    let kGeneric: WellKnownImport = well_known_import::kGeneric;
    if trusted_instance_data.is_null() {
        return kGeneric;
    }
    // Check for plain JS functions.
    if IsJSFunction_Tagged_HeapObject(callable.op_deref().base) {
        let mut sfi = JSFunction::shared(
            Cast_JSFunction_JSReceiver_Tagged(callable.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        );
        if !SharedFunctionInfo::HasBuiltinId(sfi.op_arrow()) {
            return kGeneric;
        }
        // This needs to be a separate switch because it allows other cases than
        // the one below. Merging them would be invalid, because we would then
        // recognize receiver-requiring methods even when they're (erroneously)
        // being imported such that they don't get a receiver.
        match SharedFunctionInfo::builtin_id(sfi.op_arrow()) {
            builtin::NumberParseFloat => {
                if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 1
                    && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                    && IsStringRef(Signature_CanonicalValueType::GetParam(
                        sig as *const Signature_CanonicalValueType,
                        0,
                    ))
                    && kWasmF64.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                        sig as *const Signature_CanonicalValueType,
                        0,
                    ))
                {
                    return well_known_import::kParseFloat;
                }
            }
            builtin::MathAcos => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Acos;
                }
            }
            builtin::MathAsin => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Asin;
                }
            }
            builtin::MathAtan => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Atan;
                }
            }
            builtin::MathAtan2 => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_dd.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Atan2;
                }
            }
            builtin::MathCos => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Cos;
                }
            }
            builtin::MathSin => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Sin;
                }
            }
            builtin::MathTan => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Tan;
                }
            }
            builtin::MathExp => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Exp;
                }
            }
            builtin::MathLog => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Log;
                }
            }
            builtin::MathPow => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_dd.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Pow;
                }
            }
            builtin::MathSqrt => {
                if !(*v8_flags.p()).wasm_math_intrinsics.to_bool() {
                    return kGeneric;
                }
                let builtin_sig: *const FunctionSig = kSig_d_d.p();
                if EquivalentNumericSig(sig, builtin_sig) {
                    return well_known_import::kMathF64Sqrt;
                }
            }
            _ => {}
        }
        return kGeneric;
    }
    // Check for bound JS functions.
    // First part: check that the callable is a bound function whose target
    // is {Function.prototype.call}, and which only binds a receiver.
    if !IsJSBoundFunction_Tagged_HeapObject(callable.op_deref().base) {
        return kGeneric;
    }
    let bound = Cast_JSBoundFunction_be18(callable, SourceLocation::CurrentIfDebug());
    if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*JSBoundFunction::bound_arguments(bound.op_arrow().op_arrow().op_arrow()).op_arrow()).base.base,
    )) != 0
    {
        return kGeneric;
    }
    if !IsJSFunction_Tagged_HeapObject(
        JSBoundFunction::bound_target_function(bound.op_arrow().op_arrow().op_arrow()).base,
    ) {
        return kGeneric;
    }
    let mut sfi = JSFunction::shared(
        Cast_JSFunction_JSCallable_Tagged(
            JSBoundFunction::bound_target_function(bound.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    );
    if !SharedFunctionInfo::HasBuiltinId(sfi.op_arrow()) {
        return kGeneric;
    }
    if SharedFunctionInfo::builtin_id(sfi.op_arrow()) != builtin::FunctionPrototypeCall {
        return kGeneric;
    }
    // Second part: check if the bound receiver is one of the builtins for which
    // we have special-cased support.
    let bound_this = JSBoundFunction::bound_this(bound.op_arrow().op_arrow().op_arrow()).base;
    if !IsJSFunction(bound_this) {
        return kGeneric;
    }
    sfi = JSFunction::shared(Cast_JSFunction_Object_Tagged(bound_this, SourceLocation::CurrentIfDebug()).op_arrow());
    let isolate = Isolate::Current();
    if (*v8_flags.p()).wasm_fast_api.to_bool() && SharedFunctionInfo::IsApiFunction(sfi.op_arrow()) {
        let api_func_data = SharedFunctionInfo::api_func_data(sfi.op_arrow());
        let mut c_function = FindSupportedWasmFastApiFunction(
            isolate,
            sig,
            sfi,
            api_func_data,
            receiver_kind::kFirstParamIsReceiver,
            false,
        );
        if optional_CFunctionWithSignature::to_bool(&raw const c_function) {
            let native_module =
                WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow().op_arrow().op_arrow());
            if !NativeModule::TrySetFastApiCallTarget(
                native_module,
                func_index,
                (*optional_CFunctionWithSignature::op_arrow(&raw mut c_function)).address,
            ) {
                return kGeneric;
            }
            // Store the signature of the C++ function in the native_module. We check
            // first if the signature already exists in the native_module such that we
            // do not create a copy of the signature unnecessarily. Since
            // `has_fast_api_signature` and `set_fast_api_signature` don't happen
            // atomically, it is still possible that multiple copies of the signature
            // get created. However, the `TrySetFastApiCallTarget` above guarantees
            // that if there are concurrent calls to `set_cast_api_signature`, then
            // all calls would store the same signature to the native module.
            if !NativeModule::has_fast_api_signature(native_module, func_index) {
                let _lock = rt::scoped(MutexGuard::new(
                    &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).signature_storage_mutex,
                ));
                NativeModule::set_fast_api_signature(
                    native_module,
                    func_index,
                    GetFunctionSigForFastApiImport(
                        &raw mut (*(NativeModule::module(native_module) as *mut WasmModule)).signature_storage,
                        (*optional_CFunctionWithSignature::op_arrow(&raw mut c_function)).signature,
                    ),
                );
            }
            let js_signature = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
                FunctionTemplateInfo::signature(api_func_data.op_arrow()).base,
                isolate,
            );
            let callback_data = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                FunctionTemplateInfo::callback_data(api_func_data.op_arrow(), kAcquireLoad),
                isolate,
            );
            let fast_api_call_data =
                Factory::NewWasmFastApiCallData(Isolate::factory(isolate), js_signature, callback_data);
            TaggedArrayBase_FixedArray_Object::set(
                WasmTrustedInstanceData::well_known_imports(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                    .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                func_index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(fast_api_call_data.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            return well_known_import::kFastAPICall;
        }
    }
    if !SharedFunctionInfo::HasBuiltinId(sfi.op_arrow()) {
        return kGeneric;
    }
    match SharedFunctionInfo::builtin_id(sfi.op_arrow()) {
        builtin::StringPrototypeToLocaleLowerCase => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 2
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && IsStringRef(Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 0))
                && IsStringRef(Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 1))
                && IsStringRef(Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, 0))
            {
                TaggedArrayBase_FixedArray_Object::set(
                    WasmTrustedInstanceData::well_known_imports(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    func_index as u32,
                    bound_this,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                return well_known_import::kStringToLocaleLowerCaseStringref;
            }
        }
        builtin::StringPrototypeToLowerCaseIntl => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 1
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && IsStringRef(Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 0))
                && IsStringRef(Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, 0))
            {
                return well_known_import::kStringToLowerCaseStringref;
            } else if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 1
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kStringToLowerCaseImported;
            }
        }
        builtin::DataViewPrototypeGetBigInt64 => {
            if IsDataViewGetterSig(sig, kWasmI64.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetBigInt64;
            }
        }
        builtin::DataViewPrototypeGetBigUint64 => {
            if IsDataViewGetterSig(sig, kWasmI64.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetBigUint64;
            }
        }
        builtin::DataViewPrototypeGetFloat32 => {
            if IsDataViewGetterSig(sig, kWasmF32.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetFloat32;
            }
        }
        builtin::DataViewPrototypeGetFloat64 => {
            if IsDataViewGetterSig(sig, kWasmF64.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetFloat64;
            }
        }
        builtin::DataViewPrototypeGetInt8 => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 2
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kDataViewGetInt8;
            }
        }
        builtin::DataViewPrototypeGetInt16 => {
            if IsDataViewGetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetInt16;
            }
        }
        builtin::DataViewPrototypeGetInt32 => {
            if IsDataViewGetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetInt32;
            }
        }
        builtin::DataViewPrototypeGetUint8 => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 2
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kDataViewGetUint8;
            }
        }
        builtin::DataViewPrototypeGetUint16 => {
            if IsDataViewGetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetUint16;
            }
        }
        builtin::DataViewPrototypeGetUint32 => {
            if IsDataViewGetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewGetUint32;
            }
        }
        builtin::DataViewPrototypeSetBigInt64 => {
            if IsDataViewSetterSig(sig, kWasmI64.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetBigInt64;
            }
        }
        builtin::DataViewPrototypeSetBigUint64 => {
            if IsDataViewSetterSig(sig, kWasmI64.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetBigUint64;
            }
        }
        builtin::DataViewPrototypeSetFloat32 => {
            if IsDataViewSetterSig(sig, kWasmF32.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetFloat32;
            }
        }
        builtin::DataViewPrototypeSetFloat64 => {
            if IsDataViewSetterSig(sig, kWasmF64.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetFloat64;
            }
        }
        builtin::DataViewPrototypeSetInt8 => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 3
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 0
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    2,
                ))
            {
                return well_known_import::kDataViewSetInt8;
            }
        }
        builtin::DataViewPrototypeSetInt16 => {
            if IsDataViewSetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetInt16;
            }
        }
        builtin::DataViewPrototypeSetInt32 => {
            if IsDataViewSetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetInt32;
            }
        }
        builtin::DataViewPrototypeSetUint8 => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 3
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 0
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    2,
                ))
            {
                return well_known_import::kDataViewSetUint8;
            }
        }
        builtin::DataViewPrototypeSetUint16 => {
            if IsDataViewSetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetUint16;
            }
        }
        builtin::DataViewPrototypeSetUint32 => {
            if IsDataViewSetterSig(sig, kWasmI32.to_CanonicalValueType()) {
                return well_known_import::kDataViewSetUint32;
            }
        }
        builtin::DataViewPrototypeGetByteLength => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 1
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmF64.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kDataViewByteLength;
            }
        }
        builtin::NumberPrototypeToString => {
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 2
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && IsStringOrExternRef(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kIntToString;
            }
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 1
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmF64.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && IsStringOrExternRef(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kDoubleToString;
            }
        }
        builtin::StringPrototypeIndexOf => {
            // (string, string, i32) -> (i32).
            if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 3
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && IsStringRef(Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 0))
                && IsStringRef(Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, 1))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    2,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kStringIndexOf;
            } else if Signature_CanonicalValueType::parameter_count(sig as *const Signature_CanonicalValueType) == 3
                && Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
                && kWasmExternRef.base.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    1,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetParam(
                    sig as *const Signature_CanonicalValueType,
                    2,
                ))
                && kWasmI32.op_eq_CanonicalValueType(Signature_CanonicalValueType::GetReturn(
                    sig as *const Signature_CanonicalValueType,
                    0,
                ))
            {
                return well_known_import::kStringIndexOfImported;
            }
        }
        _ => {}
    }
    kGeneric
}

impl ResolvedWasmImport {
    pub unsafe fn ctor(
        this: *mut Self,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        func_index: i32,
        callable: DirectHandle_JSReceiver,
        expected_type: CanonicalValueType,
        expected_sig: *const CanonicalSig,
        preknown_import: WellKnownImport,
    ) {
        (*this).well_known_status_ = well_known_import::kGeneric;
        (*this).suspend_ = kNoSuspend;
        (*this).callable_ = DirectHandle_JSReceiver::new();
        (*this).trusted_function_data_ = DirectHandle_WasmFunctionData::new();
        Self::SetCallable_DirectHandle_JSReceiver(this, Isolate::Current(), callable);
        (*this).kind_ =
            Self::ComputeKind(this, trusted_instance_data, func_index, expected_type, expected_sig, preknown_import);
        rt::check!(!((*this).suspend_ == kSuspend && ((*this).kind_ == import_call_kind::kWasmToWasm || (*this).kind_ == import_call_kind::kReexportedJSFunction)), V8_Fatal, c"!(suspend_ == kSuspend && (kind_ == ImportCallKind::kWasmToWasm || kind_ == ImportCallKind::kReexportedJSFunction))");
    }

    pub unsafe fn SetCallable(this: *mut Self, isolate: *mut Isolate, callable: Tagged_JSReceiver) {
        Self::SetCallable_DirectHandle_JSReceiver(this, isolate, direct_handle_JSReceiver(callable, isolate));
    }

    pub unsafe fn SetCallable_DirectHandle_JSReceiver(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle_JSReceiver,
    ) {
        (*this).callable_ = callable;
        (*this).trusted_function_data_ = DirectHandle_WasmFunctionData::new();
        if !IsJSFunction_Tagged_HeapObject(callable.op_deref().base) {
            return;
        }
        let sfi = JSFunction::shared(
            Cast_JSFunction_JSReceiver_Tagged((*this).callable_.op_deref(), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        let mut function_data = Tagged_WasmFunctionData::new();
        if TryCast_WasmFunctionData_8de0(
            SharedFunctionInfo::GetTrustedData(sfi.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
            &raw mut function_data,
        ) {
            let mut exported_data = Tagged_WasmExportedFunctionData::new();
            if TryCast_3311(function_data, &raw mut exported_data)
                && WasmExportedFunctionData::is_promising(exported_data.op_arrow())
            {
                // `WebAssembly.promising()` wrappers are plain JS functions, not Wasm
                // exported functions.
                return;
            }
            (*this).trusted_function_data_ = direct_handle_WasmFunctionData(function_data, isolate);
        }
    }

    pub unsafe fn ComputeKind(
        this: *mut Self,
        trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
        func_index: i32,
        expected_type: CanonicalValueType,
        expected_sig: *const CanonicalSig,
        preknown_import: WellKnownImport,
    ) -> ImportCallKind {
        // If we already have a compile-time import, simply pass that through.
        if IsCompileTimeImport(preknown_import) {
            (*this).well_known_status_ = preknown_import;
            if preknown_import == well_known_import::kConfigureAllPrototypes {
                // Note: this relies on no other WKI storing the same Smi in the
                // FixedArray. If that ever becomes a problem, we could switch to some
                // unique symbol (in read-only space). As of this writing, there are only
                // two other users of this array, and they both store HeapObjects.
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    WasmTrustedInstanceData::well_known_imports(trusted_instance_data.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    func_index as u32,
                    Smi::FromInt(well_known_import::kConfigureAllPrototypes as i32),
                );
            }
            return import_call_kind::kJSFunction;
        }
        let isolate = Isolate::Current();
        if IsWasmSuspendingObject_Tagged_HeapObject((*this).callable_.op_deref().base) {
            (*this).suspend_ = kSuspend;
            (*this).callable_ = DirectHandle_JSReceiver::new_JSReceiver(handle_JSReceiver(
                WasmSuspendingObject::callable(
                    Cast_3f5c((*this).callable_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            ));
        }
        if !(*this).trusted_function_data_.is_null() {
            let mut data = Tagged_WasmExportedFunctionData::new();
            if TryCast_3311((*this).trusted_function_data_.op_deref(), &raw mut data) {
                if !TypeCanonicalizer::IsCanonicalSubtype(
                    GetTypeCanonicalizer(),
                    CanonicalSig::index(WasmInternalFunction::sig(
                        WasmFunctionData::internal(data.op_arrow() as *const WasmFunctionData).op_arrow(),
                    )),
                    expected_type,
                ) {
                    return import_call_kind::kLinkError;
                }
                let function_index = WasmExportedFunctionData::function_index(data.op_arrow()) as u32;
                if function_index
                    >= (*WasmTrustedInstanceData::module(
                        WasmExportedFunctionData::instance_data(data.op_arrow()).op_arrow(),
                    ))
                    .num_imported_functions
                {
                    return import_call_kind::kWasmToWasm;
                }
                let mut entry = ImportedFunctionEntry::new(
                    direct_handle_WasmTrustedInstanceData(
                        WasmExportedFunctionData::instance_data(data.op_arrow()),
                        isolate,
                    ),
                    function_index as i32,
                );
                let import_data = TrustedCast_WasmImportData_Object_Tagged(
                    ImportedFunctionEntry::implicit_arg(&raw mut entry),
                    SourceLocation::CurrentIfDebug(),
                );
                if WasmInternalFunction::sig(
                    WasmFunctionData::internal(data.op_arrow() as *const WasmFunctionData).op_arrow(),
                ) != expected_sig
                    || WasmImportData::native_context(import_data.op_arrow())
                        .base
                        .base
                        .op_ne_1_usize(Isolate::raw_native_context(isolate).base.base)
                {
                    if !FlagValues::wasm_jitless.to_bool() {
                        return import_call_kind::kReexportedJSFunction;
                    }
                } else {
                    // Resolve the shortcut to the underlying callable and continue.
                    (*this).suspend_ = WasmImportData::suspend(import_data.op_arrow());
                    Self::SetCallable(this, isolate, ImportedFunctionEntry::callable(&raw mut entry));
                }
            }
        }
        if WasmCapiFunction::IsWasmCapiFunction(Tagged_Object::new_TaggedImpl_1_usize(
            (*this).callable_.op_deref().base.base,
        )) {
            // TODO(jkummerow): Update this to follow the style of the other kinds of
            // functions.
            let capi_function = Cast_WasmCapiFunction_1faa((*this).callable_, SourceLocation::CurrentIfDebug());
            if !WasmCapiFunction::MatchesSignature(
                capi_function.op_arrow().op_arrow().op_arrow(),
                CanonicalSig::index(expected_sig),
            ) {
                return import_call_kind::kLinkError;
            }
            return import_call_kind::kWasmToCapi;
        }
        // Assuming we are calling to JS, check whether this would be a runtime error.
        if !IsJSCompatibleSignature(expected_sig) {
            return import_call_kind::kRuntimeTypeError;
        }
        // Check if this can be a JS fast API call.
        if (*v8_flags.p()).turbo_fast_api_calls.to_bool()
            && ResolveBoundJSFastApiFunction(expected_sig, (*this).callable_)
        {
            return import_call_kind::kWasmToJSFastApi;
        }
        (*this).well_known_status_ =
            CheckForWellKnownImport(trusted_instance_data, func_index, (*this).callable_, expected_sig);
        if (*this).well_known_status_ == well_known_import::kLinkError {
            return import_call_kind::kLinkError;
        }
        if IsJSFunction_Tagged_HeapObject((*this).callable_.op_deref().base) {
            let function = Cast_JSFunction_d281((*this).callable_, SourceLocation::CurrentIfDebug());
            let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                JSFunction::shared(function.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            if IsClassConstructor(SharedFunctionInfo::kind(shared.op_arrow().op_arrow().op_arrow())) {
                // Class constructor will throw anyway.
                return import_call_kind::kUseCallBuiltin;
            }
            return import_call_kind::kJSFunction;
        }
        // Unknown case. Use the call builtin.
        import_call_kind::kUseCallBuiltin
    }
}

// A helper class to simplify instantiating a module from a module object.
// It closes over the {Isolate}, the {ErrorThrower}, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstanceBuilder {
    pub isolate_: *mut Isolate,
    pub context_id_: Recorder_ContextId,
    pub native_module_: shared_ptr_NativeModule,
    pub wire_bytes_: Vector_const_u8,
    pub enabled_: WasmEnabledFeatures,
    pub module_: *const WasmModule,
    pub thrower_: *mut ErrorThrower,
    pub untrusted_module_object_: DirectHandle_WasmModuleObject,
    pub trusted_data_: DirectHandle_WasmTrustedInstanceData,
    pub ffi_: MaybeDirectHandle_JSReceiver,
    pub maybe_instance_map_: MaybeDirectHandle_Map,
    pub untagged_globals_: DirectHandle_ByteArray,
    pub tagged_globals_: DirectHandle_FixedArray,
    pub tags_wrappers_: DirectHandleVector_WasmTagObject,
    pub start_function_: DirectHandle_JSFunction,
    pub sanitized_imports_: DirectHandleVector_Object,
    pub well_known_imports_: vector_WellKnownImport,
    // We pass this {Zone} to the temporary {WasmFullDecoder} we allocate during
    // each call to {EvaluateConstantExpression}, and reset it after each such
    // call. This has been found to improve performance a bit over allocating a
    // new {Zone} each time.
    pub init_expr_zone_: Zone,
}

impl rt::Destroy for InstanceBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstanceBuilder) { InstanceBuilder::dtor(this) }
}

impl InstanceBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Zone::dtor(&raw mut (*this).init_expr_zone_);
        vector_WellKnownImport::dtor(&raw mut (*this).well_known_imports_);
        DirectHandleVector_Object::dtor(&raw mut (*this).sanitized_imports_);
        DirectHandleVector_WasmTagObject::dtor(&raw mut (*this).tags_wrappers_);
        shared_ptr_NativeModule::dtor(&raw mut (*this).native_module_);
    }

    #[inline]
    pub unsafe fn ImportName(ret: *mut string, this: *mut Self, index: u32) {
        let import: *const WasmImport =
            vector_WasmImport::op_index(&raw const (*(*this).module_).import_table, index as usize);
        let wire_bytes_start = (*this).wire_bytes_.data() as *const i8;
        rt::large!(oss, ostringstream);
        ostringstream::ctor(oss);
        let _oss = rt::guard(oss);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"Import #".as_ptr()), index),
            c" \"".as_ptr(),
        );
        ostream::write(
            oss as *mut ostream,
            wire_bytes_start.offset((*import).module_name.offset() as isize),
            (*import).module_name.length() as isize,
        );
        op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"\" \"".as_ptr());
        ostream::write(
            oss as *mut ostream,
            wire_bytes_start.offset((*import).field_name.offset() as isize),
            (*import).field_name.length() as isize,
        );
        op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"\"".as_ptr());
        ostringstream::str__const(ret, oss);
    }

    #[inline]
    pub unsafe fn ImportName_DirectHandle_String_(
        ret: *mut string,
        this: *mut Self,
        index: u32,
        module_name: DirectHandle_String_,
    ) {
        rt::large!(oss, ostringstream);
        ostringstream::ctor(oss);
        let _oss = rt::guard(oss);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(oss as *mut ostream, c"Import #".as_ptr()), index),
                    c" \"".as_ptr(),
                ),
                rt::scoped(String_::ToCString(
                    module_name.op_arrow().op_arrow().op_arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            ),
            c"\"".as_ptr(),
        );
        ostringstream::str__const(ret, oss);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTask {
    pub base: Task,
    pub native_module_: weak_ptr_NativeModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteOutPGOTask_vtable {
    pub destroy: unsafe fn(*mut WriteOutPGOTask),
    pub delete: unsafe fn(*mut WriteOutPGOTask),
    pub Run: unsafe fn(*mut WriteOutPGOTask),
}

pub static WriteOutPGOTask_VTABLE: rt::Const<(rt::VTable<WriteOutPGOTask_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteOutPGOTask_vtable {
        destroy: WriteOutPGOTask::dtor,
        delete: |p0| unsafe {
            WriteOutPGOTask::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: WriteOutPGOTask::Run,
    },
},));

impl WriteOutPGOTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const WriteOutPGOTask_VTABLE.0.0.slots as *const rt::Table;
        weak_ptr_NativeModule::dtor(&raw mut (*this).native_module_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(mut native_module: weak_ptr_NativeModule) -> Self {
        let _native_module = rt::guard(&raw mut native_module);
        let mut this = Self {
            base: Task::new(),
            native_module_: weak_ptr_NativeModule::__Cr_new_weak_ptr_NativeModule_ref_92a9f(&raw mut native_module),
        };
        this.base.vptr = &raw const WriteOutPGOTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut native_module = weak_ptr_NativeModule::lock(&raw const (*this).native_module_);
        let _native_module = rt::guard(&raw mut native_module);
        if !native_module.to_bool() {
            return;
        }
        DumpProfileToFile(
            NativeModule::module(native_module.op_arrow()),
            NativeModule::wire_bytes(native_module.op_arrow()),
            NativeModule::tiering_budget_array(native_module.op_arrow()),
        );
        Self::Schedule(weak_ptr_NativeModule::__Cr_new_weak_ptr_NativeModule_ref_8ba5e((*this).native_module_));
    }

    #[inline]
    pub unsafe fn Schedule(mut native_module: weak_ptr_NativeModule) {
        let _native_module = rt::guard(&raw mut native_module);
        // Write out PGO info every 10 seconds.
        Platform::PostDelayedTaskOnWorkerThread(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::new_WriteOutPGOTask_40dc(
                &mut rt::scoped(make_unique_WriteOutPGOTask_c1e9(&raw mut native_module)).0,
            ),
            10.0,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_794e1.p() }),
        );
    }
}

pub unsafe fn InstantiateToInstanceObject(
    isolate: *mut Isolate,
    thrower: *mut ErrorThrower,
    module_object: DirectHandle_WasmModuleObject,
    imports: MaybeDirectHandle_JSReceiver,
    maybe_instance_map: MaybeDirectHandle_Map,
) -> MaybeDirectHandle_WasmInstanceObject {
    let context_id = Isolate::GetOrRegisterRecorderContextId(
        isolate,
        DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
    );
    rt::large!(builder, InstanceBuilder);
    InstanceBuilder::ctor(builder, isolate, context_id, thrower, module_object, imports, maybe_instance_map);
    let _builder = rt::guard(builder);
    let instance_object = InstanceBuilder::Build(builder);
    if !instance_object.is_null() {
        let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
        let _native_module = rt::guard(&raw mut native_module);
        if (*v8_flags.p()).wasm_pgo_to_file.to_bool()
            && NativeModule::ShouldPgoDataBeWritten(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module))
            && (*NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)))
                .num_declared_functions
                > 0
        {
            WriteOutPGOTask::Schedule(weak_ptr_NativeModule::new_NativeModule_0(
                rt::scoped(CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_c593a(&raw mut native_module)).0,
            ));
        }
        if InstanceBuilder::ExecuteStartFunction(builder) {
            return instance_object;
        }
    }
    MaybeDirectHandle_WasmInstanceObject::new()
}

impl InstanceBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        context_id: Recorder_ContextId,
        thrower: *mut ErrorThrower,
        module_object: DirectHandle_WasmModuleObject,
        ffi: MaybeDirectHandle_JSReceiver,
        maybe_instance_map: MaybeDirectHandle_Map,
    ) {
        (*this).isolate_ = isolate;
        (*this).context_id_ = context_id;
        (*this).native_module_ = {
            CppGCManaged_NativeModule_Ptr::internal_as_shared_ptr_c593a(
                &mut rt::scoped(WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow())).0,
            )
        };
        (*this).wire_bytes_ = NativeModule::wire_bytes((*this).native_module_.op_arrow());
        (*this).enabled_ = NativeModule::enabled_features((*this).native_module_.op_arrow());
        (*this).module_ = NativeModule::module((*this).native_module_.op_arrow());
        (*this).thrower_ = thrower;
        (*this).untrusted_module_object_ = module_object;
        (*this).trusted_data_ = DirectHandle_WasmTrustedInstanceData::new();
        (*this).ffi_ = ffi;
        (*this).maybe_instance_map_ = maybe_instance_map;
        (*this).untagged_globals_ = DirectHandle_ByteArray::new();
        (*this).tagged_globals_ = DirectHandle_FixedArray::new();
        (*this).tags_wrappers_ = DirectHandleVector_WasmTagObject::new_Isolate(isolate);
        (*this).start_function_ = DirectHandle_JSFunction::new();
        (*this).sanitized_imports_ = DirectHandleVector_Object::new_Isolate(isolate);
        (*this).well_known_imports_ = vector_WellKnownImport::new();
        Zone::ctor(
            &raw mut (*this).init_expr_zone_,
            Isolate::allocator((*this).isolate_),
            c"constant expression zone".as_ptr(),
        );
        DirectHandleVector_Object::reserve(
            &raw mut (*this).sanitized_imports_,
            vector_WasmImport::size(&raw const (*(*this).module_).import_table),
        );
        vector_WellKnownImport::reserve(
            &raw mut (*this).well_known_imports_,
            (*(*this).module_).num_imported_functions as usize,
        );
    }

    // Build an instance, in all of its glory.
    pub unsafe fn Build(this: *mut Self) -> MaybeDirectHandle_WasmInstanceObject {
        // Will check whether {ffi_} is available.
        Self::SanitizeImports(this);
        if ErrorThrower::error((*this).thrower_) {
            return MaybeDirectHandle_WasmInstanceObject::new();
        }
        // From here on, we expect the build pipeline to run without exiting to JS.
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, (*this).isolate_);
        let _no_js = rt::guard(&raw mut no_js);
        // Remember the start of instantiation, if we have a high resolution timer.
        let mut start = TimeTicks::new();
        if TimeTicks::IsHighResolution() {
            start = TimeTicks::Now();
        }
        // Phase 1: uses a {TrustedPointerPublishingScope} to make the new,
        // partially-initialized instance inaccessible in case of failure.
        if Self::Build_Phase1(this, &raw const no_js).IsNothing() {
            return MaybeDirectHandle_WasmInstanceObject::new();
        }
        // Phase 2: assumes that the new instance is already sufficiently
        // consistently initialized to be exposed to user code.
        if Self::Build_Phase2(this).IsNothing() {
            return MaybeDirectHandle_WasmInstanceObject::new();
        }
        let mut module_instantiated = WasmModuleInstantiated {
            async_: false,
            success: true,
            imported_function_count: (*(*this).module_).num_imported_functions as usize,
            wall_clock_duration_in_us: -1,
        };
        if !start.base.IsNull() {
            let duration: TimeDelta = TimeTicks::Now().base.op_sub_TimeTicks(start);
            module_instantiated.wall_clock_duration_in_us = TimeDelta::InMicroseconds(&raw const duration);
            TimedHistogram::AddTimedSample(
                Counters::wasm_instantiate_wasm_module_time(Isolate::counters((*this).isolate_)),
                duration,
            );
        }
        Recorder::DelayMainThreadEvent_WasmModuleInstantiated(
            (*Isolate::metrics_recorder((*this).isolate_)).op_arrow(),
            &raw const module_instantiated,
            (*this).context_id_,
        );
        // Publish any delayed counter updates.
        DelayedCounterUpdates::Publish(
            NativeModule::counter_updates((*this).native_module_.op_arrow()),
            (*this).isolate_,
        );
        WasmWrapperCache_ImportWrapperCacheKey::PublishCounterUpdates(
            GetWasmImportWrapperCache() as *mut WasmWrapperCache_ImportWrapperCacheKey,
            (*this).isolate_,
        );
        WasmWrapperCache_StackEntryWrapperCacheKey::PublishCounterUpdates(
            GetWasmStackEntryWrapperCache() as *mut WasmWrapperCache_StackEntryWrapperCacheKey,
            (*this).isolate_,
        );
        MaybeDirectHandle_WasmInstanceObject::new_WasmInstanceObject(direct_handle_WasmInstanceObject(
            WasmTrustedInstanceData::instance_object((*this).trusted_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        ))
    }

    pub unsafe fn Build_Phase1(this: *mut Self, no_js: *const DisallowJavascriptExecution) -> Maybe_bool {
        // Any trusted pointers created here will be zapped unless instantiation
        // successfully runs to completion, to prevent trusted objects that violate
        // their own internal invariants because they're only partially-initialized
        // from becoming accessible to untrusted code.
        // We assume failure for now, and will update to success later.
        let mut publish_trusted_objects = rt::room!(TrustedPointerPublishingScope);
        TrustedPointerPublishingScope::ctor(&raw mut publish_trusted_objects, (*this).isolate_, no_js);
        let _publish_trusted_objects = rt::guard(&raw mut publish_trusted_objects);
        TrustedPointerPublishingScope::MarkFailure(&raw mut publish_trusted_objects);
        if FlagValues::trace_wasm_instances.to_bool() {
            PrintF(c"New module instantiation for %p\n".as_ptr(), rt::va!((*this).native_module_.get()));
        }
        (*this).trusted_data_ = WasmTrustedInstanceData::New(
            (*this).isolate_,
            (*this).untrusted_module_object_,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54((*this).native_module_),
            (*this).maybe_instance_map_,
        );
        // --------------------------------------------------------------------------
        // Set up the memory buffers and memory objects and attach them to the
        // instance.
        // --------------------------------------------------------------------------
        let memory_objects = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            WasmTrustedInstanceData::memory_objects((*this).trusted_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        // First process all imported memories, then allocate non-imported ones.
        if !Self::ProcessImportedMemories(this, memory_objects) {
            return Maybe_bool::new();
        }
        let num_memories = vector_WasmMemory::size(&raw const (*(*this).module_).memories) as u32;
        for memory_index in 0..num_memories {
            if !IsUndefined(TaggedArrayBase_FixedArray_Object::get(
                memory_objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                memory_index,
            )) {
                continue;
            }
            let mut memory_object = DirectHandle_WasmMemoryObject::new();
            if Self::AllocateMemory(this, memory_index).ToHandle_WasmMemoryObject(&raw mut memory_object) {
                TaggedArrayBase_FixedArray_Object::set(
                    memory_objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    memory_index,
                    Tagged_Object::new_TaggedImpl_1_usize(memory_object.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                return Maybe_bool::new();
            }
        }
        // --------------------------------------------------------------------------
        // Set up the globals for the new instance.
        // --------------------------------------------------------------------------
        let untagged_globals_buffer_size = (*(*this).module_).untagged_globals_buffer_size;
        if untagged_globals_buffer_size > 0 {
            (*this).untagged_globals_ = DirectHandle_ByteArray::new_ByteArray(FactoryBase_Factory::NewByteArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                untagged_globals_buffer_size,
                allocation_type::kOld,
                kTaggedAligned,
            ));
            fill_u8_ptr_i32(
                PrimitiveArrayBase_ByteArray_u8::begin(
                    (*this).untagged_globals_.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
                ),
                PrimitiveArrayBase_ByteArray_u8::end(
                    (*this).untagged_globals_.op_arrow().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
                ),
                &0,
            );
            WasmTrustedInstanceData::set_untagged_globals_buffer(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                (*this).untagged_globals_.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        let tagged_globals_buffer_size = (*(*this).module_).tagged_globals_buffer_size;
        if tagged_globals_buffer_size > 0 {
            (*this).tagged_globals_ = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                tagged_globals_buffer_size,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            WasmTrustedInstanceData::set_tagged_globals_buffer(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                (*this).tagged_globals_.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Set up the array of references to imported globals' array buffers.
        // --------------------------------------------------------------------------
        if (*(*this).module_).num_imported_mutable_globals > 0 {
            // TODO(binji): This allocates one slot for each mutable global, which is
            // more than required if multiple globals are imported from the same
            // module.
            let buffers_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                (*(*this).module_).num_imported_mutable_globals,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            WasmTrustedInstanceData::set_imported_mutable_globals_buffers(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                buffers_array.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Set up the tag table used for exception tag checks.
        // --------------------------------------------------------------------------
        let tags_count = vector_WasmTag::size(&raw const (*(*this).module_).tags) as i32;
        if tags_count > 0 {
            let tag_table =
                DirectHandle_TrustedFixedArray::new_TrustedFixedArray(FactoryBase_Factory::NewTrustedFixedArray(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    tags_count as u32,
                    allocation_type::kTrusted,
                ));
            WasmTrustedInstanceData::set_tags_table(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                tag_table.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            DirectHandleVector_WasmTagObject::resize(&raw mut (*this).tags_wrappers_, tags_count as usize);
        }
        // --------------------------------------------------------------------------
        // Set up table storage space, and initialize it for non-imported tables.
        // --------------------------------------------------------------------------
        let table_count = vector_WasmTable::size(&raw const (*(*this).module_).tables) as u32;
        if table_count > 0 {
            let tables = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                table_count,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let dispatch_tables =
                DirectHandle_ProtectedFixedArray::new_ProtectedFixedArray(FactoryBase_Factory::NewProtectedFixedArray(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    table_count,
                ));
            WasmTrustedInstanceData::set_tables(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                tables.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            WasmTrustedInstanceData::set_dispatch_tables(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                dispatch_tables.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
            for i in (*(*this).module_).num_imported_tables..table_count {
                let table: *const WasmTable =
                    vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, i as usize);
                let canonical_type = WasmModule::canonical_type((*this).module_, (*table).type_);
                // Initialize tables with null for now. We will initialize non-defaultable
                // tables later, in {SetTableInitialValues}.
                let mut dispatch_table = DirectHandle_WasmDispatchTable::new();
                let table_obj = WasmTableObject::New(
                    (*this).isolate_,
                    (*this).trusted_data_,
                    (*table).type_,
                    canonical_type,
                    (*table).initial_size,
                    (*table).has_maximum_size,
                    (*table).maximum_size,
                    DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(
                        if (*table).type_.base.use_wasm_null() {
                            DirectHandle_HeapObject::new_WasmNull(FactoryBase_Factory::wasm_null(Isolate::factory(
                                (*this).isolate_,
                            )
                                as *mut FactoryBase_Factory))
                        } else {
                            DirectHandle_HeapObject::new_Null(FactoryBase_Factory::null_value(Isolate::factory(
                                (*this).isolate_,
                            )
                                as *mut FactoryBase_Factory))
                        },
                    ),
                    (*table).address_type,
                    &raw mut dispatch_table,
                    MaybeDirectHandle_Map::new(),
                );
                TaggedArrayBase_FixedArray_Object::set(
                    tables.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Tagged_Object::new_TaggedImpl_1_usize(table_obj.op_deref().base.base),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                TaggedArrayBase_a8fc::set(
                    dispatch_tables.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_a8fc,
                    i,
                    Tagged_Union_Smi_TrustedObject::new_WasmDispatchTable(dispatch_table.op_deref()),
                    TaggedArrayBase_a8fc::kDefaultMode,
                );
                if i == 0 {
                    WasmTrustedInstanceData::set_dispatch_table0(
                        (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                        dispatch_table.op_deref(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
        }
        // --------------------------------------------------------------------------
        // Process the imports for the module.
        // --------------------------------------------------------------------------
        if !vector_WasmImport::empty(&raw const (*(*this).module_).import_table) {
            if !Self::ProcessImports(this) {
                return Maybe_bool::new();
            }
        }
        // --------------------------------------------------------------------------
        // Create maps for managed objects (GC proposal).
        // Must happen before {InitGlobals} because globals can refer to these maps.
        // --------------------------------------------------------------------------
        if !vector_CanonicalTypeIndex::empty(&raw const (*(*this).module_).isorecursive_canonical_type_ids) {
            TypeCanonicalizer::PrepareForCanonicalTypeId(
                (*this).isolate_,
                WasmModule::MaxCanonicalTypeIndex((*this).module_),
                SharedFlag::base_new_bool_ref_a8397((*(*this).module_).has_shared_part),
            );
        }
        let managed_object_maps = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            vector_TypeDefinition::size(&raw const (*(*this).module_).types) as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut index: u32 = 0;
        while (index as usize) < vector_TypeDefinition::size(&raw const (*(*this).module_).types) {
            CreateMapForType(
                (*this).isolate_,
                (*this).module_,
                ModuleTypeIndex { base: TypeIndex { index } },
                managed_object_maps,
            );
            index = index.wrapping_add(1);
        }
        WasmTrustedInstanceData::set_managed_object_maps(
            (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
            managed_object_maps.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        // --------------------------------------------------------------------------
        // Allocate the array that will hold type feedback vectors.
        // --------------------------------------------------------------------------
        if (*v8_flags.p()).wasm_inlining.to_bool() {
            let num_functions = (*(*this).module_).num_declared_functions as i32;
            // Zero-fill the array so we can do a quick Smi-check to test if a given
            // slot was initialized.
            let vectors = FactoryBase_Factory::NewFixedArrayWithZeroes(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                num_functions as u32,
                allocation_type::kOld,
            );
            WasmTrustedInstanceData::set_feedback_vectors(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                vectors.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Process the initialization for the module's globals.
        // --------------------------------------------------------------------------
        Self::InitGlobals(this);
        if ErrorThrower::error((*this).thrower_) {
            return Maybe_bool::new();
        }
        // --------------------------------------------------------------------------
        // Initialize non-defaultable tables.
        // --------------------------------------------------------------------------
        Self::SetTableInitialValues(this);
        if ErrorThrower::error((*this).thrower_) {
            return Maybe_bool::new();
        }
        // --------------------------------------------------------------------------
        // Initialize the tags table.
        // --------------------------------------------------------------------------
        if tags_count > 0 {
            Self::InitializeTags(this);
        }
        // --------------------------------------------------------------------------
        // Set up uninitialized element segments.
        // --------------------------------------------------------------------------
        if !vector_WasmElemSegment::empty(&raw const (*(*this).module_).elem_segments) {
            let elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let mut i: u32 = 0;
            while (i as usize) < vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) {
                // Initialize declarative segments as empty. The rest remain
                // uninitialized.
                let is_declarative: bool =
                    (*vector_WasmElemSegment::op_index(&raw const (*(*this).module_).elem_segments, i as usize)).status
                        as i32
                        == WasmElemSegment::kStatusDeclarative as i32;
                TaggedArrayBase_FixedArray_Object::set(
                    elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    if is_declarative {
                        Cast_Object_FixedArray_Tagged(
                            FactoryBase_Factory::empty_fixed_array(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                            )
                            .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        Tagged_Object::new_TaggedImpl_1_usize(
                            FactoryBase_Factory::undefined_value(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                            )
                            .op_deref()
                            .base
                            .base,
                        )
                    },
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                i = i.wrapping_add(1);
            }
            WasmTrustedInstanceData::set_element_segments(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                elements.op_deref(),
                UPDATE_WRITE_BARRIER,
            );
        }
        // --------------------------------------------------------------------------
        // Create a wrapper for the start function.
        // --------------------------------------------------------------------------
        if (*(*this).module_).start_function_index >= 0 {
            let start_index = (*(*this).module_).start_function_index;
            let function: *const WasmFunction =
                vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, start_index as usize);
            if (*function).imported {
                let mut entry =
                    ImportedFunctionEntry::new((*this).trusted_data_, (*(*this).module_).start_function_index);
                let callable = ImportedFunctionEntry::maybe_callable(&raw mut entry);
                if IsJSFunction(callable) {
                    // If the start function was imported and calls into Blink, we have
                    // to pretend that the V8 API was used to enter its correct context.
                    // In order to simplify entering the context in {ExecuteStartFunction}
                    // below, we just record the callable as the start function.
                    (*this).start_function_ = direct_handle_JSFunction(
                        Cast_JSFunction_Object_Tagged(callable, SourceLocation::CurrentIfDebug()),
                        (*this).isolate_,
                    );
                }
            }
            if (*this).start_function_.is_null() {
                // TODO(clemensb): Don't generate an exported function for the start
                // function. Use CWasmEntry instead.
                let func_ref = WasmTrustedInstanceData::GetOrCreateFuncRef(
                    (*this).isolate_,
                    (*this).trusted_data_,
                    start_index,
                    kPrecreateExternal,
                );
                let internal = DirectHandle_WasmInternalFunction::new(
                    WasmFuncRef::internal(
                        func_ref.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate((*this).isolate_),
                    ),
                    (*this).isolate_,
                );
                (*this).start_function_ = WasmInternalFunction::GetOrCreateExternal(internal);
            }
        }
        if FlagValues::trace_wasm_instances.to_bool() {
            PrintF(c"Successfully built instance for module %p\n".as_ptr(), rt::va!((*this).native_module_.get()));
        }
        TrustedPointerPublishingScope::MarkSuccess(&raw mut publish_trusted_objects);
        Self::Build_Phase1_Infallible(this);
        Just_bool_148(true)
    }

    pub unsafe fn Build_Phase1_Infallible(this: *mut Self) {
        // --------------------------------------------------------------------------
        // Register with memories.
        // --------------------------------------------------------------------------
        let num_memories = vector_WasmMemory::size(&raw const (*(*this).module_).memories);
        let memory_objects = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            WasmTrustedInstanceData::memory_objects((*this).trusted_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let mut i: u32 = 0;
        while (i as usize) < num_memories {
            let memory = DirectHandle_WasmMemoryObject::new_Tagged_WasmMemoryObject(
                Cast_WasmMemoryObject_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        memory_objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            WasmMemoryObject::UseInInstance((*this).isolate_, memory, (*this).trusted_data_, i);
            i = i.wrapping_add(1);
        }
        // --------------------------------------------------------------------------
        // Register with tables.
        // --------------------------------------------------------------------------
        let num_tables = vector_WasmTable::size(&raw const (*(*this).module_).tables);
        let mut i: u32 = 0;
        while (i as usize) < num_tables {
            'next: {
                let mut dispatch_table = Tagged_WasmDispatchTable::new();
                if !TryCast_affb(
                    WasmTrustedInstanceData::dispatch_table((*this).trusted_data_.op_arrow().op_arrow().op_arrow(), i),
                    &raw mut dispatch_table,
                ) {
                    break 'next;
                }
                let dispatch_table_handle =
                    DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(dispatch_table, (*this).isolate_);
                WasmDispatchTable::AddUse((*this).isolate_, dispatch_table_handle, (*this).trusted_data_, i as i32);
            }
            i = i.wrapping_add(1);
        }
        let mut weak_instance_list = DirectHandle_WeakArrayList::new_Tagged_WeakArrayList(
            Script::wasm_weak_instance_list(
                WasmModuleObject::script((*this).untrusted_module_object_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            ),
            (*this).isolate_,
        );
        let instance_object = DirectHandle_WasmInstanceObject::new_Tagged_WasmInstanceObject(
            WasmTrustedInstanceData::instance_object((*this).trusted_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        weak_instance_list = WeakArrayList::Append(
            (*this).isolate_,
            weak_instance_list,
            MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_WasmInstanceObject(instance_object)),
            allocation_type::kYoung,
        );
        Script::set_wasm_weak_instance_list(
            WasmModuleObject::script((*this).untrusted_module_object_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            weak_instance_list.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn Build_Phase2(this: *mut Self) -> Maybe_bool {
        // --------------------------------------------------------------------------
        // Set up the exports object for the new instance.
        // --------------------------------------------------------------------------
        Self::ProcessExports(this);
        if ErrorThrower::error((*this).thrower_) {
            return Maybe_bool::new();
        }
        // --------------------------------------------------------------------------
        // Load element segments into tables.
        // --------------------------------------------------------------------------
        if vector_WasmTable::size(&raw const (*(*this).module_).tables) > 0 {
            Self::LoadTableSegments(this);
            if ErrorThrower::error((*this).thrower_) {
                return Maybe_bool::new();
            }
        }
        // --------------------------------------------------------------------------
        // Initialize the memory by loading data segments.
        // --------------------------------------------------------------------------
        if !vector_WasmDataSegment::empty(&raw const (*(*this).module_).data_segments) {
            Self::LoadDataSegments(this);
            if ErrorThrower::error((*this).thrower_) {
                return Maybe_bool::new();
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn ExecuteStartFunction(this: *mut Self) -> bool {
        if (*this).start_function_.is_null() {
            return true;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        // In case the start function calls out to Blink, we have to make sure that
        // the correct "entered context" is available. This is the equivalent of
        // v8::Context::Enter() and must happen in addition to the function call
        // sequence doing the compiled version of "isolate->set_context(...)".
        let hsi = Isolate::handle_scope_implementer((*this).isolate_);
        HandleScopeImplementer::EnterContext(
            hsi,
            JSFunction::native_context((*this).start_function_.op_arrow().op_arrow().op_arrow()),
        );
        // Call the JS function.
        let undefined = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase_Factory));
        let retval = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
            (*this).isolate_,
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction((*this).start_function_),
            undefined,
            Vector_const_DirectHandle_Object::new(),
        ));
        HandleScopeImplementer::LeaveContext(hsi);
        // {start_function_} has to be called only once.
        (*this).start_function_ = DirectHandle_JSFunction::new();
        if retval.is_null() {
            return false;
        }
        true
    }

    // Look up an import value in the {ffi_} object.
    pub unsafe fn LookupImport(
        this: *mut Self,
        index: u32,
        module_name: DirectHandle_String_,
        import_name: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        // Look up the module first.
        let mut module = DirectHandle_Object::new();
        let mut module_recv = DirectHandle_JSReceiver::new();
        if !Object::GetPropertyOrElement_DirectHandle_Name(
            (*this).isolate_,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver((*this).ffi_.ToHandleChecked()),
            DirectHandle_Name::new_String__DirectHandle_String_(module_name),
        )
        .ToHandle_Object_DirectHandle_Object_ptr(&raw mut module)
            || !TryCast_JSReceiver_Object_DirectHandle(module, &raw mut module_recv)
        {
            let error: *const i8 = if module.is_null() {
                c"module not found".as_ptr()
            } else {
                c"module is not an object or function".as_ptr()
            };
            {
                rt::temp!(t_1, string);
                ErrorThrower::TypeError(
                    (*this).thrower_,
                    c"%s: %s".as_ptr(),
                    rt::va!(
                        string::c_str({
                            Self::ImportName_DirectHandle_String_(t_1.p(), this, index, module_name);
                            t_1.live()
                        }),
                        error
                    ),
                );
            }
            return MaybeDirectHandle_Object::new();
        }
        let value =
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::GetPropertyOrElement_DirectHandle_Name(
                (*this).isolate_,
                DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(module_recv),
                DirectHandle_Name::new_String__DirectHandle_String_(import_name),
            ));
        if value.is_null() {
            {
                rt::temp!(t_2, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: import not found".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_2.p(), this, index);
                        t_2.live()
                    })),
                );
            }
            return MaybeDirectHandle_Object::new();
        }
        value
    }
}

pub unsafe fn MaybeMarkError(value: variant_WasmValue_MessageTemplate, thrower: *mut ErrorThrower) -> bool {
    if is_error(value) {
        ErrorThrower::RuntimeError(thrower, c"%s".as_ptr(), rt::va!(MessageFormatter::TemplateString(to_error(value))));
        return true;
    }
    false
}

impl InstanceBuilder {
    // Load data segments into the memory.
    pub unsafe fn LoadDataSegments(this: *mut Self) {
        let range_1: *const vector_WasmDataSegment = &raw const (*(*this).module_).data_segments;
        for segment in
            rt::each(vector_WasmDataSegment::begin(range_1).__i_, vector_WasmDataSegment::end_const(range_1).__i_)
        {
            let size: u32 = (*segment).source.length();
            // Passive segments are not copied during instantiation.
            if !(*segment).active {
                continue;
            }
            let dst_memory: *const WasmMemory = vector_WasmMemory::op_index_const(
                &raw const (*(*this).module_).memories,
                (*segment).memory_index as usize,
            );
            let mut dest_offset: usize = 0;
            let result = EvaluateConstantExpression(
                &raw mut (*this).init_expr_zone_,
                (*segment).dest_addr,
                (if WasmMemory::is_memory64(dst_memory) { kWasmI64 } else { kWasmI32 }).to_ValueType(),
                (*this).module_,
                (*this).isolate_,
                (*this).trusted_data_,
            );
            if MaybeMarkError(result, (*this).thrower_) {
                return;
            }
            if WasmMemory::is_memory64(dst_memory) {
                let dest_offset_64 = WasmValue::to_u64(&to_value(result));
                dest_offset = dest_offset_64.min(usize::MAX);
            } else {
                dest_offset = WasmValue::to_u32(&to_value(result)) as usize;
            }
            let memory_size = WasmTrustedInstanceData::memory_size(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                (*segment).memory_index,
            );
            if !IsInBounds_usize(dest_offset, size as usize, memory_size) {
                let segment_index =
                    rt::ptr_diff(segment, vector_WasmDataSegment::data(&raw const (*(*this).module_).data_segments))
                        as usize;
                ErrorThrower::RuntimeError(
                    (*this).thrower_,
                    c"data segment %zu is out of bounds (offset %zu, length %u, memory size %zu)".as_ptr(),
                    rt::va!(segment_index, dest_offset, size, memory_size),
                );
                return;
            }
            let memory_base = WasmTrustedInstanceData::memory_base(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                (*segment).memory_index,
            );
            rt::memcpy(
                memory_base.add(dest_offset) as *mut rt::c_void,
                (*this).wire_bytes_.begin().offset((*segment).source.offset() as isize) as *const rt::c_void,
                size as usize,
            );
        }
    }

    pub unsafe fn WriteGlobalValue(this: *mut Self, global: *const WasmGlobal, value: *const WasmValue) {
        if FlagValues::trace_wasm_instances.to_bool() {
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                PrintF(
                    c"init [globals_start=%p + %u] = %s, type = %s\n".as_ptr(),
                    rt::va!(
                        if (*global).type_.base.is_ref() {
                            HeapObject::address(
                                &raw const (*(*this).tagged_globals_.op_arrow().op_arrow().op_arrow()).base.base.base,
                            )
                        } else {
                            HeapObject::address(
                                &raw const (*(*this).untagged_globals_.op_arrow().op_arrow().op_arrow()).base.base.base,
                            )
                        } as *mut u8,
                        *(*global).index_in_buffer(),
                        string::c_str({
                            WasmValue::to_string(t_1.p(), value);
                            t_1.live()
                        }),
                        string::c_str({
                            ValueTypeBase::name(t_2.p(), &raw const (*global).type_.base);
                            t_2.live()
                        })
                    ),
                );
            }
        }
        if (*global).type_.base.is_numeric() {
            WasmValue::CopyTo(value, Self::GetRawUntaggedGlobalPtr_u8(this, global));
        } else {
            TaggedArrayBase_FixedArray_Object::set(
                (*this).tagged_globals_.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                *(*global).index_in_buffer(),
                WasmValue::to_ref(value).op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
    }
}

// Returns the name, Builtin ID, and "length" (in the JSFunction sense, i.e.
// number of parameters) for the function representing the given import.
pub unsafe fn NameBuiltinLength(wki: WellKnownImport) -> tuple_const_i8_ptr_Builtin_i32 {
    match wki {
        well_known_import::kConfigureAllPrototypes => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_2a3ae(
                c"configureAll".as_ptr() as *const [i8; 13],
                builtin::WebAssemblyConfigureAllPrototypes,
                4,
            )
        }
        well_known_import::kStringCast => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_cdc22(
                c"cast".as_ptr() as *const [i8; 5],
                builtin::WebAssemblyStringCast,
                1,
            )
        }
        well_known_import::kStringCastShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_cdc22(
                c"cast".as_ptr() as *const [i8; 5],
                builtin::WebAssemblyStringCast,
                1,
            )
        }
        well_known_import::kStringCharCodeAt => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_27c1d(
                c"charCodeAt".as_ptr() as *const [i8; 11],
                builtin::WebAssemblyStringCharCodeAt,
                2,
            )
        }
        well_known_import::kStringCharCodeAtShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_27c1d(
                c"charCodeAt".as_ptr() as *const [i8; 11],
                builtin::WebAssemblyStringCharCodeAt,
                2,
            )
        }
        well_known_import::kStringCodePointAt => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_b544a(
                c"codePointAt".as_ptr() as *const [i8; 12],
                builtin::WebAssemblyStringCodePointAt,
                2,
            )
        }
        well_known_import::kStringCodePointAtShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_b544a(
                c"codePointAt".as_ptr() as *const [i8; 12],
                builtin::WebAssemblyStringCodePointAt,
                2,
            )
        }
        well_known_import::kStringCompare => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_69598(
                c"compare".as_ptr() as *const [i8; 8],
                builtin::WebAssemblyStringCompare,
                2,
            )
        }
        well_known_import::kStringCompareShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_69598(
                c"compare".as_ptr() as *const [i8; 8],
                builtin::WebAssemblyStringCompare,
                2,
            )
        }
        well_known_import::kStringConcat => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"concat".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringConcat,
                2,
            )
        }
        well_known_import::kStringConcatShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"concat".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringConcat,
                2,
            )
        }
        well_known_import::kStringEquals => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"equals".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringEquals,
                2,
            )
        }
        well_known_import::kStringEqualsShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"equals".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringEquals,
                2,
            )
        }
        well_known_import::kStringFromCharCode => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_2a3ae(
                c"fromCharCode".as_ptr() as *const [i8; 13],
                builtin::WebAssemblyStringFromCharCode,
                1,
            )
        }
        well_known_import::kStringFromCharCodeShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_2a3ae(
                c"fromCharCode".as_ptr() as *const [i8; 13],
                builtin::WebAssemblyStringFromCharCodeShared,
                1,
            )
        }
        well_known_import::kStringFromCodePoint => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_08067(
                c"fromCodePoint".as_ptr() as *const [i8; 14],
                builtin::WebAssemblyStringFromCodePoint,
                1,
            )
        }
        well_known_import::kStringFromCodePointShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_08067(
                c"fromCodePoint".as_ptr() as *const [i8; 14],
                builtin::WebAssemblyStringFromCodePointShared,
                1,
            )
        }
        well_known_import::kStringFromUtf8Array => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_a189d(
                c"decodeStringFromUTF8Array".as_ptr() as *const [i8; 26],
                builtin::WebAssemblyStringFromUtf8Array,
                3,
            )
        }
        well_known_import::kStringFromUtf8ArrayShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_a189d(
                c"decodeStringFromUTF8Array".as_ptr() as *const [i8; 26],
                builtin::WebAssemblyStringFromUtf8ArrayShared,
                3,
            )
        }
        well_known_import::kStringFromWtf16Array => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_e0a95(
                c"fromCharCodeArray".as_ptr() as *const [i8; 18],
                builtin::WebAssemblyStringFromWtf16Array,
                3,
            )
        }
        well_known_import::kStringFromWtf16ArrayShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_e0a95(
                c"fromCharCodeArray".as_ptr() as *const [i8; 18],
                builtin::WebAssemblyStringFromWtf16ArrayShared,
                3,
            )
        }
        well_known_import::kStringIntoUtf8Array => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_a189d(
                c"encodeStringIntoUTF8Array".as_ptr() as *const [i8; 26],
                builtin::WebAssemblyStringIntoUtf8Array,
                3,
            )
        }
        well_known_import::kStringIntoUtf8ArrayShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_a189d(
                c"encodeStringIntoUTF8Array".as_ptr() as *const [i8; 26],
                builtin::WebAssemblyStringIntoUtf8ArrayShared,
                3,
            )
        }
        well_known_import::kStringLength => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"length".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringLength,
                1,
            )
        }
        well_known_import::kStringLengthShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_255e3(
                c"length".as_ptr() as *const [i8; 7],
                builtin::WebAssemblyStringLength,
                1,
            )
        }
        well_known_import::kStringMeasureUtf8 => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_eb256(
                c"measureStringAsUTF8".as_ptr() as *const [i8; 20],
                builtin::WebAssemblyStringMeasureUtf8,
                1,
            )
        }
        well_known_import::kStringMeasureUtf8Shared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_eb256(
                c"measureStringAsUTF8".as_ptr() as *const [i8; 20],
                builtin::WebAssemblyStringMeasureUtf8,
                1,
            )
        }
        well_known_import::kStringSubstring => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_931c4(
                c"substring".as_ptr() as *const [i8; 10],
                builtin::WebAssemblyStringSubstring,
                3,
            )
        }
        well_known_import::kStringSubstringShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_931c4(
                c"substring".as_ptr() as *const [i8; 10],
                builtin::WebAssemblyStringSubstring,
                3,
            )
        }
        well_known_import::kStringTest => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_cdc22(
                c"test".as_ptr() as *const [i8; 5],
                builtin::WebAssemblyStringTest,
                1,
            )
        }
        well_known_import::kStringTestShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_cdc22(
                c"test".as_ptr() as *const [i8; 5],
                builtin::WebAssemblyStringTest,
                1,
            )
        }
        well_known_import::kStringToUtf8Array => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_5a668(
                c"encodeStringToUTF8Array".as_ptr() as *const [i8; 24],
                builtin::WebAssemblyStringToUtf8Array,
                1,
            )
        }
        well_known_import::kStringToUtf8ArrayShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_5a668(
                c"encodeStringToUTF8Array".as_ptr() as *const [i8; 24],
                builtin::WebAssemblyStringToUtf8ArrayShared,
                1,
            )
        }
        well_known_import::kStringToWtf16Array => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_e0a95(
                c"intoCharCodeArray".as_ptr() as *const [i8; 18],
                builtin::WebAssemblyStringToWtf16Array,
                3,
            )
        }
        well_known_import::kStringToWtf16ArrayShared => {
            __Cr_make_tuple_i8_array_ref_Builtin_i32_i8_array_ref_Builtin_ref_i32_ref_1148_e0a95(
                c"intoCharCodeArray".as_ptr() as *const [i8; 18],
                builtin::WebAssemblyStringToWtf16ArrayShared,
                3,
            )
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn CreateFunctionForCompileTimeImport(
    isolate: *mut Isolate,
    wki: WellKnownImport,
) -> DirectHandle_JSFunction {
    let mut parts = NameBuiltinLength(wki);
    let name: *mut *const i8 = get_0_const_i8_ptr_Builtin_i32(&raw mut parts);
    let builtin: *mut Builtin = get_1_const_i8_ptr_Builtin_i32(&raw mut parts);
    let length: *mut i32 = get_2_const_i8_ptr_Builtin_i32(&raw mut parts);
    let factory = Isolate::factory(isolate);
    let context = DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate));
    let map = DirectHandle_Map::new_Map(Isolate::function_without_prototype_map(isolate));
    let name_str = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view::__Cr_new_i8_ptr_1bb49(*name),
    ));
    let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
        factory,
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(name_str),
        *builtin,
        *length,
        kAdapt,
        function_kind::kNormalFunction,
    ));
    SharedFunctionInfo::set_native(info.op_arrow().op_arrow().op_arrow(), true);
    SharedFunctionInfo::set_language_mode(info.op_arrow().op_arrow().op_arrow(), language_mode::kStrict);
    let fun: DirectHandle_JSFunction = {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(
            &raw mut t_1,
            isolate,
            info,
            DirectHandle_Context::new_NativeContext_DirectHandle_NativeContext(context),
        );
        DirectHandle_JSFunction::new_JSFunction(Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(
            &raw mut t_1,
            map,
        )))
    };
    fun
}

impl InstanceBuilder {
    pub unsafe fn SanitizeImports(this: *mut Self) {
        let well_known_imports: *const WellKnownImportsList =
            &raw const (*((*this).module_ as *mut WasmModule)).type_feedback.well_known_imports;
        let magic_string_constants: *const string = CompileTimeImports::constants_module_const(
            NativeModule::compile_imports((*this).native_module_.op_arrow()),
        );
        let has_magic_string_constants = CompileTimeImports::contains(
            NativeModule::compile_imports((*this).native_module_.op_arrow()),
            compile_time_import::kStringConstants,
        );
        let import_table: *const vector_WasmImport = &raw const (*(*this).module_).import_table;
        DirectHandleVector_Object::resize(&raw mut (*this).sanitized_imports_, vector_WasmImport::size(import_table));
        let mut index: u32 = 0;
        while (index as usize) < vector_WasmImport::size(import_table) {
            'next: {
                if !(*DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index as usize))
                    .is_null()
                {
                    break 'next;
                }
                let import: *const WasmImport = vector_WasmImport::op_index(import_table, index as usize);
                if (*import).kind == kExternalGlobal
                    && has_magic_string_constants
                    && (*import).module_name.length() as usize == string::size(magic_string_constants)
                    && equal_0429(
                        string::begin_const(magic_string_constants),
                        string::end_const(magic_string_constants),
                        (*this).wire_bytes_.begin().offset((*import).module_name.offset() as isize),
                    )
                {
                    let shared: SharedFlag = (*vector_WasmGlobal::op_index_const(
                        &raw const (*(*this).module_).globals,
                        (*import).index as usize,
                    ))
                    .type_
                    .base
                    .is_shared();
                    let value = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
                        (*this).isolate_,
                        (*this).wire_bytes_,
                        (*import).field_name,
                        kNoInternalize,
                        shared,
                    );
                    *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index as usize) =
                        DirectHandle_Object::new_String__DirectHandle_String_(value);
                    break 'next;
                }
                if (*import).kind == kExternalFunction || (*import).kind == kExternalExactFunction {
                    let wki: WellKnownImport = (*well_known_imports).get((*import).index as i32);
                    if IsCompileTimeImport(wki) {
                        let fun = CreateFunctionForCompileTimeImport((*this).isolate_, wki);
                        *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index as usize) =
                            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(fun);
                        break 'next;
                    }
                }
                if (*this).ffi_.is_null() {
                    // No point in continuing if we don't have an imports object.
                    ErrorThrower::TypeError(
                        (*this).thrower_,
                        c"Imports argument must be present and must be an object".as_ptr(),
                        rt::va!(),
                    );
                    return;
                }
                let module_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
                    (*this).isolate_,
                    (*this).wire_bytes_,
                    (*import).module_name,
                    kInternalize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                );
                let import_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
                    (*this).isolate_,
                    (*this).wire_bytes_,
                    (*import).field_name,
                    kInternalize,
                    SharedFlag::base_new_bool_ref_758fd(false),
                );
                let result = Self::LookupImport(this, index, module_name, import_name);
                if ErrorThrower::error((*this).thrower_) {
                    return;
                }
                let value: DirectHandle_Object = result.ToHandleChecked();
                *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index as usize) = value;
            }
            index = index.wrapping_add(1);
        }
    }

    pub unsafe fn ProcessImportedFunction(
        this: *mut Self,
        import_index: i32,
        value: DirectHandle_Object,
        preknown_import: WellKnownImport,
    ) -> bool {
        let import: *const WasmImport =
            vector_WasmImport::op_index(&raw const (*(*this).module_).import_table, import_index as usize);
        let func_index = (*import).index;
        let wasm_func: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, func_index as usize);
        let function_is_shared = (*WasmModule::type_((*this).module_, (*wasm_func).sig_index)).is_shared;
        // Function imports must be callable.
        if !IsCallable(value.op_deref()) {
            if !IsWasmSuspendingObject(value.op_deref()) {
                {
                    rt::temp!(t_1, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: function import requires a callable".as_ptr(),
                        rt::va!(string::c_str({
                            Self::ImportName(t_1.p(), this, import_index as u32);
                            t_1.live()
                        })),
                    );
                }
                return false;
            }
        }
        // Store any {WasmExternalFunction} callable in the instance before the call
        // is resolved to preserve its identity. This handles exported functions as
        // well as functions constructed via other means (e.g. WebAssembly.Function).
        if WasmExternalFunction::IsWasmExternalFunction(value.op_deref()) {
            TaggedArrayBase_FixedArray_Object::set(
                WasmTrustedInstanceData::func_refs((*this).trusted_data_.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                func_index,
                Tagged_Object::new_TaggedImpl_1_usize(
                    WasmExternalFunction::func_ref(
                        Cast_c5d4(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .base
                    .base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        let mut callable = Cast_JSReceiver_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
        let sig_index = WasmModule::canonical_sig_id((*this).module_, (*wasm_func).sig_index);
        let expected_sig = TypeCanonicalizer::LookupFunctionSignature(GetTypeCanonicalizer(), sig_index);
        let mut expected_type = CanonicalValueType::Ref(sig_index, function_is_shared, ref_type_kind::kFunction);
        if (*wasm_func).exact {
            expected_type = expected_type.AsExact(kExact);
        }
        let mut resolved = rt::room!(ResolvedWasmImport);
        ResolvedWasmImport::ctor(
            &raw mut resolved,
            (*this).trusted_data_,
            func_index as i32,
            callable,
            expected_type,
            expected_sig,
            preknown_import,
        );
        if ResolvedWasmImport::well_known_status(&raw const resolved) != well_known_import::kGeneric
            && (*v8_flags.p()).trace_wasm_inlining.to_bool()
        {
            PrintF(
                c"[import %d is well-known built-in %s]\n".as_ptr(),
                rt::va!(import_index, WellKnownImportName(ResolvedWasmImport::well_known_status(&raw const resolved))),
            );
        }
        vector_WellKnownImport::__Cr_push_back_WellKnownImport_ref_5d4fd(
            &raw mut (*this).well_known_imports_,
            &mut ResolvedWasmImport::well_known_status(&raw const resolved),
        );
        let kind = ResolvedWasmImport::kind(&raw const resolved);
        callable = ResolvedWasmImport::callable(&raw const resolved);
        let trusted_function_data = ResolvedWasmImport::trusted_function_data(&raw const resolved);
        let mut imported_entry = ImportedFunctionEntry::new((*this).trusted_data_, func_index as i32);
        match kind {
            import_call_kind::kLinkError => {
                {
                    rt::temp!(t_2, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: imported function does not match the expected type".as_ptr(),
                        rt::va!(string::c_str({
                            Self::ImportName(t_2.p(), this, import_index as u32);
                            t_2.live()
                        })),
                    );
                }
                return false;
            }
            import_call_kind::kWasmToWasm => {
                // The imported function is a Wasm function from another instance.
                let function_data = TrustedCast_04f7(trusted_function_data, SourceLocation::CurrentIfDebug());
                // The import reference is the trusted instance data itself.
                let instance_data =
                    WasmExportedFunctionData::instance_data(function_data.op_arrow().op_arrow().op_arrow());
                let _cmp = CmpGEImpl_i32_u32(
                    WasmExportedFunctionData::function_index(function_data.op_arrow().op_arrow().op_arrow()),
                    (*WasmTrustedInstanceData::module(instance_data.op_arrow())).num_imported_functions,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"function_data->function_index() >= instance_data->module()->num_imported_functions"
                );
                let imported_target = WasmTrustedInstanceData::GetCallTarget(
                    instance_data.op_arrow(),
                    WasmExportedFunctionData::function_index(function_data.op_arrow().op_arrow().op_arrow()) as u32,
                );
                ImportedFunctionEntry::SetWasmToWasm(&raw mut imported_entry, instance_data, imported_target);
                return true;
            }
            import_call_kind::kReexportedJSFunction => {
                let function_data = TrustedCast_04f7(trusted_function_data, SourceLocation::CurrentIfDebug());
                let instance_data =
                    WasmExportedFunctionData::instance_data(function_data.op_arrow().op_arrow().op_arrow());
                let imported_func_index =
                    WasmExportedFunctionData::function_index(function_data.op_arrow().op_arrow().op_arrow());
                let _cmp = CmpLTImpl_i32_u32(
                    imported_func_index,
                    (*WasmTrustedInstanceData::module(instance_data.op_arrow())).num_imported_functions,
                );
                rt::check!(_cmp, V8_Fatal, c"imported_func_index < instance_data->module()->num_imported_functions");
                let import_data = TrustedCast_WasmImportData_Object_Tagged(
                    WasmDispatchTableForImports::implicit_arg(
                        WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.op_arrow()).op_arrow(),
                        imported_func_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let mut wrapper_handle = rt::room!(optional_shared_ptr_WasmWrapperHandle);
                WasmDispatchTableForImports::MaybeGetWrapperHandle(
                    &raw mut wrapper_handle,
                    WasmTrustedInstanceData::dispatch_table_for_imports(instance_data.op_arrow()).op_arrow(),
                    imported_func_index,
                );
                let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
                rt::check!(
                    __optional_storage_base_shared_ptr_WasmWrapperHandle::has_value(
                        &raw const wrapper_handle.base.base.base.base.base
                    ),
                    V8_Fatal,
                    c"wrapper_handle.has_value()"
                );
                ImportedFunctionEntry::SetReexportedJSFunction(
                    &raw mut imported_entry,
                    import_data,
                    shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                        optional_shared_ptr_WasmWrapperHandle::__Cr_op_deref_ef360(&raw mut wrapper_handle),
                    ),
                );
                return true;
            }
            import_call_kind::kWasmToJSFastApi => {
                let mut wrapper_handle = WasmImportWrapperCache::CompileWasmJsFastCallWrapper(
                    GetWasmImportWrapperCache(),
                    (*this).isolate_,
                    callable,
                    expected_sig,
                );
                let _wrapper_handle_2 = rt::guard(&raw mut wrapper_handle);
                ImportedFunctionEntry::SetWasmToWrapper(
                    &raw mut imported_entry,
                    (*this).isolate_,
                    callable,
                    shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(
                        &raw mut wrapper_handle,
                    ),
                    kNoSuspend,
                    expected_sig,
                );
                return true;
            }
            import_call_kind::kRuntimeTypeError
            | import_call_kind::kJSFunction
            | import_call_kind::kUseCallBuiltin
            | import_call_kind::kWasmToCapi => {
                // These cases are handled below.
            }
            _ => {}
        }
        if FlagValues::wasm_jitless.to_bool() {
            ImportedFunctionEntry::SetWasmToWrapper(
                &raw mut imported_entry,
                (*this).isolate_,
                callable,
                shared_ptr_WasmWrapperHandle::new(),
                kNoSuspend,
                expected_sig,
            );
            return true;
        }
        let mut expected_arity =
            Signature_CanonicalValueType::parameter_count(expected_sig as *const Signature_CanonicalValueType) as i32;
        if kind == import_call_kind::kJSFunction {
            let function = Cast_JSFunction_d281(callable, SourceLocation::CurrentIfDebug());
            let shared = JSFunction::shared(function.op_arrow().op_arrow().op_arrow());
            expected_arity =
                SharedFunctionInfo::internal_formal_parameter_count_without_receiver(shared.op_arrow()) as i32;
        }
        let cache = GetWasmImportWrapperCache();
        let mut wrapper_handle = WasmImportWrapperCache::Get(
            cache,
            (*this).isolate_,
            &ImportWrapperCacheKey::new(
                kind,
                expected_sig,
                expected_arity,
                ResolvedWasmImport::suspend(&raw const resolved),
            ),
        );
        let _wrapper_handle_3 = rt::guard(&raw mut wrapper_handle);
        ImportedFunctionEntry::SetWasmToWrapper(
            &raw mut imported_entry,
            (*this).isolate_,
            callable,
            shared_ptr_WasmWrapperHandle::__Cr_new_shared_ptr_WasmWrapperHandle_ref_d3a44(&raw mut wrapper_handle),
            ResolvedWasmImport::suspend(&raw const resolved),
            expected_sig,
        );
        true
    }

    pub unsafe fn ProcessImportedTable(
        this: *mut Self,
        import_index: i32,
        table_index: i32,
        value: DirectHandle_Object,
    ) -> bool {
        let table: *const WasmTable =
            vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, table_index as usize);
        if !IsWasmTableObject(value.op_deref()) {
            {
                rt::temp!(t_1, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: table import requires a WebAssembly.Table".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_1.p(), this, import_index as u32);
                        t_1.live()
                    })),
                );
            }
            return false;
        }
        let table_object = Cast_WasmTableObject_f679(value, SourceLocation::CurrentIfDebug());
        let imported_table_size = WasmTableObject::current_length(table_object.op_arrow().op_arrow().op_arrow()) as u32;
        if imported_table_size < (*table).initial_size {
            ErrorThrower::LinkError(
                (*this).thrower_,
                c"table import %d is smaller than initial %u, got %u".as_ptr(),
                rt::va!(import_index, (*table).initial_size, imported_table_size),
            );
            return false;
        }
        if (*table).has_maximum_size {
            let mut max_size = WasmTableObject::maximum_length_u64(table_object.op_arrow().op_arrow().op_arrow());
            if !max_size.__Cr_to_bool_const_8ddb6() {
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"table import %d has no maximum length; required: %lu".as_ptr(),
                    rt::va!(import_index, (*table).maximum_size),
                );
                return false;
            }
            if *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size) > (*table).maximum_size {
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"table import %d has a larger maximum size %lx than the module's declared maximum %lu".as_ptr(),
                    rt::va!(
                        import_index,
                        *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size),
                        (*table).maximum_size
                    ),
                );
                return false;
            }
        }
        if (*table).address_type != WasmTableObject::address_type(table_object.op_arrow().op_arrow().op_arrow()) {
            ErrorThrower::LinkError(
                (*this).thrower_,
                c"cannot import %s table as %s".as_ptr(),
                rt::va!(
                    AddressTypeToStr(WasmTableObject::address_type(table_object.op_arrow().op_arrow().op_arrow())),
                    AddressTypeToStr((*table).address_type)
                ),
            );
            return false;
        }
        let table_type_module: *const WasmModule =
            if WasmTableObject::has_trusted_data(table_object.op_arrow().op_arrow().op_arrow()) {
                WasmTrustedInstanceData::module(
                    WasmTableObject::trusted_data(
                        table_object.op_arrow().op_arrow().op_arrow(),
                        IsolateForSandbox::new_Isolate((*this).isolate_),
                    )
                    .op_arrow(),
                )
            } else {
                std::ptr::null::<WasmModule>()
            };
        // We need to check type equivalence (rather than subtyping) because tables
        // are mutable: we cannot allow the importing module to write supertyped
        // values into a subtyped table.
        if !EquivalentTypes_WasmModule_ptr(
            (*table).type_,
            WasmTableObject::type_(table_object.op_arrow().op_arrow().op_arrow(), table_type_module),
            (*this).module_,
            table_type_module,
        ) {
            {
                rt::temp!(t_2, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: imported table does not match the expected type".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_2.p(), this, import_index as u32);
                        t_2.live()
                    })),
                );
            }
            return false;
        }
        // Note: {trusted_instance_data} is selected by the caller to be the
        // shared or non-shared part, depending on {table.shared}.
        TaggedArrayBase_FixedArray_Object::set(
            WasmTrustedInstanceData::tables((*this).trusted_data_.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_FixedArray_Object,
            table_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(table_object.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        let dispatch_table = WasmTableObject::trusted_dispatch_table(
            table_object.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate((*this).isolate_),
        );
        if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
            (*table).type_,
            kWasmFuncRef.base.to_ValueType(),
            (*this).module_,
        ) {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                dispatch_table.base.base.op_ne_1_usize(
                    Factory::empty_wasm_dispatch_table(Isolate::factory((*this).isolate_)).op_deref().base.base
                ),
                V8_Fatal,
                c"dispatch_table != *isolate_->factory()->empty_wasm_dispatch_table()"
            );
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_db87(
                WasmDispatchTable::table_type(dispatch_table.op_arrow()),
                WasmModule::canonical_type((*this).module_, (*table).type_),
            );
            rt::check!(_cmp, V8_Fatal, c"dispatch_table->table_type() == module_->canonical_type(table.type)");
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpGEImpl_i32_u32(WasmDispatchTable::length(dispatch_table.op_arrow()), (*table).initial_size);
            rt::check!(_cmp, V8_Fatal, c"dispatch_table->length() >= table.initial_size");
        } else {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            let _cmp = CmpEQImpl_803f(
                dispatch_table,
                Factory::empty_wasm_dispatch_table(Isolate::factory((*this).isolate_)).op_deref(),
            );
            rt::check!(_cmp, V8_Fatal, c"dispatch_table == *isolate_->factory()->empty_wasm_dispatch_table()");
        }
        TaggedArrayBase_a8fc::set(
            WasmTrustedInstanceData::dispatch_tables((*this).trusted_data_.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut TaggedArrayBase_a8fc,
            table_index as u32,
            Tagged_Union_Smi_TrustedObject::new_WasmDispatchTable(dispatch_table),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
        if table_index == 0 {
            WasmTrustedInstanceData::set_dispatch_table0(
                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                dispatch_table,
                UPDATE_WRITE_BARRIER,
            );
        }
        true
    }

    pub unsafe fn ProcessImportedWasmGlobalObject(
        this: *mut Self,
        import_index: i32,
        global: *const WasmGlobal,
        global_object: DirectHandle_WasmGlobalObject,
    ) -> bool {
        if (WasmGlobalObject::is_mutable(global_object.op_arrow().op_arrow().op_arrow()) != 0) != (*global).mutability {
            {
                rt::temp!(t_1, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: imported global does not match the expected mutability".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_1.p(), this, import_index as u32);
                        t_1.live()
                    })),
                );
            }
            return false;
        }
        let actual_type = WasmGlobalObject::unsafe_type(global_object.op_arrow().op_arrow().op_arrow());
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(actual_type.base.is_valid(), V8_Fatal, c"actual_type.is_valid()");
        let mut source_module: *const WasmModule = std::ptr::null::<WasmModule>();
        if WasmGlobalObject::has_trusted_data(global_object.op_arrow().op_arrow().op_arrow()) {
            source_module = WasmTrustedInstanceData::module(
                WasmGlobalObject::trusted_data(
                    global_object.op_arrow().op_arrow().op_arrow(),
                    IsolateForSandbox::new_Isolate((*this).isolate_),
                )
                .op_arrow(),
            );
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                !actual_type.base.has_index() || WasmModule::has_type(source_module, actual_type.ref_index()),
                V8_Fatal,
                c"!actual_type.has_index() || source_module->has_type(actual_type.ref_index())"
            );
        } else {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(!actual_type.base.has_index(), V8_Fatal, c"!actual_type.has_index()");
        }
        let valid_type: bool = if (*global).mutability {
            EquivalentTypes_WasmModule_ptr(actual_type, (*global).type_, source_module, (*this).module_)
        } else {
            IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                actual_type,
                (*global).type_,
                source_module,
                (*this).module_,
            )
        };
        if !valid_type {
            {
                rt::temp!(t_2, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: imported global does not match the expected type".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_2.p(), this, import_index as u32);
                        t_2.live()
                    })),
                );
            }
            return false;
        }
        if (*global).mutability {
            TaggedArrayBase_FixedArray_Object::set(
                WasmTrustedInstanceData::imported_mutable_globals_buffers(
                    (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                )
                .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                (*global).mutable_imported_global_index,
                Tagged_Object::new_TaggedImpl_1_usize(
                    WasmGlobalObject::buffer(global_object.op_arrow().op_arrow().op_arrow()).base.base,
                ),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            FixedUInt32Array::set(
                WasmTrustedInstanceData::imported_mutable_globals_offsets(
                    (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                )
                .op_arrow(),
                (*global).mutable_imported_global_index,
                WasmGlobalObject::offset(global_object.op_arrow().op_arrow().op_arrow()) as u32,
            );
            return true;
        }
        let mut value = WasmValue::new();
        match (*global).type_.base.kind() {
            kI32 => {
                rt::large!(t_3, WasmValue);
                WasmValue::ctor_i32(t_3, WasmGlobalObject::GetI32(global_object.op_arrow().op_arrow().op_arrow()));
                value = *t_3;
            }
            kI64 => {
                rt::large!(t_4, WasmValue);
                WasmValue::ctor_isize(t_4, WasmGlobalObject::GetI64(global_object.op_arrow().op_arrow().op_arrow()));
                value = *t_4;
            }
            kF32 => {
                rt::large!(t_5, WasmValue);
                WasmValue::ctor_f32(t_5, WasmGlobalObject::GetF32(global_object.op_arrow().op_arrow().op_arrow()));
                value = *t_5;
            }
            kF64 => {
                rt::large!(t_6, WasmValue);
                WasmValue::ctor_f64(t_6, WasmGlobalObject::GetF64(global_object.op_arrow().op_arrow().op_arrow()));
                value = *t_6;
            }
            kS128 => {
                value = WasmValue::new_u8_ptr(
                    WasmGlobalObject::GetS128RawBytes(global_object.op_arrow().op_arrow().op_arrow()),
                    kWasmS128.to_CanonicalValueType(),
                );
            }
            kRef | kRefNull => {
                rt::large!(t_7, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_7,
                    WasmGlobalObject::GetRef(global_object.op_arrow().op_arrow().op_arrow()),
                    WasmModule::canonical_type((*this).module_, (*global).type_),
                );
                value = *t_7;
            }
            kVoid | kTop | kBottom | kI8 | kI16 | kF16 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        Self::WriteGlobalValue(this, global, &raw const value);
        true
    }

    pub unsafe fn ProcessImportedGlobal(
        this: *mut Self,
        import_index: i32,
        global_index: i32,
        value: DirectHandle_Object,
    ) -> bool {
        // Immutable global imports are converted to numbers and written into
        // the {untagged_globals_} array buffer.
        //
        // Mutable global imports instead have their backing array buffers
        // referenced by this instance, and store the address of the imported
        // global in the {imported_mutable_globals_} array.
        let global: *const WasmGlobal =
            vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, global_index as usize);
        // SIMD proposal allows modules to define an imported v128 global, and only
        // supports importing a WebAssembly.Global object for this global, but also
        // defines constructing a WebAssembly.Global of v128 to be a TypeError.
        // We *should* never hit this case in the JS API, but the module should should
        // be allowed to declare such a global (no validation error).
        if kWasmS128.op_eq((*global).type_) && !IsWasmGlobalObject(value.op_deref()) {
            {
                rt::temp!(t_1, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: global import of type v128 must be a WebAssembly.Global".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_1.p(), this, import_index as u32);
                        t_1.live()
                    })),
                );
            }
            return false;
        }
        if IsWasmGlobalObject(value.op_deref()) {
            let global_object = Cast_WasmGlobalObject_256b(value, SourceLocation::CurrentIfDebug());
            return Self::ProcessImportedWasmGlobalObject(this, import_index, global, global_object);
        }
        if (*global).mutability {
            {
                rt::temp!(t_2, string);
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"%s: imported mutable global must be a WebAssembly.Global object".as_ptr(),
                    rt::va!(string::c_str({
                        Self::ImportName(t_2.p(), this, import_index as u32);
                        t_2.live()
                    })),
                );
            }
            return false;
        }
        if (*global).type_.base.is_ref() {
            let mut error_message = std::ptr::null::<i8>();
            let mut wasm_value = DirectHandle_Object::new();
            if !JSToWasmObject_WasmModule_ptr(
                (*this).isolate_,
                (*this).module_,
                value,
                (*global).type_,
                &raw mut error_message,
            )
            .ToHandle_Object(&raw mut wasm_value)
            {
                {
                    rt::temp!(t_3, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: %s".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::ImportName(t_3.p(), this, import_index as u32);
                                t_3.live()
                            }),
                            error_message
                        ),
                    );
                }
                return false;
            }
            {
                rt::large!(t_4, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_4,
                    wasm_value,
                    WasmModule::canonical_type((*this).module_, (*global).type_),
                );
                Self::WriteGlobalValue(this, global, t_4);
            }
            return true;
        }
        if IsNumber(value.op_deref()) && !kWasmI64.op_eq((*global).type_) {
            let number_value = Object::NumberValue_Tagged_Object(value.op_deref());
            // The Wasm-BigInt proposal currently says that i64 globals may
            // only be initialized with BigInts. See:
            // https://github.com/WebAssembly/JS-BigInt-integration/issues/12
            rt::large!(wasm_value, WasmValue);
            if kWasmI32.op_eq((*global).type_) {
                WasmValue::ctor_i32(wasm_value, DoubleToInt32(number_value));
            } else if kWasmF32.op_eq((*global).type_) {
                WasmValue::ctor_f32(wasm_value, DoubleToFloat32(number_value));
            } else {
                WasmValue::ctor_f64(wasm_value, number_value);
            }
            Self::WriteGlobalValue(this, global, wasm_value);
            return true;
        }
        if kWasmI64.op_eq((*global).type_) && IsBigInt(value.op_deref()) {
            {
                rt::large!(t_5, WasmValue);
                WasmValue::ctor_isize(
                    t_5,
                    BigInt::AsInt64(
                        Cast_BigInt_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        std::ptr::null_mut::<bool>(),
                    ),
                );
                Self::WriteGlobalValue(this, global, t_5);
            }
            return true;
        }
        {
            rt::temp!(t_6, string);
            ErrorThrower::LinkError(
                (*this).thrower_,
                c"%s: global import must be a number, valid Wasm reference, or WebAssembly.Global object".as_ptr(),
                rt::va!(string::c_str({
                    Self::ImportName(t_6.p(), this, import_index as u32);
                    t_6.live()
                })),
            );
        }
        false
    }

    // Process the imports, including functions, tables, and globals, in
    // order, loading them from the {ffi_} object. Returns true on success.
    pub unsafe fn ProcessImports(this: *mut Self) -> bool {
        let preknown_imports: *const WellKnownImportsList =
            &raw const (*((*this).module_ as *mut WasmModule)).type_feedback.well_known_imports;
        let num_imports = vector_WasmImport::size(&raw const (*(*this).module_).import_table) as i32;
        for index in 0..num_imports {
            let import: *const WasmImport =
                vector_WasmImport::op_index(&raw const (*(*this).module_).import_table, index as usize);
            let value = *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index as usize);
            match (*import).kind {
                kExternalFunction | kExternalExactFunction => {
                    let func_index = (*import).index;
                    if !Self::ProcessImportedFunction(this, index, value, (*preknown_imports).get(func_index as i32)) {
                        return false;
                    }
                }
                kExternalTable => {
                    let table_index = (*import).index;
                    if !Self::ProcessImportedTable(this, index, table_index as i32, value) {
                        return false;
                    }
                }
                kExternalMemory => {
                    // Imported memories are already handled earlier via
                    // {ProcessImportedMemories}.
                }
                kExternalGlobal => {
                    if !Self::ProcessImportedGlobal(this, index, (*import).index as i32, value) {
                        return false;
                    }
                }
                kExternalTag => {
                    // TODO(14616): Implement shared tags.
                    if !IsWasmTagObject(value.op_deref()) {
                        {
                            rt::temp!(t_1, string);
                            ErrorThrower::LinkError(
                                (*this).thrower_,
                                c"%s: tag import requires a WebAssembly.Tag".as_ptr(),
                                rt::va!(string::c_str({
                                    Self::ImportName(t_1.p(), this, index as u32);
                                    t_1.live()
                                })),
                            );
                        }
                        return false;
                    }
                    let imported_tag = Cast_WasmTagObject_5810(value, SourceLocation::CurrentIfDebug());
                    if !WasmTagObject::MatchesSignature(
                        imported_tag.op_arrow().op_arrow().op_arrow(),
                        WasmModule::canonical_sig_id(
                            (*this).module_,
                            (*vector_WasmTag::op_index_const(
                                &raw const (*(*this).module_).tags,
                                (*import).index as usize,
                            ))
                            .sig_index,
                        ),
                    ) {
                        {
                            rt::temp!(t_2, string);
                            ErrorThrower::LinkError(
                                (*this).thrower_,
                                c"%s: imported tag does not match the expected type".as_ptr(),
                                rt::va!(string::c_str({
                                    Self::ImportName(t_2.p(), this, index as u32);
                                    t_2.live()
                                })),
                            );
                        }
                        return false;
                    }
                    let tag = Tagged_Object::new_TaggedImpl_1_usize(
                        WasmTagObject::tag(imported_tag.op_arrow().op_arrow().op_arrow()).base,
                    );
                    TaggedArrayBase_bb52::set(
                        WasmTrustedInstanceData::tags_table((*this).trusted_data_.op_arrow().op_arrow().op_arrow())
                            .op_arrow() as *mut TaggedArrayBase_bb52,
                        (*import).index,
                        tag,
                        TaggedArrayBase_bb52::kDefaultMode,
                    );
                    *DirectHandleVector_WasmTagObject::op_index(
                        &raw mut (*this).tags_wrappers_,
                        (*import).index as usize,
                    ) = imported_tag;
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        if !vector_WellKnownImport::empty(&raw const (*this).well_known_imports_) {
            NativeModule::UpdateWellKnownImports(
                (*this).native_module_.op_arrow(),
                base_VectorOf_vector_WellKnownImport_ref_vector_WellKnownImport_ref_256_490ec(
                    &raw mut (*this).well_known_imports_,
                ),
            );
        }
        true
    }

    pub unsafe fn ProcessImportedMemories(this: *mut Self, imported_memory_objects: DirectHandle_FixedArray) -> bool {
        let num_imports = vector_WasmImport::size(&raw const (*(*this).module_).import_table) as i32;
        for import_index in 0..num_imports {
            let import: *const WasmImport =
                vector_WasmImport::op_index(&raw const (*(*this).module_).import_table, import_index as usize);
            if (*import).kind != kExternalMemory {
                continue;
            }
            let value =
                *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, import_index as usize);
            if !IsWasmMemoryObject(value.op_deref()) {
                {
                    rt::temp!(t_1, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: memory import must be a WebAssembly.Memory object".as_ptr(),
                        rt::va!(string::c_str({
                            Self::ImportName(t_1.p(), this, import_index as u32);
                            t_1.live()
                        })),
                    );
                }
                return false;
            }
            let memory_index = (*import).index;
            let memory_object = Cast_WasmMemoryObject_a17e(value, SourceLocation::CurrentIfDebug());
            let mut backing_store = WasmMemoryObject::backing_store(memory_object.op_arrow().op_arrow().op_arrow());
            let _backing_store = rt::guard(&raw mut backing_store);
            let imported_cur_pages = (BackingStore::byte_length(
                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store),
                memory_order_relaxed,
            ) / kWasmPageSize) as u32;
            let memory =
                vector_WasmMemory::op_index_const(&raw const (*(*this).module_).memories, memory_index as usize);
            if (*memory).address_type != WasmMemoryObject::address_type(memory_object.op_arrow().op_arrow().op_arrow())
            {
                ErrorThrower::LinkError(
                    (*this).thrower_,
                    c"cannot import %s memory as %s".as_ptr(),
                    rt::va!(
                        AddressTypeToStr(WasmMemoryObject::address_type(
                            memory_object.op_arrow().op_arrow().op_arrow()
                        )),
                        AddressTypeToStr((*memory).address_type)
                    ),
                );
                return false;
            }
            if imported_cur_pages < (*memory).initial_pages {
                {
                    rt::temp!(t_2, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: memory import has %u pages which is smaller than the declared initial of %u".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::ImportName(t_2.p(), this, import_index as u32);
                                t_2.live()
                            }),
                            imported_cur_pages,
                            (*memory).initial_pages
                        ),
                    );
                }
                return false;
            }
            let imported_maximum_pages =
                WasmMemoryObject::maximum_pages(memory_object.op_arrow().op_arrow().op_arrow());
            if (*memory).has_maximum_pages {
                if imported_maximum_pages < 0 {
                    {
                        rt::temp!(t_3, string);
                        ErrorThrower::LinkError(
                            (*this).thrower_,
                            c"%s: memory import has no maximum limit, expected at most %u".as_ptr(),
                            rt::va!(
                                string::c_str({
                                    Self::ImportName(t_3.p(), this, import_index as u32);
                                    t_3.live()
                                }),
                                imported_maximum_pages
                            ),
                        );
                    }
                    return false;
                }
                if imported_maximum_pages as usize > (*memory).maximum_pages {
                    {
                        rt::temp!(t_4, string);
                        ErrorThrower::LinkError(
                            (*this).thrower_,
                            c"%s: memory import has a larger maximum size %u than the module's declared maximum %lu"
                                .as_ptr(),
                            rt::va!(
                                string::c_str({
                                    Self::ImportName(t_4.p(), this, import_index as u32);
                                    t_4.live()
                                }),
                                imported_maximum_pages,
                                (*memory).maximum_pages
                            ),
                        );
                    }
                    return false;
                }
            }
            let p_5 = &raw const (*memory).is_shared;
            let a_6 = BackingStore::is_shared(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store));
            if !op_eq_SharedFlag_ref(*p_5, a_6) {
                {
                    rt::temp!(t_7, string);
                    ErrorThrower::LinkError(
                        (*this).thrower_,
                        c"%s: mismatch in shared state of memory, declared = %d, imported = %d".as_ptr(),
                        rt::va!(
                            string::c_str({
                                Self::ImportName(t_7.p(), this, import_index as u32);
                                t_7.live()
                            }),
                            *SharedFlag::value_const(&raw const (*memory).is_shared) as i32,
                            *SharedFlag::base_value_6fe38(&mut BackingStore::is_shared(
                                CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut backing_store)
                            )) as i32
                        ),
                    );
                }
                return false;
            }
            TaggedArrayBase_FixedArray_Object::set(
                imported_memory_objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                memory_index,
                Tagged_Object::new_TaggedImpl_1_usize(memory_object.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        true
    }

    pub unsafe fn GetRawUntaggedGlobalPtr_u8(this: *mut Self, global: *const WasmGlobal) -> *mut u8 {
        HeapObject::address(&raw const (*(*this).untagged_globals_.op_arrow().op_arrow().op_arrow()).base.base.base)
            .wrapping_add(
                PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(*(*global).index_in_buffer() as i32) as usize
            ) as *mut u8
    }

    // Process initialization of globals.
    pub unsafe fn InitGlobals(this: *mut Self) {
        let range_1: *const vector_WasmGlobal = &raw const (*(*this).module_).globals;
        for global in rt::each(vector_WasmGlobal::begin_const(range_1).__i_, vector_WasmGlobal::end_const(range_1).__i_)
        {
            if !(*global).init.is_set() {
                continue;
            }
            let result = EvaluateConstantExpression(
                &raw mut (*this).init_expr_zone_,
                (*global).init,
                (*global).type_,
                (*this).module_,
                (*this).isolate_,
                (*this).trusted_data_,
            );
            if MaybeMarkError(result, (*this).thrower_) {
                return;
            }
            if (*global).type_.base.is_ref() {
                TaggedArrayBase_FixedArray_Object::set(
                    (*this).tagged_globals_.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    *(*global).index_in_buffer(),
                    WasmValue::to_ref(&to_value(result)).op_deref(),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                WasmValue::CopyTo(&to_value(result), Self::GetRawUntaggedGlobalPtr_u8(this, global));
            }
        }
    }

    // Allocate memory for a module instance as a new JSArrayBuffer.
    pub unsafe fn AllocateMemory(this: *mut Self, memory_index: u32) -> MaybeDirectHandle_WasmMemoryObject {
        let memory: *const WasmMemory =
            vector_WasmMemory::op_index_const(&raw const (*(*this).module_).memories, memory_index as usize);
        let initial_pages = (*memory).initial_pages as i32;
        let maximum_pages: i32 =
            if (*memory).has_maximum_pages { (*memory).maximum_pages as i32 } else { WasmMemoryObject::kNoMaximum };
        let maybe_memory_object = WasmMemoryObject::New(
            (*this).isolate_,
            initial_pages,
            maximum_pages,
            (*memory).is_shared,
            (*memory).address_type,
            MaybeDirectHandle_Map::new(),
        );
        if maybe_memory_object.is_null() {
            ErrorThrower::RangeError(
                (*this).thrower_,
                c"Out of memory: Cannot allocate Wasm memory for new instance".as_ptr(),
                rt::va!(),
            );
            return MaybeDirectHandle_WasmMemoryObject::new();
        }
        maybe_memory_object
    }

    // Process the exports, creating wrappers for functions, tables, memories,
    // globals, and exceptions.
    pub unsafe fn ProcessExports(this: *mut Self) {
        let mut imported_globals = unordered_map_i32_Handle_Object::new();
        let _imported_globals = rt::guard(&raw mut imported_globals);
        // If an imported WebAssembly global gets exported, the export has to be
        // identical to to import. Therefore we cache all re-exported globals
        // in a map here.
        // Note: re-exported functions must also preserve their identity; they
        // have already been cached in the instance by {ProcessImportedFunction}.
        let mut index: usize = 0;
        let end = vector_WasmImport::size(&raw const (*(*this).module_).import_table);
        while index < end {
            let import: *const WasmImport =
                vector_WasmImport::op_index(&raw const (*(*this).module_).import_table, index);
            if (*import).kind == kExternalGlobal
                && (*vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, (*import).index as usize))
                    .exported
            {
                let mut value = *DirectHandleVector_Object::op_index(&raw mut (*this).sanitized_imports_, index);
                if IsWasmGlobalObject(value.op_deref()) {
                    *unordered_map_i32_Handle_Object::op_index(
                        &raw mut imported_globals,
                        &mut ((*import).index as i32),
                    ) = indirect_handle_Object_Isolate_ptr(value, (*this).isolate_);
                }
            }
            index = index.wrapping_add(1);
        }
        let exports_object =
            DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory((*this).isolate_)));
        WasmInstanceObject::set_exports_object(
            WasmTrustedInstanceData::instance_object((*this).trusted_data_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            exports_object.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        JSObject::NormalizeProperties(
            (*this).isolate_,
            exports_object,
            KEEP_INOBJECT_PROPERTIES,
            vector_WasmExport::size(&raw const (*(*this).module_).export_table) as i32,
            c"WasmExportsObject".as_ptr(),
        );
        let mut desc = PropertyDescriptor::new();
        PropertyDescriptor::set_writable(&raw mut desc, false);
        PropertyDescriptor::set_enumerable(&raw mut desc, true);
        PropertyDescriptor::set_configurable(&raw mut desc, false);
        let details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
            property_kind::kData,
            PropertyDescriptor::ToAttributes(&raw mut desc),
            property_constness::kMutable,
            0,
        );
        // Process each export in the export table.
        let range_1: *const vector_WasmExport = &raw const (*(*this).module_).export_table;
        for exp in rt::each(vector_WasmExport::begin_const(range_1).__i_, vector_WasmExport::end_const(range_1).__i_) {
            let name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
                (*this).isolate_,
                (*this).wire_bytes_,
                (*exp).name,
                kInternalize,
                SharedFlag::base_new_bool_ref_758fd(false),
            );
            let mut value = DirectHandle_JSAny::new();
            match (*exp).kind {
                kExternalFunction => {
                    // Wrap and export the code as a JSFunction.
                    let func_ref = WasmTrustedInstanceData::GetOrCreateFuncRef(
                        (*this).isolate_,
                        (*this).trusted_data_,
                        (*exp).index as i32,
                        kPrecreateExternal,
                    );
                    let internal_function = DirectHandle_WasmInternalFunction::new(
                        WasmFuncRef::internal(
                            func_ref.op_arrow().op_arrow().op_arrow(),
                            IsolateForSandbox::new_Isolate((*this).isolate_),
                        ),
                        (*this).isolate_,
                    );
                    let wasm_external_function = WasmInternalFunction::GetOrCreateExternal(internal_function);
                    value = DirectHandle_JSAny::new_JSFunction_DirectHandle_JSFunction(wasm_external_function);
                }
                kExternalTable => {
                    value = direct_handle_JSAny(
                        Cast_JSAny_Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                WasmTrustedInstanceData::tables((*this).trusted_data_.op_arrow().op_arrow().op_arrow())
                                    .op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                (*exp).index,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    );
                }
                kExternalMemory => {
                    // Export the memory as a WebAssembly.Memory object. A WasmMemoryObject
                    // should already be available if the module has memory, since we always
                    // create or import it when building an WasmInstanceObject.
                    value = DirectHandle_JSAny::new_WasmMemoryObject(direct_handle_WasmMemoryObject(
                        WasmTrustedInstanceData::memory_object(
                            (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                            (*exp).index as i32,
                        ),
                        (*this).isolate_,
                    ));
                }
                kExternalGlobal => 'switch: {
                    let global: *const WasmGlobal =
                        vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, (*exp).index as usize);
                    if (*global).imported {
                        let cached_global =
                            unordered_map_i32_Handle_Object::find(&raw mut imported_globals, &((*exp).index as i32));
                        if !op_eq___hash_map_iterator_78b7_ref(
                            cached_global,
                            unordered_map_i32_Handle_Object::end(&raw mut imported_globals),
                        ) {
                            value = DirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_Handle(
                                (*cached_global.op_arrow()).second,
                                SourceLocation::CurrentIfDebug(),
                            ));
                            break 'switch;
                        }
                    }
                    let mut buffer = Tagged_Union_ByteArray_FixedArray::new();
                    let mut offset: u32 = 0;
                    if (*global).mutability && (*global).imported {
                        buffer = Cast_45a6(
                            TaggedArrayBase_FixedArray_Object::get(
                                WasmTrustedInstanceData::imported_mutable_globals_buffers(
                                    (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                                )
                                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                (*global).mutable_imported_global_index,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        );
                        offset = FixedUInt32Array::get(
                            WasmTrustedInstanceData::imported_mutable_globals_offsets(
                                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                            )
                            .op_arrow(),
                            (*global).mutable_imported_global_index,
                        );
                    } else if (*global).type_.base.is_ref() {
                        Tagged_Union_ByteArray_FixedArray::op_assign_FixedArray(
                            &raw mut buffer,
                            WasmTrustedInstanceData::tagged_globals_buffer(
                                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                            ),
                        );
                        offset =
                            TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(*(*global).index_in_buffer() as i32)
                                as u32;
                    } else {
                        Tagged_Union_ByteArray_FixedArray::op_assign_ByteArray(
                            &raw mut buffer,
                            WasmTrustedInstanceData::untagged_globals_buffer(
                                (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                            ),
                        );
                        offset = PrimitiveArrayBase_ByteArray_u8::OffsetOfElementAt(*(*global).index_in_buffer() as i32)
                            as u32;
                    }
                    // Note: For mutable imported globals we store the offset adjusted for
                    // `kHeapObjectTag` (so it's an offset from the tagged address). This
                    // avoids having to subtract that on every access, making generated code
                    // smaller.
                    offset = offset.wrapping_sub(kHeapObjectTag as u32);
                    // Since the global's buffer is always provided, allocation should never
                    // fail.
                    value = DirectHandle_JSAny::new_WasmGlobalObject(
                        WasmGlobalObject::New(
                            (*this).isolate_,
                            (*this).trusted_data_,
                            MaybeDirectHandle_Union_ByteArray_FixedArray::new_Union_ByteArray_FixedArray(
                                direct_handle_Union_ByteArray_FixedArray(buffer, (*this).isolate_),
                            ),
                            (*global).type_,
                            offset as i32,
                            (*global).mutability,
                            MaybeDirectHandle_Map::new(),
                        )
                        .ToHandleChecked(),
                    );
                }
                kExternalTag => {
                    let tag: *const WasmTag =
                        vector_WasmTag::op_index_const(&raw const (*(*this).module_).tags, (*exp).index as usize);
                    let mut wrapper = *DirectHandleVector_WasmTagObject::op_index(
                        &raw mut (*this).tags_wrappers_,
                        (*exp).index as usize,
                    );
                    if wrapper.is_null() {
                        let tag_object = DirectHandle_HeapObject::new_Tagged_HeapObject_Isolate_ptr(
                            Cast_HeapObject_Object_Tagged(
                                TaggedArrayBase_bb52::get(
                                    WasmTrustedInstanceData::tags_table(
                                        (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                                    )
                                    .op_arrow() as *const TaggedArrayBase_bb52,
                                    (*exp).index,
                                ),
                                SourceLocation::CurrentIfDebug(),
                            ),
                            (*this).isolate_,
                        );
                        let sig_index = WasmModule::canonical_sig_id((*this).module_, (*tag).sig_index);
                        // TODO(42204563): Support shared tags.
                        wrapper = WasmTagObject::New(
                            (*this).isolate_,
                            (*tag).sig,
                            sig_index,
                            tag_object,
                            (*this).trusted_data_,
                            MaybeDirectHandle_Map::new(),
                        );
                        *DirectHandleVector_WasmTagObject::op_index(
                            &raw mut (*this).tags_wrappers_,
                            (*exp).index as usize,
                        ) = wrapper;
                    }
                    value = DirectHandle_JSAny::new_WasmTagObject(wrapper);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            let mut index: u32 = 0;
            if String_::AsArrayIndex(name.op_arrow().op_arrow().op_arrow(), &raw mut index) {
                // Add a data element.
                JSObject::AddDataElement(
                    (*this).isolate_,
                    exports_object,
                    index,
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
                    details.attributes(),
                );
            } else {
                // Add a property to the dictionary.
                JSObject::SetNormalizedProperty(
                    exports_object,
                    DirectHandle_Name::new_String__DirectHandle_String_(name),
                    DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
                    details,
                )
                .Check();
            }
        }
        // Switch back to fast properties if possible.
        JSObject::MigrateSlowToFast(exports_object, 0, c"WasmExportsObjectFinished".as_ptr());
        rt::check!(
            JSReceiver::SetIntegrityLevel(
                (*this).isolate_,
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(exports_object),
                FROZEN,
                kDontThrow
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"JSReceiver::SetIntegrityLevel(isolate_, exports_object, FROZEN, kDontThrow) .FromMaybe(false)"
        );
    }
}

#[inline(always)]
pub unsafe fn SetFunctionTablePlaceholder(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    table_object: DirectHandle_WasmTableObject,
    dispatch_table: DirectHandle_WasmDispatchTable,
    entry_index: u32,
    func_index: u32,
) {
    let mut func_ref = Tagged_WasmFuncRef::new();
    if WasmTrustedInstanceData::try_get_func_ref(
        trusted_instance_data.op_arrow().op_arrow().op_arrow(),
        func_index as i32,
        &raw mut func_ref,
    ) {
        // Imported functions from another instance have a pre-populated `func_ref`
        // whose canonical signature may be a proper subtype of this module's import
        // signature. Populate both the table entry and the dispatch table from
        // `func_ref` so they stay consistent and preserve the original signature.
        WasmTableObject::SetFunctionTableEntry(
            isolate,
            table_object,
            dispatch_table,
            entry_index as i32,
            DirectHandle_Object::new_WasmFuncRef(direct_handle_WasmFuncRef_Tagged_WasmFuncRef(func_ref, isolate)),
        );
        return;
    }
    let module = WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow());
    let function = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
    WasmTableObject::SetFunctionTablePlaceholder(
        isolate,
        table_object,
        entry_index as i32,
        trusted_instance_data,
        func_index as i32,
    );
    WasmTableObject::UpdateDispatchTable_WasmFunction_ptr(
        isolate,
        dispatch_table,
        entry_index as i32,
        function,
        trusted_instance_data,
    );
}

#[inline(always)]
pub unsafe fn SetFunctionTableNullEntry(
    isolate: *mut Isolate,
    table_object: DirectHandle_WasmTableObject,
    dispatch_table: DirectHandle_WasmDispatchTable,
    entry_index: u32,
) {
    TaggedArrayBase_FixedArray_Object::set(
        WasmTableObject::entries(table_object.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *mut TaggedArrayBase_FixedArray_Object,
        entry_index,
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).wasm_null().base.base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    WasmDispatchTable::Clear(
        dispatch_table.op_arrow().op_arrow().op_arrow(),
        entry_index as i32,
        WasmDispatchTable::kExistingEntry,
    );
}

impl InstanceBuilder {
    pub unsafe fn SetTableInitialValues(this: *mut Self) {
        let mut table_index: i32 = 0;
        while table_index < vector_WasmTable::size(&raw const (*(*this).module_).tables) as i32 {
            'next: {
                let table: *const WasmTable =
                    vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, table_index as usize);
                if !(*table).initial_value.is_set() {
                    break 'next;
                }
                let table_object = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
                    Cast_WasmTableObject_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            WasmTrustedInstanceData::tables((*this).trusted_data_.op_arrow().op_arrow().op_arrow())
                                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            table_index as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                let is_function_table = IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    (*table).type_,
                    kWasmFuncRef.base.to_ValueType(),
                    (*this).module_,
                );
                let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
                    WasmTrustedInstanceData::dispatch_table(
                        (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                        table_index as u32,
                    ),
                    (*this).isolate_,
                );
                if is_function_table && (*table).initial_value.kind() == constant_expression_kind::kRefFunc {
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        SetFunctionTablePlaceholder(
                            (*this).isolate_,
                            (*this).trusted_data_,
                            table_object,
                            dispatch_table,
                            entry_index,
                            (*table).initial_value.index(),
                        );
                        entry_index = entry_index.wrapping_add(1);
                    }
                } else if is_function_table && (*table).initial_value.kind() == constant_expression_kind::kRefNull {
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        SetFunctionTableNullEntry((*this).isolate_, table_object, dispatch_table, entry_index);
                        entry_index = entry_index.wrapping_add(1);
                    }
                } else {
                    let result = EvaluateConstantExpression(
                        &raw mut (*this).init_expr_zone_,
                        (*table).initial_value,
                        (*table).type_,
                        (*this).module_,
                        (*this).isolate_,
                        (*this).trusted_data_,
                    );
                    if MaybeMarkError(result, (*this).thrower_) {
                        return;
                    }
                    let mut entry_index: u32 = 0;
                    while entry_index < (*table).initial_size {
                        WasmTableObject::Set(
                            (*this).isolate_,
                            table_object,
                            dispatch_table,
                            entry_index,
                            WasmValue::to_ref(&to_value(result)),
                        );
                        entry_index = entry_index.wrapping_add(1);
                    }
                }
            }
            table_index = table_index.wrapping_add(1);
        }
    }
}

pub type FunctionComputationMode = u32;
pub const kLazyFunctionsAndNull: FunctionComputationMode = 0;
pub const kStrictFunctionsAndNull: FunctionComputationMode = 1;

// If {function_mode == kLazyFunctionsAndNull}, may return a function index
// instead of computing a function object, and {WasmValue(-1)} instead of null.
// Assumes the underlying module is verified.
// Resets {zone}, so make sure it contains no useful data.
pub unsafe fn ConsumeElementSegmentEntry(
    zone: *mut Zone,
    mut isolate: *mut Isolate,
    mut trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    segment: *const WasmElemSegment,
    decoder: *mut Decoder,
    function_mode: FunctionComputationMode,
) -> variant_WasmValue_MessageTemplate {
    let module = WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow());
    if (*segment).element_type as i32 == WasmElemSegment::kFunctionIndexElements as i32 {
        let function_index = Decoder::consume_u32v(decoder, c"var_uint32".as_ptr());
        return {
            rt::large!(t_1, WasmValue);
            if function_mode as i32 == kStrictFunctionsAndNull as i32 {
                EvaluateConstantExpression(
                    zone,
                    ConstantExpression::RefFunc(function_index),
                    (*segment).type_,
                    module,
                    isolate,
                    trusted_instance_data,
                )
            } else {
                WasmValue::ctor_u32(t_1, function_index);
                variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_1)
            }
        };
    }
    match *Decoder::pc(decoder) as WasmOpcode {
        kExprRefFunc => {
            let mut parts =
                Decoder::read_u32v_FullValidationTag(decoder, Decoder::pc(decoder).add(1), c"ref.func".as_ptr());
            let function_index: *mut u32 = get_0_u32_u32(&raw mut parts);
            let length: *mut u32 = get_1_u32_u32(&raw mut parts);
            if Decoder::lookahead(decoder, 1u32.wrapping_add(*length) as i32, kExprEnd as u8) {
                Decoder::consume_bytes(decoder, (*length).wrapping_add(2), c"skip".as_ptr());
                return {
                    rt::large!(t_2, WasmValue);
                    if function_mode as i32 == kStrictFunctionsAndNull as i32 {
                        EvaluateConstantExpression(
                            zone,
                            ConstantExpression::RefFunc(*function_index),
                            (*segment).type_,
                            module,
                            isolate,
                            trusted_instance_data,
                        )
                    } else {
                        WasmValue::ctor_u32(t_2, *function_index);
                        variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_2)
                    }
                };
            }
        }
        kExprRefNull => {
            let mut detected = WasmDetectedFeatures::new();
            let mut parts_2 = read_heap_type_FullValidationTag(
                decoder,
                Decoder::pc(decoder).add(1),
                WasmEnabledFeatures::All(),
                &raw mut detected,
            );
            let heap_type: *mut HeapType = get_0_HeapType_u32(&raw mut parts_2);
            let length: *mut u32 = get_1_HeapType_u32(&raw mut parts_2);
            Populate(heap_type, module);
            if Decoder::lookahead(decoder, 1u32.wrapping_add(*length) as i32, kExprEnd as u8) {
                Decoder::consume_bytes(decoder, (*length).wrapping_add(2), c"skip".as_ptr());
                return {
                    rt::large!(t_3, WasmValue);
                    if function_mode as i32 == kStrictFunctionsAndNull as i32 {
                        EvaluateConstantExpression(
                            zone,
                            ConstantExpression::RefNull(*heap_type),
                            (*segment).type_,
                            module,
                            isolate,
                            trusted_instance_data,
                        )
                    } else {
                        WasmValue::ctor_i32(t_3, -1);
                        variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_3)
                    }
                };
            }
        }
        _ => {}
    }
    let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
    FixedSizeSignature_ValueType::Returns_ValueType(&raw mut sig, (*segment).type_);
    // TODO(14616): Consider shared element segments.
    let body = FunctionBody::new(
        &raw mut sig as *const FunctionSig,
        Decoder::pc_offset(decoder),
        Decoder::pc(decoder),
        Decoder::end(decoder),
    );
    let mut detected = WasmDetectedFeatures::new();
    let mut result = variant_WasmValue_MessageTemplate::new_WasmValue_0();
    {
        // We need a scope for the decoder because its destructor resets some Zone
        // elements, which has to be done before we reset the Zone afterwards.
        // We use FullValidationTag so we do not have to create another template
        // instance of WasmFullDecoder, which would cost us >50Kb binary code
        // size.
        rt::large!(full_decoder, WasmFullDecoder_a2bc);
        WasmFullDecoder_a2bc::ctor_5f61(
            full_decoder,
            zone,
            WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow()),
            WasmEnabledFeatures::All(),
            &raw mut detected,
            &raw const body,
            &mut WasmTrustedInstanceData::module(trusted_instance_data.op_arrow().op_arrow().op_arrow()),
            &raw mut isolate,
            &raw mut trusted_instance_data,
        );
        let _full_decoder = rt::guard(full_decoder);
        WasmFullDecoder_a2bc::DecodeFunctionBody(full_decoder);
        Decoder::consume_bytes(
            decoder,
            rt::ptr_diff(Decoder::pc(full_decoder as *const Decoder), Decoder::pc(decoder)) as u32,
            c"skip".as_ptr(),
        );
        {
            let mut t_4 = rt::room!(WasmValue);
            result = if ConstantExpressionInterface::has_error(WasmFullDecoder_a2bc::interface(full_decoder)) {
                variant_WasmValue_MessageTemplate::new_MessageTemplate_c7e9(ConstantExpressionInterface::error(
                    WasmFullDecoder_a2bc::interface(full_decoder),
                ))
            } else {
                t_4 = ConstantExpressionInterface::computed_value(WasmFullDecoder_a2bc::interface(full_decoder));
                variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(&raw mut t_4)
            };
        }
    }
    Zone::Reset(zone);
    result
}

pub unsafe fn InitializeElementSegment(
    isolate: *mut Isolate,
    trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
    segment_index: u32,
    precreate_external_functions: PrecreateExternal,
) -> optional_MessageTemplate {
    if !IsUndefined(TaggedArrayBase_FixedArray_Object::get(
        WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *const TaggedArrayBase_FixedArray_Object,
        segment_index,
    )) {
        return optional_MessageTemplate::new();
    }
    let native_module = WasmTrustedInstanceData::native_module(trusted_instance_data.op_arrow().op_arrow().op_arrow())
        as *const NativeModule;
    let module = NativeModule::module(native_module);
    let elem_segment: *const WasmElemSegment =
        vector_WasmElemSegment::op_index(&raw const (*module).elem_segments, segment_index as usize);
    let segment_bytes: Vector_const_u8 =
        NativeModule::wire_bytes(native_module).op_add((*elem_segment).elements_wire_bytes_offset as usize);
    let mut decoder = rt::room!(Decoder);
    Decoder::ctor(&raw mut decoder, segment_bytes, 0);
    let _decoder = rt::guard(&raw mut decoder);
    let result = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        (*elem_segment).element_count,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    if (*elem_segment).element_type as i32 == WasmElemSegment::kFunctionIndexElements as i32 {
        // Streamlining this path saves about 20ns per function.
        // {precreate_external_functions}, when applicable, saves another 80ns
        // per function.
        // For very large segments (thousands of functions), the macro
        // FOR_WITH_HANDLE_SCOPE saves another 50ns per function.
        let elem_count = (*elem_segment).element_count as usize;
        let mut pc = Decoder::pc(&raw const decoder);
        let for_with_handle_isolate = isolate;
        let mut i: usize = 0;
        let mut should_exit: bool = i >= elem_count;
        let mut for_with_handle_limit: usize = i.wrapping_add(1024);
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
                while i < elem_count
                    && (i < for_with_handle_limit || {
                        should_exit = false;
                        false
                    })
                {
                    // Not using {consume_u32v} to avoid validation overhead. At this point
                    // we already know that the segment is valid.
                    let mut parts = Decoder::read_u32v_NoValidationTag(
                        &raw mut decoder,
                        pc,
                        Decoder_NoName::new(c"function index".as_ptr()),
                    );
                    let function_index: *mut u32 = get_0_u32_u32(&raw mut parts);
                    let length: *mut u32 = get_1_u32_u32(&raw mut parts);
                    pc = pc.offset(*length as isize);
                    let value = WasmTrustedInstanceData::GetOrCreateFuncRef(
                        isolate,
                        trusted_instance_data,
                        *function_index as i32,
                        precreate_external_functions,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        result.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        i as u32,
                        Tagged_Object::new_TaggedImpl_1_usize(value.op_deref().base.base),
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                    i = i.wrapping_add(1);
                }
            }
            for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
        }
    } else {
        let mut temp_zone = rt::room!(Zone);
        Zone::ctor(&raw mut temp_zone, Isolate::allocator(isolate), c"InitializeElementSegment".as_ptr());
        let _temp_zone = rt::guard(&raw mut temp_zone);
        let mut i: usize = 0;
        while i < (*elem_segment).element_count as usize {
            let value = ConsumeElementSegmentEntry(
                &raw mut temp_zone,
                isolate,
                trusted_instance_data,
                elem_segment,
                &raw mut decoder,
                kStrictFunctionsAndNull,
            );
            if is_error(value) {
                return optional_MessageTemplate::new_MessageTemplate_0(to_error(value));
            }
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                WasmValue::to_ref(&to_value(value)).op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            i = i.wrapping_add(1);
        }
    }
    TaggedArrayBase_FixedArray_Object::set(
        WasmTrustedInstanceData::element_segments(trusted_instance_data.op_arrow().op_arrow().op_arrow()).op_arrow()
            as *mut TaggedArrayBase_FixedArray_Object,
        segment_index,
        Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base),
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    optional_MessageTemplate::new()
}

impl InstanceBuilder {
    pub unsafe fn LoadTableSegments(this: *mut Self) {
        let mut segment_index: u32 = 0;
        while (segment_index as usize) < vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) {
            'next: {
                let elem_segment: *const WasmElemSegment = vector_WasmElemSegment::op_index(
                    &raw const (*(*this).module_).elem_segments,
                    segment_index as usize,
                );
                // Passive segments are not copied during instantiation.
                if (*elem_segment).status as i32 != WasmElemSegment::kStatusActive as i32 {
                    break 'next;
                }
                let table_index = (*elem_segment).table_index;
                let table =
                    vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, table_index as usize);
                let mut dest_offset: usize = 0;
                let result = EvaluateConstantExpression(
                    &raw mut (*this).init_expr_zone_,
                    (*elem_segment).offset,
                    (if WasmTable::is_table64(table) { kWasmI64 } else { kWasmI32 }).to_ValueType(),
                    (*this).module_,
                    (*this).isolate_,
                    (*this).trusted_data_,
                );
                if MaybeMarkError(result, (*this).thrower_) {
                    return;
                }
                if WasmTable::is_table64(table) {
                    let dest_offset_64 = WasmValue::to_u64(&to_value(result));
                    dest_offset = dest_offset_64.min(usize::MAX);
                } else {
                    dest_offset = WasmValue::to_u32(&to_value(result)) as usize;
                }
                let count = (*elem_segment).element_count as usize;
                let table_object = DirectHandle_WasmTableObject::new_Tagged_WasmTableObject(
                    Cast_WasmTableObject_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            WasmTrustedInstanceData::tables((*this).trusted_data_.op_arrow().op_arrow().op_arrow())
                                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            table_index,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                if !IsInBounds_usize(
                    dest_offset,
                    count,
                    WasmTableObject::current_length(table_object.op_arrow().op_arrow().op_arrow()) as usize,
                ) {
                    ErrorThrower::RuntimeError(
                        (*this).thrower_,
                        c"%s".as_ptr(),
                        rt::va!(MessageFormatter::TemplateString(message_template::kWasmTrapTableOutOfBounds)),
                    );
                    return;
                }
                let mut decoder = rt::room!(Decoder);
                Decoder::ctor(
                    &raw mut decoder,
                    (*this).wire_bytes_.op_add((*elem_segment).elements_wire_bytes_offset as usize),
                    0,
                );
                let _decoder = rt::guard(&raw mut decoder);
                let is_function_table = IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    (*vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, table_index as usize))
                        .type_,
                    kWasmFuncRef.base.to_ValueType(),
                    (*this).module_,
                );
                let dispatch_table = DirectHandle_WasmDispatchTable::new_Tagged_WasmDispatchTable(
                    WasmTrustedInstanceData::dispatch_table(
                        (*this).trusted_data_.op_arrow().op_arrow().op_arrow(),
                        table_index,
                    ),
                    (*this).isolate_,
                );
                if is_function_table {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = ConsumeElementSegmentEntry(
                            &raw mut (*this).init_expr_zone_,
                            (*this).isolate_,
                            (*this).trusted_data_,
                            elem_segment,
                            &raw mut decoder,
                            kLazyFunctionsAndNull,
                        );
                        if MaybeMarkError(computed_element, (*this).thrower_) {
                            return;
                        }
                        let computed_value = to_value(computed_element);
                        if kWasmI32.op_eq_CanonicalValueType(WasmValue::type_(&raw const computed_value)) {
                            if WasmValue::to_i32(&raw const computed_value) >= 0 {
                                // TODO(42204563): Should this use trusted_data(table->shared)?
                                SetFunctionTablePlaceholder(
                                    (*this).isolate_,
                                    (*this).trusted_data_,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                    WasmValue::to_i32(&raw const computed_value) as u32,
                                );
                            } else {
                                SetFunctionTableNullEntry(
                                    (*this).isolate_,
                                    table_object,
                                    dispatch_table,
                                    entry_index as u32,
                                );
                            }
                        } else {
                            WasmTableObject::Set(
                                (*this).isolate_,
                                table_object,
                                dispatch_table,
                                entry_index as u32,
                                WasmValue::to_ref(&raw const computed_value),
                            );
                        }
                    }
                } else {
                    for i in 0..count {
                        let entry_index = dest_offset.wrapping_add(i) as i32;
                        let computed_element = ConsumeElementSegmentEntry(
                            &raw mut (*this).init_expr_zone_,
                            (*this).isolate_,
                            (*this).trusted_data_,
                            elem_segment,
                            &raw mut decoder,
                            kStrictFunctionsAndNull,
                        );
                        if MaybeMarkError(computed_element, (*this).thrower_) {
                            return;
                        }
                        WasmTableObject::Set(
                            (*this).isolate_,
                            table_object,
                            dispatch_table,
                            entry_index as u32,
                            WasmValue::to_ref(&to_value(computed_element)),
                        );
                    }
                }
                // Active segment have to be set to empty after instance initialization
                // (much like passive segments after dropping).
                TaggedArrayBase_FixedArray_Object::set(
                    WasmTrustedInstanceData::element_segments((*this).trusted_data_.op_arrow().op_arrow().op_arrow())
                        .op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    segment_index,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        FactoryBase_Factory::empty_fixed_array(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
            segment_index = segment_index.wrapping_add(1);
        }
    }

    pub unsafe fn InitializeTags(this: *mut Self) {
        let tags_table = DirectHandle_TrustedFixedArray::new_Tagged_TrustedFixedArray(
            WasmTrustedInstanceData::tags_table((*this).trusted_data_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let tags_table_len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::length(
            &raw const (*tags_table.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for index in 0..tags_table_len {
            if TaggedArrayBase_bb52::get(
                tags_table.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_bb52,
                index,
            )
            .base
            .op_ne_1_usize(Smi::zero().base)
            {
                continue;
            }
            let tag = WasmExceptionTag::New((*this).isolate_, index as i32);
            TaggedArrayBase_bb52::set(
                tags_table.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_bb52,
                index,
                Tagged_Object::new_TaggedImpl_1_usize(tag.op_deref().base.base),
                TaggedArrayBase_bb52::kDefaultMode,
            );
        }
    }
}

pub type Suspend = i32;
pub const kSuspend: Suspend = 0;
pub const kNoSuspend: Suspend = 1;

// kStressSwitch: switch to a secondary stack, but without the JSPI semantics:
// do not handle async imports and do not return a Promise. For testing only.
pub type Promise = i32;
pub const kPromise: Promise = 0;
pub const kNoPromise: Promise = 1;
pub const kStressSwitch: Promise = 2;

// Calls to Wasm imports are handled in several different ways, depending on the
// type of the target function/callable and whether the signature matches the
// argument arity.
pub type ImportCallKind = u8;
pub mod import_call_kind {
    pub const kLinkError: u8 = 0;
    pub const kRuntimeTypeError: u8 = 1;
    pub const kWasmToCapi: u8 = 2;
    pub const kWasmToJSFastApi: u8 = 3;
    pub const kWasmToWasm: u8 = 4;
    pub const kReexportedJSFunction: u8 = 5;
    pub const kJSFunction: u8 = 6;
    pub const kUseCallBuiltin: u8 = 7;
}

pub type PrecreateExternal = bool;
pub const kOnlyInternalFunction: PrecreateExternal = false;
pub const kPrecreateExternal: PrecreateExternal = true;

pub const kDefaultImportCallKind: ImportCallKind = import_call_kind::kJSFunction;

// Resolves which import call wrapper is required for the given JS callable.
// Provides the kind of wrapper needed, the ultimate target callable, and the
// suspender object if applicable. Note that some callables (e.g. a
// {WasmExportedFunction}) just wrap another target, which is why the ultimate
// target is provided as well.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvedWasmImport {
    pub kind_: ImportCallKind,
    pub well_known_status_: WellKnownImport,
    pub suspend_: Suspend,
    pub callable_: DirectHandle_JSReceiver,
    pub trusted_function_data_: DirectHandle_WasmFunctionData,
}

impl ResolvedWasmImport {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> ImportCallKind { (*this).kind_ }

    #[inline]
    pub unsafe fn well_known_status(this: *const Self) -> WellKnownImport { (*this).well_known_status_ }

    #[inline]
    pub unsafe fn suspend(this: *const Self) -> Suspend { (*this).suspend_ }

    #[inline]
    pub unsafe fn callable(this: *const Self) -> DirectHandle_JSReceiver { (*this).callable_ }

    // Avoid reading function data from the result of `callable()`, because it
    // might have been corrupted in the meantime (in a compromised sandbox).
    // Instead, use this cached copy.
    #[inline]
    pub unsafe fn trusted_function_data(this: *const Self) -> DirectHandle_WasmFunctionData {
        (*this).trusted_function_data_
    }
}

// Wrapper information required for graph building.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperCompilationInfo {
    pub code_kind: CodeKind,
    // For wasm-js wrappers only:
    pub import_kind: ImportCallKind,
    pub expected_arity: i32,
    pub suspend: Suspend,
}
