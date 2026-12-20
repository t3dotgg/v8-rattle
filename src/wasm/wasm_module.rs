// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module.cc, src/wasm/wasm-module.h

use crate::lib::__algorithm::max_element::max_element_b1a6;
use crate::lib::__atomic::atomic::{atomic_bool, atomic_u32};
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::{InitializedFlag, SharedFlag};
use crate::src::base::unique_array::{UniqueArray_CallSiteFeedback, UniqueArray_u32};
use crate::src::base::vector::{Vector_const_i8, Vector_const_u8, Vector_i8};
use crate::src::codegen::signature::{FunctionSig, Signature_CanonicalValueType};
use crate::src::common::globals::{AllocationHint, allocation_type, kInvalidWasmSignatureHash, new_js_object_type};
use crate::src::copies::lib::__algorithm::equal::equal_0429;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_map_u32_NameMap, unique_ptr_map_u32_WireBytesRef};
use crate::src::copies::lib::__optional::optional::{optional_CompilationPriority, optional_bool};
use crate::src::copies::lib::__utility::pair::{
    get_0_const_u32_FunctionTypeFeedback, get_0_const_u32_NameMap, get_1_const_u32_FunctionTypeFeedback,
    get_1_const_u32_NameMap, make_pair_u32_ref_NameMap, make_pair_u32_ref_WireBytesRef_ref,
    pair_const_u32_FunctionTypeFeedback, pair_const_u32_NameMap, pair_const_u32_WireBytesRef, pair_u32_NameMap,
};
use crate::src::copies::lib::__vector::vector::{
    vector_CanonicalTypeIndex, vector_CustomSectionOffset, vector_NameMap, vector_TypeDefinition,
    vector_WasmDataSegment, vector_WasmElemSegment, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal,
    vector_WasmImport, vector_WasmMemory, vector_WasmStringRefLiteral, vector_WasmTable, vector_WasmTag,
    vector_WireBytesRef, vector_pair_u32_u32, vector_u8, vector_vector_u8,
};
use crate::src::copies::lib::array::array_WasmDebugSymbols_3;
use crate::src::copies::lib::map::{
    CompilationPriorities, __map_const_iterator_66d9, __map_iterator_122f, __map_iterator_680d, map_u32_8547,
    map_u32_NameMap, map_u32_WireBytesRef, map_u32_vector_pair_u32_u8, op_eq___map_const_iterator_66d9_ref,
    op_eq___map_iterator_122f_ref, op_eq___map_iterator_680d_ref, op_ne___map_iterator_122f_ref,
    op_ne___map_iterator_680d_ref,
};
use crate::src::copies::lib::unordered_map::{
    BranchHintInfo, __hash_map_const_iterator_0c72, op_eq___hash_map_const_iterator_0c72_ref,
    op_eq___hash_map_iterator_9441_ref, unordered_map_u32_FunctionTypeFeedback, unordered_map_u32_u32,
    unordered_map_u32_vector_u32,
};
use crate::src::copies::lib::unordered_set::unordered_set_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_Context, DirectHandle_FixedArray, DirectHandle_FixedArrayBase,
    DirectHandle_JSArray, DirectHandle_JSArrayBuffer, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Numeric, DirectHandle_Object, DirectHandle_String_,
    DirectHandle_WasmModuleObject,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSArrayBuffer;
use crate::src::heap::factory::{Factory, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{PACKED_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_Object};
use crate::src::strings::string_hasher::StringHasher;
use crate::src::trap_handler::trap_handler::IsTrapHandlerEnabled;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::canonical_types::TypeCanonicalizer;
use crate::src::wasm::constant_expression::ConstantExpression;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::wasm::module_decoder::{DecodeCustomSections, DecodeFunctionNames};
use crate::src::wasm::std_object_sizes::{
    ContentSize_CallSiteFeedback, ContentSize_CanonicalTypeIndex, ContentSize_NameMap, ContentSize_TypeDefinition,
    ContentSize_WasmDataSegment, ContentSize_WasmElemSegment, ContentSize_WasmExport, ContentSize_WasmFunction,
    ContentSize_WasmGlobal, ContentSize_WasmImport, ContentSize_WasmMemory, ContentSize_WasmStringRefLiteral,
    ContentSize_WasmTable, ContentSize_WasmTag, ContentSize_WireBytesRef, ContentSize_pair_u32_u32,
    ContentSize_u32_5487, ContentSize_u32_BranchHintMap_hash_u32, ContentSize_u32_CompilationPriority,
    ContentSize_u32_NameMap, ContentSize_u32_WireBytesRef, ContentSize_u32_b01b, ContentSize_u32_hash_u32,
    ContentSize_u32_u32_hash_u32, ContentSize_u32_vector_pair_u32_u8, ContentSize_u32_vector_u32_hash_u32,
};
use crate::src::wasm::struct_types::{ArrayType, ContType, StructType};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalTypeIndex, CanonicalValueType, HeapType, ModuleTypeIndex, RefTypeKind, TypeIndex, ValueType,
    ValueTypeBase, kAnySubtype, kNoSuperType, kNoType, kWasmBottom, kWasmVoid, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    ImportExportKindCode, kExternalExactFunction, kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable,
    kExternalTag, kWasmPageSize,
};
use crate::src::wasm::wasm_engine::{max_mem32_pages, max_mem64_pages};
use crate::src::wasm::wasm_features::{CompileTimeImports, compile_time_import};
use crate::src::wasm::wasm_objects::{FeedbackConstants, WasmModuleObject, kInternalize, kNoInternalize};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::well_known_imports::{IsCompileTimeImport, WellKnownImport, WellKnownImportsList};
use crate::src::zone::zone::ZoneObject;

pub unsafe fn UpdateComputedInformation(memory: *mut WasmMemory) {
    let platform_max_pages =
        if WasmMemory::is_memory64(memory) { max_mem64_pages() } else { max_mem32_pages() } as usize;
    (*memory).min_memory_size = platform_max_pages.min((*memory).initial_pages as usize).wrapping_mul(kWasmPageSize);
    (*memory).max_memory_size = platform_max_pages.min((*memory).maximum_pages).wrapping_mul(kWasmPageSize);
    if !(*v8_flags.p()).wasm_bounds_checks.to_bool() {
        (*memory).bounds_checks = kNoBoundsChecks;
    } else if (*v8_flags.p()).wasm_enforce_bounds_checks.to_bool() {
        // Explicit bounds checks requested via flag (for testing).
        (*memory).bounds_checks = kExplicitBoundsChecks;
    } else if WasmMemory::is_memory64(memory) && !(*v8_flags.p()).wasm_memory64_trap_handling.to_bool() {
        (*memory).bounds_checks = kExplicitBoundsChecks;
    } else if IsTrapHandlerEnabled() {
        (*memory).bounds_checks = kTrapHandler;
    } else {
        // If the trap handler is not enabled, fall back to explicit bounds checks.
        (*memory).bounds_checks = kExplicitBoundsChecks;
    }
}

impl IndirectNameMap {
    pub unsafe fn FinishInitialization(this: *mut Self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        let range_1: *mut map_u32_NameMap = (*this).map_.op_deref_map_u32_NameMap_ptr_0();
        let mut begin_1 = map_u32_NameMap::begin(range_1);
        let end_1 = map_u32_NameMap::end(range_1);
        while op_ne___map_iterator_680d_ref(begin_1, end_1) {
            let entry: *const pair_const_u32_NameMap = __map_iterator_680d::op_deref(&raw const begin_1);
            count = count.wrapping_add(1);
            max = max.max((*entry).first);
            __map_iterator_680d::op_inc(&raw mut begin_1);
        }
        if count >= max.wrapping_add(1) / Self::kLoadFactor {
            (*this).mode_ = Self::kDense;
            vector_NameMap::resize(&raw mut (*this).vector_, max.wrapping_add(1) as usize);
            let range_2: *mut map_u32_NameMap = (*this).map_.op_deref_map_u32_NameMap_ptr_0();
            let mut begin_2 = map_u32_NameMap::begin(range_2);
            let end_2 = map_u32_NameMap::end(range_2);
            while op_ne___map_iterator_680d_ref(begin_2, end_2) {
                let entry: *mut pair_const_u32_NameMap = __map_iterator_680d::op_deref(&raw const begin_2);
                NameMap::op_assign(
                    vector_NameMap::op_index(&raw mut (*this).vector_, (*entry).first as usize),
                    &raw mut (*entry).second,
                );
                __map_iterator_680d::op_inc(&raw mut begin_2);
            }
            unique_ptr_map_u32_NameMap::reset(&raw mut (*this).map_, std::ptr::null_mut::<map_u32_NameMap>());
        } else {
            (*this).mode_ = Self::kSparse;
        }
    }
}

impl NameMap {
    pub unsafe fn FinishInitialization(this: *mut Self) {
        let mut count: u32 = 0;
        let mut max: u32 = 0;
        let range_1: *mut map_u32_WireBytesRef = (*this).map_.op_deref_map_u32_WireBytesRef_ptr_0();
        let mut begin_1 = map_u32_WireBytesRef::begin(range_1);
        let end_1 = map_u32_WireBytesRef::end(range_1);
        while op_ne___map_iterator_122f_ref(begin_1, end_1) {
            let entry: *const pair_const_u32_WireBytesRef = __map_iterator_122f::op_deref(&raw const begin_1);
            count = count.wrapping_add(1);
            max = max.max((*entry).first);
            __map_iterator_122f::op_inc(&raw mut begin_1);
        }
        if count >= max.wrapping_add(1) / Self::kLoadFactor {
            (*this).mode_ = Self::kDense;
            vector_WireBytesRef::resize(&raw mut (*this).vector_, max.wrapping_add(1) as usize);
            let range_2: *mut map_u32_WireBytesRef = (*this).map_.op_deref_map_u32_WireBytesRef_ptr_0();
            let mut begin_2 = map_u32_WireBytesRef::begin(range_2);
            let end_2 = map_u32_WireBytesRef::end(range_2);
            while op_ne___map_iterator_122f_ref(begin_2, end_2) {
                let entry: *mut pair_const_u32_WireBytesRef = __map_iterator_122f::op_deref(&raw const begin_2);
                *vector_WireBytesRef::op_index(&raw mut (*this).vector_, (*entry).first as usize) = (*entry).second;
                __map_iterator_122f::op_inc(&raw mut begin_2);
            }
            unique_ptr_map_u32_WireBytesRef::reset(&raw mut (*this).map_, std::ptr::null_mut::<map_u32_WireBytesRef>());
        } else {
            (*this).mode_ = Self::kSparse;
        }
    }
}

impl LazilyGeneratedNames {
    pub unsafe fn LookupFunctionName(
        this: *mut Self,
        wire_bytes: ModuleWireBytes,
        function_index: u32,
    ) -> WireBytesRef {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        if !(*this).has_functions_ {
            (*this).has_functions_ = true;
            DecodeFunctionNames(wire_bytes.module_bytes(), &raw mut (*this).function_names_);
        }
        let result = NameMap::Get(&raw const (*this).function_names_, function_index);
        if result.is_null() {
            return WireBytesRef::new();
        }
        *result
    }

    pub unsafe fn Has(this: *mut Self, function_index: u32) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        !NameMap::Get(&raw const (*this).function_names_, function_index).is_null()
    }
}

// static
pub unsafe fn GetWasmFunctionOffset(module: *const WasmModule, func_index: u32) -> i32 {
    let functions: *const vector_WasmFunction = &raw const (*module).functions;
    if func_index as usize >= vector_WasmFunction::size(functions) {
        return -1;
    }
    (*vector_WasmFunction::op_index_const(functions, func_index as usize)).code.offset() as i32
}

// static
pub unsafe fn GetNearestWasmFunction(module: *const WasmModule, byte_offset: u32) -> i32 {
    let functions: *const vector_WasmFunction = &raw const (*module).functions;
    // Binary search for a function containing the given position.
    let mut left: i32 = 0;
    let mut right = vector_WasmFunction::size(functions) as i32;
    if right == 0 {
        return -1;
    }
    while right.wrapping_sub(left) > 1 {
        let mid: i32 = left.wrapping_add(right.wrapping_sub(left) / 2);
        if (*vector_WasmFunction::op_index_const(functions, mid as usize)).code.offset() <= byte_offset {
            left = mid;
        } else {
            right = mid;
        }
    }
    left
}

// static
pub unsafe fn GetContainingWasmFunction(module: *const WasmModule, byte_offset: u32) -> i32 {
    let func_index = GetNearestWasmFunction(module, byte_offset);
    if func_index >= 0 {
        // If the found function does not contain the given position, return -1.
        let func: *const WasmFunction =
            vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
        if byte_offset < (*func).code.offset() || byte_offset >= (*func).code.end_offset() {
            return -1;
        }
    }
    func_index
}

pub unsafe fn GetSubtypingDepth(module: *const WasmModule, type_index: ModuleTypeIndex) -> i32 {
    let depth = (*WasmModule::type_(module, type_index)).subtyping_depth as i32;
    depth
}

impl LazilyGeneratedNames {
    pub unsafe fn AddForTesting(this: *mut Self, function_index: i32, name: WireBytesRef) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        NameMap::Put(&raw mut (*this).function_names_, function_index as u32, name);
    }
}

impl ModuleWireBytes {
    // Get a string stored in the module bytes representing a name.
    pub unsafe fn GetNameOrNull(this: *const Self, ref_: WireBytesRef) -> Vector_const_i8 {
        if !ref_.is_set() {
            return Vector_const_i8::new(std::ptr::null::<i8>(), 0);
        }
        Vector_const_i8::cast_const_u8(
            (*this).module_bytes_.SubVector(ref_.offset() as usize, ref_.end_offset() as usize),
        )
    }

    // Get a string stored in the module bytes representing a function name.
    pub unsafe fn GetNameOrNull_i32(this: *const Self, func_index: i32, module: *const WasmModule) -> Vector_const_i8 {
        Self::GetNameOrNull(
            this,
            LazilyGeneratedNames::LookupFunctionName(
                &raw mut (*(module as *mut WasmModule)).lazily_generated_names,
                *this,
                func_index as u32,
            ),
        )
    }
}

pub unsafe fn op_shl_WasmFunctionName_ref(os: *mut ostream, name: *const WasmFunctionName) -> *mut ostream {
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), (*name).func_index_);
    if !(*name).name_.empty() {
        if !(*name).name_.begin().is_null() {
            op_shl_char_traits_i8_i8_ptr(os, c":".as_ptr());
            ostream::write(os, (*name).name_.begin(), (*name).name_.size() as isize);
        }
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"?".as_ptr());
    }
    os
}

impl WasmModule {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).signature_storage = WasmModuleSignatureStorage::new();
        Mutex::ctor(&raw mut (*this).signature_storage_mutex);
        (*this).start_function_index = -1;
        (*this).untagged_globals_buffer_size = 0;
        (*this).tagged_globals_buffer_size = 0;
        (*this).num_imported_globals = 0;
        (*this).num_imported_mutable_globals = 0;
        (*this).num_imported_functions = 0;
        (*this).num_imported_tables = 0;
        (*this).num_imported_tags = 0;
        (*this).num_declared_functions = 0;
        (*this).num_small_functions = atomic_u32::new_u32(0);
        (*this).num_exported_functions = 0;
        (*this).num_declared_data_segments = 0;
        (*this).code = WireBytesRef::new_u32(0, 0);
        (*this).name = WireBytesRef::new_u32(0, 0);
        (*this).name_section = WireBytesRef::new_u32(0, 0);
        (*this).canonical_typenames_decoded = atomic_bool::new_bool(false);
        (*this).is_wasm_gc = false;
        (*this).has_shared_part = false;
        (*this).types = vector_TypeDefinition::new();
        (*this).isorecursive_canonical_type_ids = vector_CanonicalTypeIndex::new();
        (*this).functions = vector_WasmFunction::new();
        (*this).globals = vector_WasmGlobal::new();
        (*this).data_segments = vector_WasmDataSegment::new();
        (*this).tables = vector_WasmTable::new();
        (*this).memories = vector_WasmMemory::new();
        (*this).import_table = vector_WasmImport::new();
        (*this).export_table = vector_WasmExport::new();
        (*this).tags = vector_WasmTag::new();
        (*this).stringref_literals = vector_WasmStringRefLiteral::new();
        (*this).elem_segments = vector_WasmElemSegment::new();
        (*this).branch_hints = BranchHintInfo::new();
        CompilationPriorities::ctor(&raw mut (*this).compilation_priorities);
        map_u32_vector_pair_u32_u8::ctor(&raw mut (*this).instruction_frequencies);
        map_u32_8547::ctor(&raw mut (*this).call_targets);
        Mutex::ctor(&raw mut (*this).compilation_hints_mutex);
        (*this).marked_for_tierup = unordered_set_u32::new();
        (*this).feedback_slots_to_wire_byte_offsets = unordered_map_u32_vector_u32::new();
        (*this).inst_traces = vector_pair_u32_u32::new();
        TypeFeedbackStorage::ctor(&raw mut (*this).type_feedback);
        LazilyGeneratedNames::ctor(&raw mut (*this).lazily_generated_names);
        (*this).debug_symbols = array_WasmDebugSymbols_3 {
            __elems_: [
                WasmDebugSymbols { type_: WasmDebugSymbols::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbols::None_, external_url: WireBytesRef::new() },
                WasmDebugSymbols { type_: WasmDebugSymbols::None_, external_url: WireBytesRef::new() },
            ],
        };
        (*this).build_id = WireBytesRef::new();
    }

    pub unsafe fn signature_hash(
        this: *const Self,
        type_canonicalizer: *const TypeCanonicalizer,
        function_index: u32,
    ) -> usize {
        if function_index as usize >= vector_WasmFunction::size(&raw const (*this).functions) {
            return kInvalidWasmSignatureHash;
        }
        let canonical_type_id = Self::canonical_sig_id(
            this,
            (*vector_WasmFunction::op_index_const(&raw const (*this).functions, function_index as usize)).sig_index,
        );
        CanonicalSig::signature_hash(TypeCanonicalizer::LookupFunctionSignature(type_canonicalizer, canonical_type_id))
    }
}

pub unsafe fn IsWasmCodegenAllowed(isolate: *mut Isolate, context: DirectHandle_NativeContext) -> bool {
    // TODO(wasm): Once wasm has its own CSP policy, we should introduce a
    // separate callback that includes information about the module about to be
    // compiled. For the time being, pass an empty string as placeholder for the
    // sources.
    let wasm_codegen_callback = Isolate::allow_wasm_code_gen_callback(isolate);
    if wasm_codegen_callback.is_some() {
        return rt::known(wasm_codegen_callback)(
            rt::same_bytes(Utils::ToLocal_DirectHandle_NativeContext(context)),
            rt::same_bytes(Utils::ToLocal_Handle_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ))),
        );
    }
    true
}

pub unsafe fn ErrorStringForCodegen(isolate: *mut Isolate, context: DirectHandle_Context) -> DirectHandle_String_ {
    let error = Context::ErrorMessageForWasmCodeGeneration(context.op_arrow().op_arrow().op_arrow());
    Object::NoSideEffectsToString(isolate, error)
}

// Converts the given {type} into a string representation that can be used in
// reflective functions. Should be kept in sync with the {GetValueType} helper.
pub unsafe fn ToValueTypeString(isolate: *mut Isolate, type_: ValueType) -> DirectHandle_String_ {
    rt::temp!(t_1, string);
    DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string::to_string_view({
            ValueTypeBase::name(t_1.p(), &raw const type_.base);
            t_1.live()
        }),
    ))
}

pub unsafe fn GetTypeForFunction(
    isolate: *mut Isolate,
    sig: *const FunctionSig,
    for_tag: bool,
) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    // Extract values for the {ValueType[]} arrays.
    let mut param_index: i32 = 0;
    let param_count = FunctionSig::parameter_count(sig) as i32;
    let param_values = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        param_count as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let range_1 = FunctionSig::parameters(sig);
    for type_ in rt::values(range_1.begin(), range_1.end()) {
        let type_value = ToValueTypeString(isolate, type_);
        TaggedArrayBase_FixedArray_Object::set(
            param_values.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            param_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(type_value.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        param_index = param_index.wrapping_add(1);
    }
    // Create the resulting {FunctionType} object.
    let object_function = DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate));
    let object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        object_function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let params = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
        factory,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(param_values),
        TERMINAL_FAST_ELEMENTS_KIND,
        allocation_type::kYoung,
    ));
    let params_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"parameters".as_ptr(), __size_: 10 },
    ));
    let results_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"results".as_ptr(), __size_: 7 },
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(params_string),
        DirectHandle_Object::new_JSArray_DirectHandle_JSArray(params),
        NONE,
    );
    // Now add the result types if needed.
    // With WasmFX, tags are allowed to have return types.
    if !(for_tag && !(*v8_flags.p()).wasm_wasmfx.to_bool()) {
        let mut result_index: i32 = 0;
        let result_count = FunctionSig::return_count(sig) as i32;
        let result_values = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            factory as *mut FactoryBase_Factory,
            result_count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let range_2 = FunctionSig::returns(sig);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            let type_value = ToValueTypeString(isolate, type_);
            TaggedArrayBase_FixedArray_Object::set(
                result_values.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                result_index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(type_value.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            result_index = result_index.wrapping_add(1);
        }
        let results = DirectHandle_JSArray::new_JSArray(Factory::NewJSArrayWithElements(
            factory,
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(result_values),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle_Name::new_String__DirectHandle_String_(results_string),
            DirectHandle_Object::new_JSArray_DirectHandle_JSArray(results),
            NONE,
        );
    }
    object
}

pub unsafe fn GetTypeForGlobal(
    isolate: *mut Isolate,
    is_mutable: bool,
    unsafe_type: ValueType,
) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    let object_function = DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate));
    let object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        object_function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mutable_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"mutable".as_ptr(), __size_: 7 },
    ));
    let value_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::value_string(
        factory as *mut FactoryBase_Factory,
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(mutable_string),
        DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            factory as *mut FactoryBase_Factory,
            is_mutable,
        )),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(value_string),
        DirectHandle_Object::new_String__DirectHandle_String_(ToValueTypeString(isolate, unsafe_type)),
        NONE,
    );
    object
}

pub unsafe fn GetTypeForMemory(
    isolate: *mut Isolate,
    min_size: u32,
    mut max_size: optional_usize,
    mut shared: SharedFlag,
    address_type: AddressType,
) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    let object_function = DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate));
    let object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        object_function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let minimum_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"minimum".as_ptr(), __size_: 7 },
    ));
    let maximum_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"maximum".as_ptr(), __size_: 7 },
    ));
    let shared_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"shared".as_ptr(), __size_: 6 },
    ));
    let address_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"address".as_ptr(), __size_: 7 },
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(minimum_string),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            min_size,
        )),
        NONE,
    );
    if max_size.base.base.base.base.base.__Cr_has_value_const_914d6() {
        let mut max = DirectHandle_Numeric::new();
        if address_type == address_type::kI32 {
            max = DirectHandle_Numeric::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                factory as *mut FactoryBase_Factory,
                *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size) as u32,
            ));
        } else {
            max = DirectHandle_Numeric::new_BigInt(BigInt::FromUint64_Isolate(
                isolate,
                *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size),
                allocation_type::kYoung,
            ));
        }
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle_Name::new_String__DirectHandle_String_(maximum_string),
            DirectHandle_Object::new_Numeric(max),
            NONE,
        );
    }
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(shared_string),
        DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            factory as *mut FactoryBase_Factory,
            *SharedFlag::base_value_a8cdf(&raw mut shared),
        )),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(address_string),
        DirectHandle_Object::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view::__Cr_new_i8_ptr_1bb49(AddressTypeToStr(address_type)),
        )),
        NONE,
    );
    object
}

pub unsafe fn GetTypeForTable(
    isolate: *mut Isolate,
    type_: ValueType,
    min_size: u32,
    mut max_size: optional_usize,
    address_type: AddressType,
) -> DirectHandle_JSObject {
    let factory = Isolate::factory(isolate);
    let element: DirectHandle_String_ = {
        rt::temp!(t_1, string);
        ValueTypeBase::name(t_1.p(), &raw const type_.base);
        DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(factory, string::to_string_view(t_1.live())))
    };
    let object_function = DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate));
    let object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        factory,
        object_function,
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let element_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::element_string(
        factory as *mut FactoryBase_Factory,
    ));
    let minimum_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"minimum".as_ptr(), __size_: 7 },
    ));
    let maximum_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"maximum".as_ptr(), __size_: 7 },
    ));
    let address_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"address".as_ptr(), __size_: 7 },
    ));
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(element_string),
        DirectHandle_Object::new_String__DirectHandle_String_(element),
        NONE,
    );
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(minimum_string),
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            factory as *mut FactoryBase_Factory,
            min_size,
        )),
        NONE,
    );
    if max_size.base.base.base.base.base.__Cr_has_value_const_914d6() {
        let mut max = DirectHandle_Numeric::new();
        if address_type == address_type::kI32 {
            max = DirectHandle_Numeric::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                factory as *mut FactoryBase_Factory,
                *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size) as u32,
            ));
        } else {
            max = DirectHandle_Numeric::new_BigInt(BigInt::FromUint64_Isolate(
                isolate,
                *optional_usize::__Cr_op_deref_ab5e7(&raw mut max_size),
                allocation_type::kYoung,
            ));
        }
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            object,
            DirectHandle_Name::new_String__DirectHandle_String_(maximum_string),
            DirectHandle_Object::new_Numeric(max),
            NONE,
        );
    }
    JSObject::AddProperty_DirectHandle_Name(
        isolate,
        object,
        DirectHandle_Name::new_String__DirectHandle_String_(address_string),
        DirectHandle_Object::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view::__Cr_new_i8_ptr_1bb49(AddressTypeToStr(address_type)),
        )),
        NONE,
    );
    object
}

pub unsafe fn GetImports(isolate: *mut Isolate, module_object: DirectHandle_WasmModuleObject) -> DirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let module_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"module".as_ptr(), __size_: 6 },
    ));
    let name_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::name_string(
        factory as *mut FactoryBase_Factory,
    ));
    let kind_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"kind".as_ptr(), __size_: 4 },
    ));
    let function_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::function_string(
        factory as *mut FactoryBase_Factory,
    ));
    let table_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"table".as_ptr(), __size_: 5 },
    ));
    let memory_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"memory".as_ptr(), __size_: 6 },
    ));
    let global_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::global_string(
        factory as *mut FactoryBase_Factory,
    ));
    let tag_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"tag".as_ptr(), __size_: 3 },
    ));
    // Create the result array.
    let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let num_imports = vector_WasmImport::size(&raw const (*module).import_table) as i32;
    let array_object = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray_ElementsKind(
        factory,
        PACKED_ELEMENTS,
        0,
        0,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        allocation_type::kYoung,
    ));
    let storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        num_imports as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    JSArray::SetContent(
        isolate,
        array_object,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(storage),
    );
    let object_function = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Context::object_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    // Populate the result array.
    let well_known_imports: *const WellKnownImportsList =
        &raw const (*(module as *mut WasmModule)).type_feedback.well_known_imports;
    let magic_string_constants: *const string = CompileTimeImports::constants_module_const(
        NativeModule::compile_imports(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
    );
    let has_magic_string_constants = CompileTimeImports::contains(
        NativeModule::compile_imports(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
        compile_time_import::kStringConstants,
    );
    let mut cursor: i32 = 0;
    for index in 0..num_imports {
        let import: *const WasmImport = vector_WasmImport::op_index(&raw const (*module).import_table, index as usize);
        let entry = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            object_function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut import_kind = DirectHandle_String_::new();
        match (*import).kind {
            kExternalFunction | kExternalExactFunction => {
                if IsCompileTimeImport((*well_known_imports).get((*import).index as i32)) {
                    continue;
                }
                // Since {kExternalExactFunction} is still a function import, it
                // uses the string "function" here.
                import_kind = function_string;
            }
            kExternalTable => {
                import_kind = table_string;
            }
            kExternalMemory => {
                import_kind = memory_string;
            }
            kExternalGlobal => {
                if has_magic_string_constants
                    && (*import).module_name.length() as usize == string::size(magic_string_constants)
                    && equal_0429(
                        string::begin_const(magic_string_constants),
                        string::end_const(magic_string_constants),
                        wire_bytes.begin().offset((*import).module_name.offset() as isize),
                    )
                {
                    continue;
                }
                import_kind = global_string;
            }
            kExternalTag => {
                import_kind = tag_string;
            }
            _ => {}
        }
        let import_module = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
            isolate,
            wire_bytes,
            (*import).module_name,
            kInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        let import_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
            isolate,
            wire_bytes,
            (*import).field_name,
            kInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            entry,
            DirectHandle_Name::new_String__DirectHandle_String_(module_string),
            DirectHandle_Object::new_String__DirectHandle_String_(import_module),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            entry,
            DirectHandle_Name::new_String__DirectHandle_String_(name_string),
            DirectHandle_Object::new_String__DirectHandle_String_(import_name),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            entry,
            DirectHandle_Name::new_String__DirectHandle_String_(kind_string),
            DirectHandle_Object::new_String__DirectHandle_String_(import_kind),
            NONE,
        );
        TaggedArrayBase_FixedArray_Object::set(
            storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            cursor as u32,
            Tagged_Object::new_TaggedImpl_1_usize(entry.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        cursor = cursor.wrapping_add(1);
    }
    JSArray::set_length(array_object.op_arrow().op_arrow().op_arrow(), Smi::FromInt(cursor));
    // Make sure that values after the cursor are holes.
    for _ in cursor..num_imports {
        FixedArray::set_the_hole(storage.op_arrow().op_arrow().op_arrow(), isolate, cursor as u32);
        cursor = cursor.wrapping_add(1);
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array_object.op_deref()));
    array_object
}

pub unsafe fn GetExports(isolate: *mut Isolate, module_object: DirectHandle_WasmModuleObject) -> DirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let name_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::name_string(
        factory as *mut FactoryBase_Factory,
    ));
    let kind_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"kind".as_ptr(), __size_: 4 },
    ));
    let function_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::function_string(
        factory as *mut FactoryBase_Factory,
    ));
    let table_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"table".as_ptr(), __size_: 5 },
    ));
    let memory_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"memory".as_ptr(), __size_: 6 },
    ));
    let global_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::global_string(
        factory as *mut FactoryBase_Factory,
    ));
    let tag_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
        factory,
        string_view { __data_: c"tag".as_ptr(), __size_: 3 },
    ));
    // Create the result array.
    let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let num_exports = vector_WasmExport::size(&raw const (*module).export_table) as i32;
    let array_object = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray_ElementsKind(
        factory,
        PACKED_ELEMENTS,
        0,
        0,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        allocation_type::kYoung,
    ));
    let storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        num_exports as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    JSArray::SetContent(
        isolate,
        array_object,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(storage),
    );
    let object_function = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Context::object_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context),
        isolate,
    );
    // Populate the result array.
    for index in 0..num_exports {
        let exp: *const WasmExport = vector_WasmExport::op_index(&raw const (*module).export_table, index as usize);
        let mut export_kind = DirectHandle_String_::new();
        match (*exp).kind {
            kExternalFunction => {
                export_kind = function_string;
            }
            kExternalTable => {
                export_kind = table_string;
            }
            kExternalMemory => {
                export_kind = memory_string;
            }
            kExternalGlobal => {
                export_kind = global_string;
            }
            kExternalTag => {
                export_kind = tag_string;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let entry = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            object_function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let export_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
            isolate,
            NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module)),
            (*exp).name,
            kNoInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            entry,
            DirectHandle_Name::new_String__DirectHandle_String_(name_string),
            DirectHandle_Object::new_String__DirectHandle_String_(export_name),
            NONE,
        );
        JSObject::AddProperty_DirectHandle_Name(
            isolate,
            entry,
            DirectHandle_Name::new_String__DirectHandle_String_(kind_string),
            DirectHandle_Object::new_String__DirectHandle_String_(export_kind),
            NONE,
        );
        TaggedArrayBase_FixedArray_Object::set(
            storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(entry.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array_object.op_deref()));
    array_object
}

pub unsafe fn GetCustomSections(
    isolate: *mut Isolate,
    module_object: DirectHandle_WasmModuleObject,
    name: DirectHandle_String_,
    thrower: *mut ErrorThrower,
) -> DirectHandle_JSArray {
    let factory = Isolate::factory(isolate);
    let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let mut custom_sections = rt::room!(vector_CustomSectionOffset);
    DecodeCustomSections(&raw mut custom_sections, wire_bytes);
    let _custom_sections = rt::guard(&raw mut custom_sections);
    let mut matching_sections = DirectHandleVector_Object::new_Isolate(isolate);
    let _matching_sections = rt::guard(&raw mut matching_sections);
    // Gather matching sections.
    for section in rt::each(
        vector_CustomSectionOffset::begin(&raw mut custom_sections).__i_,
        vector_CustomSectionOffset::end(&raw mut custom_sections).__i_,
    ) {
        let section_name = WasmModuleObject::ExtractUtf8StringFromModuleBytes(
            isolate,
            wire_bytes,
            (*section).name,
            kNoInternalize,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        if !String_::Equals(name.op_arrow().op_arrow().op_arrow(), section_name.op_deref()) {
            continue;
        }
        // Make a copy of the payload data in the section.
        let size = (*section).payload.length() as usize;
        let result = MaybeDirectHandle_JSArrayBuffer::new_JSArrayBuffer(Factory::NewJSArrayBufferAndBackingStore(
            Isolate::factory(isolate),
            size,
            InitializedFlag::new(false),
            allocation_type::kYoung,
        ));
        let mut array_buffer = DirectHandle_JSArrayBuffer::new();
        if !result.ToHandle_JSArrayBuffer(&raw mut array_buffer) {
            ErrorThrower::RangeError(thrower, c"out of memory allocating custom section data".as_ptr(), rt::va!());
            return DirectHandle_JSArray::new();
        }
        rt::memcpy(
            JSArrayBuffer::backing_store(array_buffer.op_arrow().op_arrow().op_arrow()),
            wire_bytes.begin().offset((*section).payload.offset() as isize) as *const rt::c_void,
            (*section).payload.length() as usize,
        );
        DirectHandleVector_Object::push_back(
            &raw mut matching_sections,
            DirectHandle_Object::new_JSArrayBuffer_DirectHandle_JSArrayBuffer(array_buffer),
        );
    }
    let num_custom_sections = DirectHandleVector_Object::size(&raw const matching_sections) as i32;
    let array_object = DirectHandle_JSArray::new_JSArray(Factory::NewJSArray_ElementsKind(
        factory,
        PACKED_ELEMENTS,
        0,
        0,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        allocation_type::kYoung,
    ));
    let storage = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        factory as *mut FactoryBase_Factory,
        num_custom_sections as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    JSArray::SetContent(
        isolate,
        array_object,
        DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(storage),
    );
    for i in 0..num_custom_sections {
        TaggedArrayBase_FixedArray_Object::set(
            storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i as u32,
            (*DirectHandleVector_Object::op_index(&raw mut matching_sections, i as usize)).op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    JSObject::ValidateElements(isolate, Tagged_JSObject::new_JSArray(array_object.op_deref()));
    array_object
}

// Get the source position from a given function index and wire bytes offset
// (relative to the function entry).
pub unsafe fn GetSourcePosition(module: *const WasmModule, func_index: u32, byte_offset: u32) -> i32 {
    // Add the function's start offset to make a module-relative position.
    byte_offset.wrapping_add(GetWasmFunctionOffset(module, func_index) as u32) as i32
}

impl WasmModule {
    pub unsafe fn EstimateStoredSize(this: *const Self) -> usize {
        size_of::<Self>()
            .wrapping_add(ContentSize_TypeDefinition(&raw const (*this).types))
            .wrapping_add(ContentSize_CanonicalTypeIndex(&raw const (*this).isorecursive_canonical_type_ids))
            .wrapping_add(ContentSize_WasmFunction(&raw const (*this).functions))
            .wrapping_add(ContentSize_WasmGlobal(&raw const (*this).globals))
            .wrapping_add(ContentSize_WasmDataSegment(&raw const (*this).data_segments))
            .wrapping_add(ContentSize_WasmTable(&raw const (*this).tables))
            .wrapping_add(ContentSize_WasmMemory(&raw const (*this).memories))
            .wrapping_add(ContentSize_WasmImport(&raw const (*this).import_table))
            .wrapping_add(ContentSize_WasmExport(&raw const (*this).export_table))
            .wrapping_add(ContentSize_WasmTag(&raw const (*this).tags))
            .wrapping_add(ContentSize_WasmStringRefLiteral(&raw const (*this).stringref_literals))
            .wrapping_add(ContentSize_WasmElemSegment(&raw const (*this).elem_segments))
            .wrapping_add(ContentSize_u32_BranchHintMap_hash_u32(&raw const (*this).branch_hints))
            .wrapping_add(ContentSize_u32_CompilationPriority(&raw const (*this).compilation_priorities))
            .wrapping_add(ContentSize_u32_vector_pair_u32_u8(&raw const (*this).instruction_frequencies))
            .wrapping_add(ContentSize_u32_b01b(&raw const (*this).call_targets))
            .wrapping_add(ContentSize_pair_u32_u32(&raw const (*this).inst_traces))
    }
}

impl NameMap {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result = ContentSize_WireBytesRef(&raw const (*this).vector_);
        if (*this).map_.to_bool() {
            result =
                result.wrapping_add(ContentSize_u32_WireBytesRef((*this).map_.op_deref_map_u32_WireBytesRef_ptr_0()));
        }
        result
    }
}

impl LazilyGeneratedNames {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        NameMap::EstimateCurrentMemoryConsumption(&raw const (*this).function_names_)
    }
}

impl IndirectNameMap {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result = ContentSize_NameMap(&raw const (*this).vector_);
        for inner_map in rt::each(
            vector_NameMap::begin(&raw const (*this).vector_).__i_,
            vector_NameMap::end(&raw const (*this).vector_).__i_,
        ) {
            result = result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(inner_map));
        }
        if (*this).map_.to_bool() {
            result = result.wrapping_add(ContentSize_u32_NameMap((*this).map_.op_deref_map_u32_NameMap_ptr_0()));
            let range_2: *mut map_u32_NameMap = (*this).map_.op_deref_map_u32_NameMap_ptr_0();
            let mut begin_2 = map_u32_NameMap::begin(range_2);
            let end_2 = map_u32_NameMap::end(range_2);
            while op_ne___map_iterator_680d_ref(begin_2, end_2) {
                let parts: *const pair_const_u32_NameMap = __map_iterator_680d::op_deref(&raw const begin_2);
                let outer_index: *const u32 = get_0_const_u32_NameMap(parts);
                let inner_map: *const NameMap = get_1_const_u32_NameMap(parts);
                result = result.wrapping_add(NameMap::EstimateCurrentMemoryConsumption(inner_map));
                __map_iterator_680d::op_inc(&raw mut begin_2);
            }
        }
        result
    }
}

impl TypeFeedbackStorage {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        // Not including sizeof(TFS) because that's contained in sizeof(WasmModule).
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let mut result = ContentSize_u32_5487(&raw const (*this).feedback_for_function);
        let mut begin_1 = unordered_map_u32_FunctionTypeFeedback::begin(&raw const (*this).feedback_for_function);
        let end_1 = unordered_map_u32_FunctionTypeFeedback::end_const(&raw const (*this).feedback_for_function);
        while !op_eq___hash_map_const_iterator_0c72_ref(begin_1, end_1) {
            let parts: *const pair_const_u32_FunctionTypeFeedback = begin_1.op_deref();
            let func_idx: *const u32 = get_0_const_u32_FunctionTypeFeedback(parts);
            let feedback: *const FunctionTypeFeedback = get_1_const_u32_FunctionTypeFeedback(parts);
            result = result.wrapping_add(ContentSize_CallSiteFeedback(&raw const (*feedback).feedback_vector));
            result = result.wrapping_add(
                UniqueArray_u32::size(&raw const (*feedback).call_targets).wrapping_mul(size_of::<u32>()),
            );
            __hash_map_const_iterator_0c72::op_inc(&raw mut begin_1);
        }
        result = result.wrapping_add(ContentSize_u32_u32_hash_u32(&raw const (*this).deopt_count_for_function));
        // The size of {well_known_imports} can only be estimated at the WasmModule
        // level.
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"TypeFeedback: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

impl WasmModule {
    pub unsafe fn EstimateCurrentMemoryConsumption(this: *const Self) -> usize {
        let mut result = Self::EstimateStoredSize(this);
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).signature_storage_mutex));
            result = result.wrapping_add(WasmModuleSignatureStorage::TotalReservedSize(
                &raw const (*(this as *mut Self)).signature_storage,
            ));
        }
        result = result.wrapping_add(TypeFeedbackStorage::EstimateCurrentMemoryConsumption(
            &raw const (*(this as *mut Self)).type_feedback,
        ));
        // For type_feedback.well_known_imports:
        result =
            result.wrapping_add(((*this).num_imported_functions as usize).wrapping_mul(size_of::<WellKnownImport>()));
        result = result.wrapping_add(LazilyGeneratedNames::EstimateCurrentMemoryConsumption(
            &raw const (*(this as *mut Self)).lazily_generated_names,
        ));
        {
            let _compilation_hints_mutex_guard =
                rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).compilation_hints_mutex));
            result = result.wrapping_add(ContentSize_u32_hash_u32(&raw const (*(this as *mut Self)).marked_for_tierup));
            result = result.wrapping_add(ContentSize_u32_vector_u32_hash_u32(
                &raw const (*(this as *mut Self)).feedback_slots_to_wire_byte_offsets,
            ));
        }
        if (*v8_flags.p()).trace_wasm_offheap_memory.to_bool() {
            PrintF(c"WasmModule: %zu\n".as_ptr(), rt::va!(result));
        }
        result
    }
}

pub unsafe fn PrintSignature(mut buffer: Vector_i8, sig: *const CanonicalSig, delimiter: i8) -> usize {
    if buffer.empty() {
        return 0;
    }
    let old_size: usize = buffer.size();
    let append_char = PrintSignature_Lambda { buffer: &raw mut buffer };
    let range_1 = Signature_CanonicalValueType::parameters(sig as *const Signature_CanonicalValueType);
    for t in rt::values(range_1.begin(), range_1.end()) {
        PrintSignature_Lambda::call(&raw const append_char, t.base.short_name());
    }
    PrintSignature_Lambda::call(&raw const append_char, delimiter);
    let range_2 = Signature_CanonicalValueType::returns(sig as *const Signature_CanonicalValueType);
    for t in rt::values(range_2.begin(), range_2.end()) {
        PrintSignature_Lambda::call(&raw const append_char, t.base.short_name());
    }
    *buffer.op_index(0) = 0;
    old_size.wrapping_sub(buffer.size())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSignature_Lambda {
    pub buffer: *mut Vector_i8,
}

impl PrintSignature_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) {
        if (*(*this).buffer).size() == 1 {
            return;
        }
        *(*(*this).buffer).op_index(0) = c;
        Vector_i8::op_add_assign((*this).buffer, 1);
    }
}

pub unsafe fn JumpTableOffset(module: *const WasmModule, func_index: i32) -> i32 {
    JumpTableAssembler::JumpSlotIndexToOffset(declared_function_index(module, func_index) as u32) as i32
}

pub unsafe fn GetWireBytesHash(wire_bytes: Vector_const_u8) -> usize {
    StringHasher::HashSequentialString_i8(
        wire_bytes.begin() as *const i8,
        wire_bytes.size() as u32,
        HashSeed::Default_(),
        std::ptr::null_mut::<optional_bool>(),
    ) as usize
}

pub unsafe fn NumFeedbackSlots(module: *const WasmModule, func_index: i32) -> i32 {
    let _mutex_guard = rt::scoped(MutexGuard::new(&raw mut (*(module as *mut WasmModule)).type_feedback.mutex));
    let it = unordered_map_u32_FunctionTypeFeedback::find(
        &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
        &(func_index as u32),
    );
    if op_eq___hash_map_iterator_9441_ref(
        it,
        unordered_map_u32_FunctionTypeFeedback::end(
            &raw mut (*(module as *mut WasmModule)).type_feedback.feedback_for_function,
        ),
    ) {
        // The first slot is reserved for total invocation count.
        return FeedbackConstants::kHeaderSlots;
    }
    // The number of call instructions is capped by max function size.
    // The first slot is reserved for total invocation count.
    FeedbackConstants::kSlotsPerInstruction
        .wrapping_mul(UniqueArray_u32::size(&raw const (*it.op_arrow()).second.call_targets) as i32)
        .wrapping_add(FeedbackConstants::kHeaderSlots)
}

pub type AddressType = u8;
pub mod address_type {
    pub const kI32: u8 = 0;
    pub const kI64: u8 = 1;
}

#[inline]
pub unsafe fn AddressTypeToStr(address_type: AddressType) -> *const i8 {
    (if address_type == address_type::kI32 {
        c"i32".as_ptr() as *const [i8; 4]
    } else {
        c"i64".as_ptr() as *const [i8; 4]
    }) as *const i8
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, address_type: AddressType) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, AddressTypeToStr(address_type))
}

// Reference to a byte range in the wire bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesRef {
    pub offset_: u32,
    pub length_: u32,
}

impl WireBytesRef {
    #[inline]
    pub unsafe fn new() -> Self { Self { offset_: 0, length_: 0 } }

    #[inline]
    pub unsafe fn new_u32(offset: u32, length: u32) -> Self { Self { offset_: offset, length_: length } }

    #[inline]
    pub unsafe fn offset(self) -> u32 { self.offset_ }

    #[inline]
    pub unsafe fn length(self) -> u32 { self.length_ }

    #[inline]
    pub unsafe fn end_offset(self) -> u32 { self.offset_.wrapping_add(self.length_) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length_ == 0 }

    #[inline]
    pub unsafe fn is_set(self) -> bool { self.offset_ != 0 }
}

// Static representation of a wasm function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunction {
    pub sig: *const FunctionSig,
    pub func_index: u32,
    pub sig_index: ModuleTypeIndex,
    // TODO(clemensb): Should we add canonical_sig_id and canonical_sig?
    pub code: WireBytesRef,
    pub imported: bool,
    pub exported: bool,
    pub declared: bool,
    // TODO(jkummerow): Should we merge {sig_index} and {exact} into a
    // {ValueType} field?
    pub exact: bool,
}

impl WasmFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sig: std::ptr::null::<FunctionSig>(),
            func_index: 0,
            sig_index: ModuleTypeIndex { base: TypeIndex { index: 0 } },
            code: WireBytesRef::new(),
            imported: false,
            exported: false,
            declared: false,
            exact: false,
        }
    }
}

// Static representation of a wasm global variable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobal {
    pub type_: ValueType,
    pub mutability: bool,
    pub init: ConstantExpression,
    // Used for mutable imported globals. Stores the index into the instance's
    // `imported_mutable_globals_buffers` and `imported_mutable_globals_offsets`
    // arrays.
    pub mutable_imported_global_index: u32,
    pub shared: SharedFlag,
    pub imported: bool,
    pub exported: bool,
    pub initializer_ends_with_struct_new: bool,
}

impl WasmGlobal {
    // Used for non-imported or non-mutable globals: Index into the instance's
    // `tagged_globals_buffer` or `untagged_globals_buffer`.
    #[inline(always)]
    pub unsafe fn index_in_buffer(&self) -> *mut u32 { (&raw const *self as *mut u8).add(16) as *mut u32 }
}

// Static representation of a wasm tag type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTag {
    pub sig: *const FunctionSig,
    pub sig_index: ModuleTypeIndex,
}

impl WasmTag {
    #[inline]
    pub unsafe fn new(sig: *const FunctionSig, sig_index: ModuleTypeIndex) -> Self { Self { sig, sig_index } }

    #[inline]
    pub unsafe fn ToFunctionSig(self) -> *const FunctionSig { self.sig }
}

pub type BoundsCheckStrategy = i8;
pub const kTrapHandler: BoundsCheckStrategy = 0;
pub const kExplicitBoundsChecks: BoundsCheckStrategy = 1;
pub const kNoBoundsChecks: BoundsCheckStrategy = 2;

// Static representation of a wasm memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMemory {
    // Index into the memory table.
    pub index: u32,
    // Initial size of the memory in 64k pages.
    pub initial_pages: u32,
    // Maximum declared size of the memory in 64k pages. The actual memory size at
    // runtime is capped at {kV8MaxWasmMemory32Pages} / {kV8MaxWasmMemory64Pages}.
    pub maximum_pages: usize,
    pub is_shared: SharedFlag,
    pub has_maximum_pages: bool,
    pub address_type: AddressType,
    pub imported: bool,
    pub exported: bool,
    // Computed information, cached here for faster compilation.
    // Updated via {UpdateComputedInformation}.
    // Smallest size this memory can have at runtime, in bytes.
    pub min_memory_size: usize,
    // Largest size this memory can have at runtime (via declared maximum and
    // engine limits), in bytes.
    pub max_memory_size: usize,
    pub bounds_checks: BoundsCheckStrategy,
}

impl WasmMemory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            index: 0,
            initial_pages: 0,
            maximum_pages: 0,
            is_shared: SharedFlag::base_new_bool_ref_758fd(false),
            has_maximum_pages: false,
            address_type: address_type::kI32,
            imported: false,
            exported: false,
            min_memory_size: 0,
            max_memory_size: 0,
            bounds_checks: kExplicitBoundsChecks,
        }
    }

    #[inline]
    pub unsafe fn is_memory64(this: *const Self) -> bool { (*this).address_type == address_type::kI64 }

    #[inline]
    pub unsafe fn can_grow(this: *const Self) -> bool { (*this).initial_pages as usize != (*this).maximum_pages }

    #[inline]
    pub unsafe fn can_move(this: *const Self) -> bool {
        // Memories that can't grow have no reason to move.
        // Trap handler enabled memories never move.
        // Shared memories can only be grown in-place.
        Self::can_grow(this)
            && (*this).bounds_checks != kTrapHandler
            && !*SharedFlag::to_bool_ref(&raw const (*this).is_shared)
    }
}

// Static representation of a wasm literal stringref.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStringRefLiteral {
    pub source: WireBytesRef,
}

impl WasmStringRefLiteral {
    #[inline]
    pub unsafe fn new(source: WireBytesRef) -> Self { Self { source } }
}

// Static representation of a wasm data segment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDataSegment {
    pub active: bool,
    pub shared: SharedFlag,
    pub memory_index: u32,
    pub dest_addr: ConstantExpression,
    pub source: WireBytesRef,
}

impl WasmDataSegment {
    #[inline]
    pub unsafe fn new(
        is_active: bool,
        is_shared: SharedFlag,
        memory_index: u32,
        dest_addr: ConstantExpression,
        source: WireBytesRef,
    ) -> Self {
        Self { active: is_active, shared: is_shared, memory_index, dest_addr, source }
    }

    #[inline]
    pub unsafe fn PassiveForTesting() -> Self {
        Self::new(false, SharedFlag::base_new_bool_ref_758fd(false), 0, ConstantExpression::new(), WireBytesRef::new())
    }
}

// Static representation of wasm element segment (table initializer).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmElemSegment {
    pub status: WasmElemSegment_Status,
    pub shared: SharedFlag,
    pub type_: ValueType,
    pub table_index: u32,
    pub offset: ConstantExpression,
    pub element_type: WasmElemSegment_ElementType,
    pub element_count: u32,
    pub elements_wire_bytes_offset: u32,
}

pub type WasmElemSegment_Status = u32;
impl WasmElemSegment {
    pub const kStatusActive: WasmElemSegment_Status = 0;
    pub const kStatusPassive: WasmElemSegment_Status = 1;
    pub const kStatusDeclarative: WasmElemSegment_Status = 2;
}

pub type WasmElemSegment_ElementType = u32;
impl WasmElemSegment {
    pub const kFunctionIndexElements: WasmElemSegment_ElementType = 0;
    pub const kExpressionElements: WasmElemSegment_ElementType = 1;

    // Construct an active segment.
    #[inline]
    pub unsafe fn new_SharedFlag(
        shared: SharedFlag,
        type_: ValueType,
        table_index: u32,
        offset: ConstantExpression,
        element_type: WasmElemSegment_ElementType,
        element_count: u32,
        elements_wire_bytes_offset: u32,
    ) -> Self {
        Self {
            status: Self::kStatusActive,
            shared,
            type_,
            table_index,
            offset,
            element_type,
            element_count,
            elements_wire_bytes_offset,
        }
    }

    // Construct a passive or declarative segment, which has no table index or
    // offset.
    #[inline]
    pub unsafe fn new_Status(
        status: WasmElemSegment_Status,
        shared: SharedFlag,
        type_: ValueType,
        element_type: WasmElemSegment_ElementType,
        element_count: u32,
        elements_wire_bytes_offset: u32,
    ) -> Self {
        Self {
            status,
            shared,
            type_,
            table_index: 0,
            offset: ConstantExpression::new(),
            element_type,
            element_count,
            elements_wire_bytes_offset,
        }
    }

    // Default constructor. Constucts an invalid segment.
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            status: Self::kStatusActive,
            shared: SharedFlag::base_new_bool_ref_758fd(false),
            type_: kWasmBottom.base.to_ValueType(),
            table_index: 0,
            offset: ConstantExpression::new(),
            element_type: Self::kFunctionIndexElements,
            element_count: 0,
            elements_wire_bytes_offset: 0,
        }
    }
}

// Static representation of a wasm import.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImport {
    pub module_name: WireBytesRef,
    pub field_name: WireBytesRef,
    pub kind: ImportExportKindCode,
    pub index: u32,
}

// Static representation of a wasm export.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExport {
    pub name: WireBytesRef,
    pub kind: ImportExportKindCode,
    pub index: u32,
}

// Uses a map as backing storage when sparsely, or a vector when densely
// populated. Requires {Value} to implement `bool is_set()` to identify
// uninitialized objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndirectNameMap {
    pub mode_: IndirectNameMap_Mode,
    pub vector_: vector_NameMap,
    pub map_: unique_ptr_map_u32_NameMap,
}

impl IndirectNameMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_map_u32_NameMap::dtor(&raw mut (*this).map_);
        vector_NameMap::dtor(&raw mut (*this).vector_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameMap {
    pub mode_: NameMap_Mode,
    pub vector_: vector_WireBytesRef,
    pub map_: unique_ptr_map_u32_WireBytesRef,
}

impl rt::Destroy for NameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameMap) { NameMap::dtor(this) }
}

impl NameMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_map_u32_WireBytesRef::dtor(&raw mut (*this).map_);
        vector_WireBytesRef::dtor(&raw mut (*this).vector_);
    }
}

impl IndirectNameMap {
    // The technical limitation here is that index+1 must not overflow. Since
    // we have significantly lower maximums on anything that can be named,
    // we can have a tighter limit here to reject useless entries early.
    pub const kMaxKey: u32 = 10_000_000;
}

impl NameMap {
    pub const kMaxKey: u32 = 10_000_000;
}

impl IndirectNameMap {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mode_: Self::kInitializing,
            vector_: vector_NameMap::new(),
            map_: unique_ptr_map_u32_NameMap::new_default_delete_map_u32_NameMap_0({
                let p_1 = rt::operator_new(size_of::<map_u32_NameMap>()) as *mut map_u32_NameMap;
                map_u32_NameMap::ctor(p_1);
                p_1
            }),
        }
    }
}

impl NameMap {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mode_: Self::kInitializing,
            vector_: vector_WireBytesRef::new(),
            map_: unique_ptr_map_u32_WireBytesRef::new_4a05({
                let p_1 = rt::operator_new(size_of::<map_u32_WireBytesRef>()) as *mut map_u32_WireBytesRef;
                map_u32_WireBytesRef::ctor(p_1);
                p_1
            }),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).mode_ = Self::kInitializing;
        (*this).vector_ = vector_WireBytesRef::new();
        (*this).map_ = unique_ptr_map_u32_WireBytesRef::new_3fb8();
        Self::op_assign(this, other);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).mode_ = (*other).mode_;
        vector_WireBytesRef::swap(&raw mut (*this).vector_, &raw mut (*other).vector_);
        unique_ptr_map_u32_WireBytesRef::swap(&raw mut (*this).map_, &raw mut (*other).map_);
        this
    }
}

impl IndirectNameMap {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { (*this).mode_ as i32 != Self::kInitializing as i32 }
}

impl NameMap {
    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { (*this).mode_ as i32 != Self::kInitializing as i32 }

    #[inline]
    pub unsafe fn Put(this: *mut Self, key: u32, value: WireBytesRef) {
        map_u32_WireBytesRef::insert_pair_u32_WireBytesRef_0(
            (*this).map_.op_arrow(),
            &mut make_pair_u32_ref_WireBytesRef_ref(key, value),
        );
    }
}

impl IndirectNameMap {
    #[inline]
    pub unsafe fn Put(this: *mut Self, key: u32, value: *mut NameMap) {
        {
            rt::temp!(t_1, pair_u32_NameMap);
            map_u32_NameMap::insert_pair_u32_NameMap_0((*this).map_.op_arrow(), {
                make_pair_u32_ref_NameMap(t_1.p(), key, value);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn Get(this: *const Self, key: u32) -> *const NameMap {
        if (*this).mode_ as i32 == Self::kDense as i32 {
            if key as usize >= vector_NameMap::size(&raw const (*this).vector_) {
                return std::ptr::null::<NameMap>();
            }
            if !NameMap::is_set(vector_NameMap::op_index_const(&raw const (*this).vector_, key as usize)) {
                return std::ptr::null::<NameMap>();
            }
            vector_NameMap::op_index_const(&raw const (*this).vector_, key as usize)
        } else {
            let it = map_u32_NameMap::find((*this).map_.op_arrow(), &raw const key);
            if op_eq___map_iterator_680d_ref(it, map_u32_NameMap::end((*this).map_.op_arrow())) {
                return std::ptr::null::<NameMap>();
            }
            &raw const (*__map_iterator_680d::op_arrow(&raw const it)).second
        }
    }
}

impl NameMap {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: u32) -> *const WireBytesRef {
        if (*this).mode_ as i32 == Self::kDense as i32 {
            if key as usize >= vector_WireBytesRef::size(&raw const (*this).vector_) {
                return std::ptr::null::<WireBytesRef>();
            }
            if !(*vector_WireBytesRef::op_index_const(&raw const (*this).vector_, key as usize)).is_set() {
                return std::ptr::null::<WireBytesRef>();
            }
            vector_WireBytesRef::op_index_const(&raw const (*this).vector_, key as usize)
        } else {
            let it = map_u32_WireBytesRef::find((*this).map_.op_arrow(), &raw const key);
            if op_eq___map_iterator_122f_ref(it, map_u32_WireBytesRef::end((*this).map_.op_arrow())) {
                return std::ptr::null::<WireBytesRef>();
            }
            &raw const (*__map_iterator_122f::op_arrow(&raw const it)).second
        }
    }

    #[inline]
    pub unsafe fn Has(this: *const Self, key: u32) -> bool {
        if (*this).mode_ as i32 == Self::kDense as i32 {
            (key as usize) < vector_WireBytesRef::size(&raw const (*this).vector_)
                && (*vector_WireBytesRef::op_index_const(&raw const (*this).vector_, key as usize)).is_set()
        } else {
            op_ne___map_iterator_122f_ref(
                map_u32_WireBytesRef::find((*this).map_.op_arrow(), &raw const key),
                map_u32_WireBytesRef::end((*this).map_.op_arrow()),
            )
        }
    }
}

impl IndirectNameMap {
    pub const kLoadFactor: u32 = 4;
}

impl NameMap {
    pub const kLoadFactor: u32 = 4;
}

pub type IndirectNameMap_Mode = u32;
impl IndirectNameMap {
    pub const kDense: IndirectNameMap_Mode = 0;
    pub const kSparse: IndirectNameMap_Mode = 1;
    pub const kInitializing: IndirectNameMap_Mode = 2;
}

pub type NameMap_Mode = u32;
impl NameMap {
    pub const kDense: NameMap_Mode = 0;
    pub const kSparse: NameMap_Mode = 1;
    pub const kInitializing: NameMap_Mode = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazilyGeneratedNames {
    // Lazy loading must guard against concurrent modifications from multiple
    // {WasmModuleObject}s.
    pub mutex_: Mutex,
    pub has_functions_: bool,
    pub function_names_: NameMap,
}

impl LazilyGeneratedNames {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).has_functions_ = false;
        (*this).function_names_ = NameMap::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NameMap::dtor(&raw mut (*this).function_names_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeDefinition {
    pub function_sig: *const FunctionSig,
    pub supertype: ModuleTypeIndex,
    pub descriptor: ModuleTypeIndex,
    pub describes: ModuleTypeIndex,
    pub kind: TypeDefinition_Kind,
    pub is_final: bool,
    pub is_shared: SharedFlag,
    pub subtyping_depth: u8,
}

impl TypeDefinition {
    #[inline(always)]
    pub unsafe fn struct_type(&self) -> *mut *const StructType { &raw const *self as *mut *const StructType }

    #[inline(always)]
    pub unsafe fn array_type(&self) -> *mut *const ArrayType { &raw const *self as *mut *const ArrayType }

    #[inline(always)]
    pub unsafe fn cont_type(&self) -> *mut *const ContType { &raw const *self as *mut *const ContType }
}

pub type TypeDefinition_Kind = i8;
impl TypeDefinition {
    pub const kFunction: TypeDefinition_Kind = ref_type_kind::kFunction as i8;
    pub const kStruct: TypeDefinition_Kind = ref_type_kind::kStruct as i8;
    pub const kArray: TypeDefinition_Kind = ref_type_kind::kArray as i8;
    pub const kCont: TypeDefinition_Kind = ref_type_kind::kCont as i8;

    #[inline]
    pub unsafe fn new_FunctionSig_ptr(
        sig: *const FunctionSig,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        Self {
            function_sig: sig,
            supertype,
            descriptor: kNoType,
            describes: kNoType,
            kind: Self::kFunction,
            is_final,
            is_shared,
            subtyping_depth: 0,
        }
    }

    #[inline]
    pub unsafe fn new_StructType_ptr(
        type_: *const StructType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<FunctionSig>(),
            supertype,
            descriptor: kNoType,
            describes: kNoType,
            kind: Self::kStruct,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.struct_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new_ArrayType_ptr(
        type_: *const ArrayType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<FunctionSig>(),
            supertype,
            descriptor: kNoType,
            describes: kNoType,
            kind: Self::kArray,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.array_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new_ContType_ptr(
        type_: *const ContType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) -> Self {
        let mut this = Self {
            function_sig: std::ptr::null::<FunctionSig>(),
            supertype,
            descriptor: kNoType,
            describes: kNoType,
            kind: Self::kCont,
            is_final,
            is_shared,
            subtyping_depth: 0,
        };
        *this.cont_type() = type_;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            function_sig: std::ptr::null::<FunctionSig>(),
            supertype: kNoSuperType,
            descriptor: kNoType,
            describes: kNoType,
            kind: Self::kFunction,
            is_final: false,
            is_shared: SharedFlag::base_new_bool_ref_758fd(false),
            subtyping_depth: 0,
        }
    }

    #[inline]
    pub unsafe fn has_descriptor(this: *const Self) -> bool { (*this).descriptor.base.valid() }

    #[inline]
    pub unsafe fn is_descriptor(this: *const Self) -> bool { (*this).describes.base.valid() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDebugSymbols {
    pub type_: WasmDebugSymbols_Type,
    pub external_url: WireBytesRef,
}

pub type WasmDebugSymbols_Type = u32;
impl WasmDebugSymbols {
    pub const SourceMap: WasmDebugSymbols_Type = 0;
    pub const EmbeddedDWARF: WasmDebugSymbols_Type = 1;
    pub const ExternalDWARF: WasmDebugSymbols_Type = 2;
    pub const None_: WasmDebugSymbols_Type = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteFeedback {
    pub index_or_count_: i32,
    pub has_non_inlineable_targets_: bool,
    pub is_megamorphic_: bool,
    pub frequency_or_ool_: isize,
}

impl rt::Destroy for CallSiteFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallSiteFeedback) { CallSiteFeedback::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallSiteFeedback_PolymorphicCase {
    pub function_index: i32,
    pub absolute_call_frequency: i32,
}

impl CallSiteFeedback {
    #[inline]
    pub unsafe fn CreateMegamorphic(ret: *mut Self) {
        *ret = Self::new();
        let _feedback = rt::guard(ret);
        (*ret).is_megamorphic_ = true;
        _feedback.forget();
    }

    // Regular constructor: uninitialized/unknown, monomorphic, or
    // polymorphic.
    #[inline]
    pub unsafe fn new() -> Self {
        Self { index_or_count_: -1, has_non_inlineable_targets_: false, is_megamorphic_: false, frequency_or_ool_: 0 }
    }

    #[inline]
    pub unsafe fn new_i32(function_index: i32, call_count: i32) -> Self {
        Self {
            index_or_count_: function_index,
            has_non_inlineable_targets_: false,
            is_megamorphic_: false,
            frequency_or_ool_: call_count as isize,
        }
    }

    #[inline]
    pub unsafe fn new_PolymorphicCase_ptr(
        polymorphic_cases: *mut CallSiteFeedback_PolymorphicCase,
        num_cases: i32,
    ) -> Self {
        Self {
            index_or_count_: num_cases.wrapping_neg(),
            has_non_inlineable_targets_: false,
            is_megamorphic_: false,
            frequency_or_ool_: polymorphic_cases as usize as isize,
        }
    }

    #[inline]
    pub unsafe fn wasm_op_assign_CallSiteFeedback_ref_9257e(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).index_or_count_ = (*other).index_or_count_;
        if Self::is_polymorphic(other) {
            let num_cases = Self::num_cases(other);
            let polymorphic =
                rt::operator_new(rt::array_size::<CallSiteFeedback_PolymorphicCase>(num_cases as usize, 0))
                    as *mut CallSiteFeedback_PolymorphicCase;
            for i in 0..num_cases {
                (*polymorphic.offset(i as isize)).function_index = Self::function_index(other, i);
                (*polymorphic.offset(i as isize)).absolute_call_frequency = Self::call_count(other, i);
            }
            (*this).frequency_or_ool_ = polymorphic as usize as isize;
        } else {
            (*this).frequency_or_ool_ = (*other).frequency_or_ool_;
        }
        (*this).has_non_inlineable_targets_ = (*other).has_non_inlineable_targets_;
        (*this).is_megamorphic_ = (*other).is_megamorphic_;
        this
    }

    #[inline]
    pub unsafe fn wasm_op_assign_CallSiteFeedback_ref_0ab5a(this: *mut Self, other: *mut Self) -> *mut Self {
        if this != other {
            (*this).index_or_count_ = (*other).index_or_count_;
            (*this).frequency_or_ool_ = (*other).frequency_or_ool_;
            (*other).frequency_or_ool_ = 0;
        }
        (*this).has_non_inlineable_targets_ = (*other).has_non_inlineable_targets_;
        (*this).is_megamorphic_ = (*other).is_megamorphic_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::is_polymorphic(this) {
            let p_1 = Self::polymorphic_storage(this) as *mut CallSiteFeedback_PolymorphicCase;
            if !p_1.is_null() {
                rt::operator_delete(p_1 as *mut rt::c_void);
            }
        }
    }

    #[inline]
    pub unsafe fn num_cases(this: *const Self) -> i32 {
        if Self::is_monomorphic(this) {
            return 1;
        }
        if Self::is_invalid(this) || Self::is_megamorphic(this) {
            return 0;
        }
        (*this).index_or_count_.wrapping_neg()
    }

    #[inline]
    pub unsafe fn function_index(this: *const Self, i: i32) -> i32 {
        if Self::is_monomorphic(this) {
            return (*this).index_or_count_;
        }
        (*Self::polymorphic_storage(this).offset(i as isize)).function_index
    }

    // The call count of the function at this particular call site.
    #[inline]
    pub unsafe fn call_count(this: *const Self, i: i32) -> i32 {
        if Self::is_monomorphic(this) {
            return (*this).frequency_or_ool_ as i32;
        }
        (*Self::polymorphic_storage(this).offset(i as isize)).absolute_call_frequency
    }

    #[inline]
    pub unsafe fn has_non_inlineable_targets(this: *const Self) -> bool { (*this).has_non_inlineable_targets_ }

    #[inline]
    pub unsafe fn set_has_non_inlineable_targets(this: *mut Self, has_non_inlineable_targets: bool) {
        (*this).has_non_inlineable_targets_ = has_non_inlineable_targets;
    }

    #[inline]
    pub unsafe fn is_megamorphic(this: *const Self) -> bool { (*this).is_megamorphic_ }

    #[inline]
    pub unsafe fn is_monomorphic(this: *const Self) -> bool { (*this).index_or_count_ >= 0 }

    #[inline]
    pub unsafe fn is_polymorphic(this: *const Self) -> bool { (*this).index_or_count_ <= -2 }

    #[inline]
    pub unsafe fn is_invalid(this: *const Self) -> bool { (*this).index_or_count_ == -1 && !(*this).is_megamorphic_ }

    #[inline]
    pub unsafe fn polymorphic_storage(this: *const Self) -> *const CallSiteFeedback_PolymorphicCase {
        (*this).frequency_or_ool_ as usize as *mut CallSiteFeedback_PolymorphicCase
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTypeFeedback {
    // {feedback_vector} is computed from {call_targets} and the instance-specific
    // feedback vector by {TransitiveTypeFeedbackProcessor}.
    pub feedback_vector: UniqueArray_CallSiteFeedback,
    // {call_targets} has one entry per "call", "call_indirect", and "call_ref" in
    // the function.
    // For "call", it holds the index of the called function, for "call_indirect"
    // and "call_ref" the value will be a sentinel {kCallIndirect} / {kCallRef}.
    pub call_targets: UniqueArray_u32,
    // The number of times this function was invoked.
    pub num_invocations: i32,
    // {tierup_priority} is updated and used when triggering tier-up.
    // TODO(clemensb): This does not belong here; find a better place.
    pub tierup_priority: i32,
    pub bits: u32,
}

impl FunctionTypeFeedback {
    // The size of the stack frame in liftoff in bytes.
    #[inline(always)]
    pub unsafe fn liftoff_frame_size(&self) -> u32 { rt::bits_get(&raw const self.bits, 0, 31) as u32 }

    #[inline(always)]
    pub unsafe fn set_liftoff_frame_size(&mut self, value: u32) {
        rt::bits_set(&raw mut self.bits, 0, 31, value as u32)
    }

    // Flag whether the cached {feedback_vector} has to be reprocessed as the data
    // is outdated (signaled by a deopt).
    // This is set by the deoptimizer, so that the next tierup trigger performs
    // the reprocessing. The deoptimizer can't update the cached data, as the new
    // feedback (which caused the deopt) hasn't been processed yet and processing
    // it can trigger allocations. After returning to liftoff, the feedback is
    // updated (which is guaranteed to happen before the next tierup trigger).
    #[inline(always)]
    pub unsafe fn needs_reprocessing_after_deopt(&self) -> bool { rt::bits_get(&raw const self.bits, 31, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_reprocessing_after_deopt(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 31, 1, value as u32)
    }
}

impl rt::Destroy for FunctionTypeFeedback {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTypeFeedback) { FunctionTypeFeedback::dtor(this) }
}

impl FunctionTypeFeedback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            feedback_vector: UniqueArray_CallSiteFeedback::new(),
            call_targets: UniqueArray_u32::new(),
            num_invocations: 0,
            tierup_priority: 0,
            bits: 0,
        };
        this.set_liftoff_frame_size(Self::kUninitializedLiftoffFrameSize);
        this
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        UniqueArray_CallSiteFeedback::ctor_CallSiteFeedback(
            &raw mut (*this).feedback_vector,
            &raw mut (*p1).feedback_vector,
        );
        UniqueArray_u32::ctor_u32(&raw mut (*this).call_targets, &raw mut (*p1).call_targets);
        (*this).num_invocations = (*p1).num_invocations;
        (*this).tierup_priority = (*p1).tierup_priority;
        (*this).bits = 0;
        (*this).set_liftoff_frame_size((*p1).liftoff_frame_size());
        (*this).set_needs_reprocessing_after_deopt((*p1).needs_reprocessing_after_deopt());
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray_u32::dtor(&raw mut (*this).call_targets);
        UniqueArray_CallSiteFeedback::dtor(&raw mut (*this).feedback_vector);
    }

    pub const kUninitializedLiftoffFrameSize: u32 = 1;

    pub const kCallRef: u32 = 0xFFFFFFFF;
}

pub static FunctionTypeFeedback_kCallRef_: rt::Const<u32> = rt::Const::new(FunctionTypeFeedback::kCallRef);

impl FunctionTypeFeedback {
    pub const kCallIndirect: u32 = Self::kCallRef - 1;
}

pub static FunctionTypeFeedback_kCallIndirect_: rt::Const<u32> = rt::Const::new(FunctionTypeFeedback::kCallIndirect);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeFeedbackStorage {
    pub feedback_for_function: unordered_map_u32_FunctionTypeFeedback,
    pub deopt_count_for_function: unordered_map_u32_u32,
    // Accesses to {feedback_for_function} and {deopt_count_for_function} are
    // guarded by this mutex. Multiple reads are allowed (shared lock), but only
    // exclusive writes. Currently known users of the mutex are:
    // - LiftoffCompiler: writes {call_targets}.
    // - TransitiveTypeFeedbackProcessor: reads {call_targets},
    //   writes {feedback_vector}, reads {feedback_vector.size()}.
    // - TriggerTierUp: increments {tierup_priority}.
    // - WasmGraphBuilder: reads {feedback_vector}.
    // - Feedback vector allocation: reads {call_targets.size()}.
    // - PGO ProfileGenerator: reads everything.
    // - PGO deserializer: writes everything, currently not locked, relies on
    //   being called before multi-threading enters the picture.
    // - Deoptimizer: sets needs_reprocessing_after_deopt.
    pub mutex: Mutex,
    pub well_known_imports: WellKnownImportsList,
}

impl TypeFeedbackStorage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).feedback_for_function = unordered_map_u32_FunctionTypeFeedback::new();
        (*this).deopt_count_for_function = unordered_map_u32_u32::new();
        Mutex::ctor(&raw mut (*this).mutex);
        (*this).well_known_imports = WellKnownImportsList::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WellKnownImportsList::dtor(&raw mut (*this).well_known_imports);
        Mutex::dtor(&raw mut (*this).mutex);
        unordered_map_u32_u32::dtor(&raw mut (*this).deopt_count_for_function);
        unordered_map_u32_FunctionTypeFeedback::dtor(&raw mut (*this).feedback_for_function);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTable {
    pub type_: ValueType,
    pub initial_size: u32,
    // The declared maximum size; at runtime the actual size is limited to a
    // 32-bit value (kV8MaxWasmTableSize).
    pub maximum_size: usize,
    pub has_maximum_size: bool,
    pub address_type: AddressType,
    pub shared: SharedFlag,
    pub imported: bool,
    pub exported: bool,
    pub initial_value: ConstantExpression,
}

impl WasmTable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: kWasmVoid.base.to_ValueType(),
            initial_size: 0,
            maximum_size: 0,
            has_maximum_size: false,
            address_type: address_type::kI32,
            shared: SharedFlag::base_new_bool_ref_758fd(false),
            imported: false,
            exported: false,
            initial_value: ConstantExpression::new(),
        }
    }

    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { (*this).address_type == address_type::kI64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationPriority {
    pub compilation_priority: u32,
    pub optimization_priority: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallTarget {
    pub function_index: u32,
    pub call_frequency_percent: u32,
}

impl CallTarget {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.function_index == other.function_index && self.call_frequency_percent == other.call_frequency_percent
    }
}

// WasmModuleSignatureStorage provides a minimal allocator interface.
// Allocations never move, i.e. pointers stay stable.
// This is similar to a Zone, but tuned for long-time storage (less memory
// overhead).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSignatureStorage {
    pub storage_: vector_vector_u8,
}

impl WasmModuleSignatureStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_vector_u8::dtor(&raw mut (*this).storage_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { storage_: vector_vector_u8::new() } }

    // Move assignment / construction is needed for tests which internally
    // construct a WasmModule and then pass out e.g. a signature pointer plus the
    // storage.
    #[inline]
    pub unsafe fn new_WasmModuleSignatureStorage_ref(p1: *mut Self) -> Self {
        Self { storage_: vector_vector_u8::new_vector_vector_u8_ref(&raw mut (*p1).storage_) }
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        if vector_vector_u8::empty(&raw const (*this).storage_) {
            return Self::ExpandAndAllocate(this, length, align);
        }
        let last = vector_vector_u8::back(&raw mut (*this).storage_);
        let last_size = vector_u8::size(last);
        let ptr: *mut u8 = vector_u8::data(last).add(last_size);
        let padding: usize = (ptr as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        if vector_u8::capacity(last).wrapping_sub(last_size) < length.wrapping_add(padding) {
            return Self::ExpandAndAllocate(this, length, align);
        }
        Self::AllocateUnchecked(this, length, align)
    }

    #[inline(always)]
    pub unsafe fn AllocateUnchecked(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        let last = vector_vector_u8::back(&raw mut (*this).storage_);
        let last_size = vector_u8::size(last);
        let ptr: *mut u8 = vector_u8::data(last).add(last_size);
        let padding: usize = (ptr as usize as isize).wrapping_neg() as usize & align.wrapping_sub(1);
        vector_u8::resize(last, last_size.wrapping_add(length).wrapping_add(padding));
        ptr.add(padding)
    }

    #[inline]
    pub unsafe fn AllocateArray_bool(this: *mut Self, count: usize) -> *mut bool {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<bool>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<bool>()), align_of::<bool>()) as *mut bool
    }

    #[inline]
    pub unsafe fn AllocateArray_u32(this: *mut Self, count: usize) -> *mut u32 {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<u32>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<u32>()), align_of::<u32>()) as *mut u32
    }

    #[inline]
    pub unsafe fn AllocateArray_ArrayType(this: *mut Self, count: usize) -> *mut ArrayType {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<ArrayType>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<ArrayType>()), align_of::<ArrayType>()) as *mut ArrayType
    }

    #[inline]
    pub unsafe fn AllocateArray_ContType(this: *mut Self, count: usize) -> *mut ContType {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<ContType>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<ContType>()), align_of::<ContType>()) as *mut ContType
    }

    #[inline]
    pub unsafe fn AllocateArray_StructType(this: *mut Self, count: usize) -> *mut StructType {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<StructType>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<StructType>()), align_of::<StructType>()) as *mut StructType
    }

    #[inline]
    pub unsafe fn AllocateArray_ValueType(this: *mut Self, count: usize) -> *mut ValueType {
        let _cmp = CmpLEImpl_usize_usize(count, usize::MAX / size_of::<ValueType>());
        rt::check!(_cmp, V8_Fatal, c"count <= std::numeric_limits<size_t>::max() / sizeof(T)");
        Self::Allocate(this, count.wrapping_mul(size_of::<ValueType>()), align_of::<ValueType>()) as *mut ValueType
    }

    #[inline]
    pub unsafe fn New_ArrayType_d5cc(
        this: *mut Self,
        args: *mut ValueType,
        args_2: *mut bool,
        args_3: *mut SharedFlag,
    ) -> *mut ArrayType {
        let memory = Self::AllocateArray_ArrayType(this, 1);
        rt::new_at(
            ZoneObject::op_new(size_of::<ArrayType>(), memory as *mut rt::c_void) as *mut ArrayType,
            ArrayType::new(*args, *args_2, *args_3),
        )
    }

    #[inline]
    pub unsafe fn New_ContType_ModuleTypeIndex(this: *mut Self, args: *mut ModuleTypeIndex) -> *mut ContType {
        let memory = Self::AllocateArray_ContType(this, 1);
        rt::new_at(
            ZoneObject::op_new(size_of::<ContType>(), memory as *mut rt::c_void) as *mut ContType,
            ContType::new(*args),
        )
    }

    #[inline]
    pub unsafe fn New_StructType_b5f5(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut u32,
        args_3: *mut *mut ValueType,
        args_4: *mut *mut bool,
        args_5: *mut bool,
        args_6: *mut SharedFlag,
    ) -> *mut StructType {
        let memory = Self::AllocateArray_StructType(this, 1);
        rt::new_at(
            ZoneObject::op_new(size_of::<StructType>(), memory as *mut rt::c_void) as *mut StructType,
            StructType::new(*args, *args_2, *args_3, *args_4, *args_5, *args_6),
        )
    }

    #[inline]
    pub unsafe fn TotalReservedSize(this: *const Self) -> usize {
        let mut size: usize = 0;
        for vec in rt::each(
            vector_vector_u8::begin_const(&raw const (*this).storage_).__i_,
            vector_vector_u8::end_const(&raw const (*this).storage_).__i_,
        ) {
            size = size.wrapping_add(size_of::<vector_u8>().wrapping_add(vector_u8::capacity(vec)));
        }
        size
    }

    #[inline(never)]
    pub unsafe fn ExpandAndAllocate(this: *mut Self, length: usize, align: usize) -> *mut u8 {
        Self::AllocateMoreStorage(this, length.wrapping_add(align).wrapping_sub(1));
        Self::AllocateUnchecked(this, length, align)
    }

    #[inline(never)]
    pub unsafe fn AllocateMoreStorage(this: *mut Self, min_length: usize) {
        let new_length: usize = min_length.max(if vector_vector_u8::empty(&raw const (*this).storage_) {
            4 * (size_of::<FunctionSig>() + 4)
        } else {
            vector_u8::capacity(vector_vector_u8::back(&raw mut (*this).storage_))
        });
        let mut new_storage = vector_u8::new();
        let _new_storage = rt::guard(&raw mut new_storage);
        vector_u8::reserve(&raw mut new_storage, new_length);
        vector_vector_u8::push_back(&raw mut (*this).storage_, &raw mut new_storage);
    }
}

// Static representation of a module.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModule {
    // ================ Fields ===================================================
    // The signature storage is also used to store the signatures of C++ functions
    // called with the V8 fast API. These signatures are added during
    // instantiation, so the `signature_storage` may be changed even when the
    // `WasmModule` is already `const`.
    // Accesses *after decoding* are synchronized via `signature_storage_mutex`.
    pub signature_storage: WasmModuleSignatureStorage,
    pub signature_storage_mutex: Mutex,
    pub start_function_index: i32,
    // Size of the buffer required for all globals that are not imported and
    // mutable.
    pub untagged_globals_buffer_size: u32,
    pub tagged_globals_buffer_size: u32,
    pub num_imported_globals: u32,
    pub num_imported_mutable_globals: u32,
    pub num_imported_functions: u32,
    pub num_imported_tables: u32,
    pub num_imported_tags: u32,
    pub num_declared_functions: u32,
    // This field is updated when decoding the functions. At this point in time
    // with streaming compilation there can already be background threads running
    // turbofan compilations which will read this to decide on inlining budgets.
    // This can only happen with eager compilation as code execution only starts
    // after the module has been fully decoded and therefore it does not affect
    // production configurations.
    pub num_small_functions: atomic_u32,
    pub num_exported_functions: u32,
    pub num_declared_data_segments: u32,
    // Position and size of the code section (payload only, i.e. without section
    // ID and length).
    pub code: WireBytesRef,
    pub name: WireBytesRef,
    // Position and size of the name section (payload only, i.e. without section
    // ID and length).
    pub name_section: WireBytesRef,
    // Set by the singleton TypeNamesProvider to avoid duplicate work.
    pub canonical_typenames_decoded: atomic_bool,
    // Set to true if this module has wasm-gc types in its type section.
    pub is_wasm_gc: bool,
    // Set to true if this module has any shared elements other than memories.
    pub has_shared_part: bool,
    pub types: vector_TypeDefinition,
    // Maps each type index to its global (cross-module) canonical index as per
    // isorecursive type canonicalization.
    pub isorecursive_canonical_type_ids: vector_CanonicalTypeIndex,
    pub functions: vector_WasmFunction,
    pub globals: vector_WasmGlobal,
    pub data_segments: vector_WasmDataSegment,
    pub tables: vector_WasmTable,
    pub memories: vector_WasmMemory,
    pub import_table: vector_WasmImport,
    pub export_table: vector_WasmExport,
    pub tags: vector_WasmTag,
    pub stringref_literals: vector_WasmStringRefLiteral,
    pub elem_segments: vector_WasmElemSegment,
    pub branch_hints: BranchHintInfo,
    pub compilation_priorities: CompilationPriorities,
    pub instruction_frequencies: map_u32_vector_pair_u32_u8,
    pub call_targets: map_u32_8547,
    // Protects the two fields below. Always lock this mutex before
    // `type_feedback.mutex` to avoid deadlocks.
    pub compilation_hints_mutex: Mutex,
    // When --wasm-generate-compilation-hints, we do not trigger tierup, so we
    // need to know which functions would have been tiered up to mark them for
    // optimization in the generated compilation hints.
    pub marked_for_tierup: unordered_set_u32,
    // When --wasm-generate-compilation-hints, we need to map feedback slots to
    // offsets in the wire bytes to generate compilation hints. The key in the map
    // is the function index. The index into the vector is the feedback slot
    // index.
    pub feedback_slots_to_wire_byte_offsets: unordered_map_u32_vector_u32,
    // Pairs of module offsets and mark id.
    pub inst_traces: vector_pair_u32_u32,
    // TODO(jkummerow): Rename.
    pub type_feedback: TypeFeedbackStorage,
    pub lazily_generated_names: LazilyGeneratedNames,
    pub debug_symbols: array_WasmDebugSymbols_3,
    pub build_id: WireBytesRef,
}

impl rt::Destroy for WasmModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModule) { WasmModule::dtor(this) }
}

impl WasmModule {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LazilyGeneratedNames::dtor(&raw mut (*this).lazily_generated_names);
        TypeFeedbackStorage::dtor(&raw mut (*this).type_feedback);
        vector_pair_u32_u32::dtor(&raw mut (*this).inst_traces);
        unordered_map_u32_vector_u32::dtor(&raw mut (*this).feedback_slots_to_wire_byte_offsets);
        unordered_set_u32::dtor(&raw mut (*this).marked_for_tierup);
        Mutex::dtor(&raw mut (*this).compilation_hints_mutex);
        map_u32_8547::dtor(&raw mut (*this).call_targets);
        map_u32_vector_pair_u32_u8::dtor(&raw mut (*this).instruction_frequencies);
        CompilationPriorities::dtor(&raw mut (*this).compilation_priorities);
        BranchHintInfo::dtor(&raw mut (*this).branch_hints);
        vector_WasmElemSegment::dtor(&raw mut (*this).elem_segments);
        vector_WasmStringRefLiteral::dtor(&raw mut (*this).stringref_literals);
        vector_WasmTag::dtor(&raw mut (*this).tags);
        vector_WasmExport::dtor(&raw mut (*this).export_table);
        vector_WasmImport::dtor(&raw mut (*this).import_table);
        vector_WasmMemory::dtor(&raw mut (*this).memories);
        vector_WasmTable::dtor(&raw mut (*this).tables);
        vector_WasmDataSegment::dtor(&raw mut (*this).data_segments);
        vector_WasmGlobal::dtor(&raw mut (*this).globals);
        vector_WasmFunction::dtor(&raw mut (*this).functions);
        vector_CanonicalTypeIndex::dtor(&raw mut (*this).isorecursive_canonical_type_ids);
        vector_TypeDefinition::dtor(&raw mut (*this).types);
        Mutex::dtor(&raw mut (*this).signature_storage_mutex);
        WasmModuleSignatureStorage::dtor(&raw mut (*this).signature_storage);
    }

    // ================ Interface for tests ======================================
    // Tests sometimes add times iteratively instead of all at once via module
    // decoding.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn AddTypeForTesting(this: *mut Self, type_: TypeDefinition) {
        vector_TypeDefinition::push_back(&raw mut (*this).types, &raw const type_);
        if type_.supertype.base.valid() {
            (*vector_TypeDefinition::back(&raw mut (*this).types)).subtyping_depth =
                (*Self::type_(this, type_.supertype)).subtyping_depth.wrapping_add(1);
        }
        // Isorecursive canonical type will be computed later.
        vector_CanonicalTypeIndex::__Cr_push_back_CanonicalTypeIndex_ref_db6b9(
            &raw mut (*this).isorecursive_canonical_type_ids,
            &mut CanonicalTypeIndex { base: kNoSuperType.base },
        );
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn AddSignatureForTesting(
        this: *mut Self,
        sig: *const FunctionSig,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        Self::AddTypeForTesting(this, TypeDefinition::new_FunctionSig_ptr(sig, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AddStructTypeForTesting(
        this: *mut Self,
        type_: *const StructType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        Self::AddTypeForTesting(this, TypeDefinition::new_StructType_ptr(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AddArrayTypeForTesting(
        this: *mut Self,
        type_: *const ArrayType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        Self::AddTypeForTesting(this, TypeDefinition::new_ArrayType_ptr(type_, supertype, is_final, is_shared));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn AddContTypeForTesting(
        this: *mut Self,
        type_: *const ContType,
        supertype: ModuleTypeIndex,
        is_final: bool,
        is_shared: SharedFlag,
    ) {
        Self::AddTypeForTesting(this, TypeDefinition::new_ContType_ptr(type_, supertype, is_final, is_shared));
    }

    // ================ Accessors ================================================
    #[inline]
    pub unsafe fn has_type(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < vector_TypeDefinition::size(&raw const (*this).types)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self, index: ModuleTypeIndex) -> *const TypeDefinition {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)
    }

    #[inline]
    pub unsafe fn heap_type(this: *const Self, index: ModuleTypeIndex) -> HeapType {
        let t: *const TypeDefinition = Self::type_(this, index);
        HeapType::Index(index, (*t).is_shared, (*t).kind as RefTypeKind, kAnySubtype)
    }

    #[inline]
    pub unsafe fn canonical_type_id(this: *const Self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        let num_types = vector_CanonicalTypeIndex::size(&raw const (*this).isorecursive_canonical_type_ids);
        *vector_CanonicalTypeIndex::op_index_const(
            &raw const (*this).isorecursive_canonical_type_ids,
            index.base.index as usize,
        )
    }

    #[inline]
    pub unsafe fn canonical_type(this: *const Self, type_: ValueType) -> CanonicalValueType {
        if !type_.base.has_index() {
            return CanonicalValueType { base: type_.base };
        }
        type_.Canonicalize(Self::canonical_type_id(this, type_.ref_index()))
    }

    #[inline]
    pub unsafe fn has_signature(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < vector_TypeDefinition::size(&raw const (*this).types)
            && (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::kFunction
    }

    #[inline]
    pub unsafe fn signature(this: *const Self, index: ModuleTypeIndex) -> *const FunctionSig {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).function_sig
    }

    #[inline]
    pub unsafe fn has_cont_type(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < vector_TypeDefinition::size(&raw const (*this).types)
            && (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::kCont
    }

    #[inline]
    pub unsafe fn cont_type(this: *const Self, index: ModuleTypeIndex) -> *const ContType {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        *(*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).cont_type()
    }

    #[inline]
    pub unsafe fn canonical_sig_id(this: *const Self, index: ModuleTypeIndex) -> CanonicalTypeIndex {
        Self::canonical_type_id(this, index)
    }

    #[inline]
    pub unsafe fn has_struct(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < vector_TypeDefinition::size(&raw const (*this).types)
            && (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::kStruct
    }

    #[inline]
    pub unsafe fn struct_type(this: *const Self, index: ModuleTypeIndex) -> *const StructType {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        *(*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).struct_type()
    }

    #[inline]
    pub unsafe fn has_array(this: *const Self, index: ModuleTypeIndex) -> bool {
        (index.base.index as usize) < vector_TypeDefinition::size(&raw const (*this).types)
            && (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).kind
                == TypeDefinition::kArray
    }

    #[inline]
    pub unsafe fn array_type(this: *const Self, index: ModuleTypeIndex) -> *const ArrayType {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        *(*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).array_type()
    }

    #[inline]
    pub unsafe fn supertype(this: *const Self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        let num_types = vector_TypeDefinition::size(&raw const (*this).types);
        (*vector_TypeDefinition::op_index_const(&raw const (*this).types, index.base.index as usize)).supertype
    }

    // Linear search. Returns CanonicalTypeIndex::Invalid() if types are empty.
    #[inline]
    pub unsafe fn MaxCanonicalTypeIndex(this: *const Self) -> CanonicalTypeIndex {
        if vector_CanonicalTypeIndex::empty(&raw const (*this).isorecursive_canonical_type_ids) {
            return CanonicalTypeIndex::Invalid();
        }
        *max_element_b1a6(
            vector_CanonicalTypeIndex::begin(&raw const (*this).isorecursive_canonical_type_ids),
            vector_CanonicalTypeIndex::end_const(&raw const (*this).isorecursive_canonical_type_ids),
        )
        .op_deref()
    }

    #[inline]
    pub unsafe fn GetCompilationPriority(this: *const Self, func_index: u32) -> optional_CompilationPriority {
        let iterator = CompilationPriorities::find(&raw const (*this).compilation_priorities, &raw const func_index);
        if op_eq___map_const_iterator_66d9_ref(
            iterator,
            CompilationPriorities::end(&raw const (*this).compilation_priorities),
        ) {
            return optional_CompilationPriority::new();
        }
        optional_CompilationPriority::new_CompilationPriority_ref_0(
            (*__map_const_iterator_66d9::op_arrow(&raw const iterator)).second,
        )
    }
}

// Interface to the storage (wire bytes) of a wasm module.
// It is illegal for anyone receiving a ModuleWireBytes to store pointers based
// on module_bytes, as this storage is only guaranteed to be alive as long as
// this struct is alive.
// As {ModuleWireBytes} is just a wrapper around a {base::Vector<const
// uint8_t>}, it should generally be passed by value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleWireBytes {
    pub module_bytes_: Vector_const_u8,
}

impl ModuleWireBytes {
    #[inline]
    pub unsafe fn new(module_bytes: Vector_const_u8) -> Self { Self { module_bytes_: module_bytes } }

    #[inline]
    pub unsafe fn new_u8_ptr(start: *const u8, end: *const u8) -> Self {
        Self { module_bytes_: Vector_const_u8::new_u8_ptr(start, rt::ptr_diff(end, start) as i32 as usize) }
    }

    #[inline]
    pub unsafe fn GetFunctionBytes(self, function: *const WasmFunction) -> Vector_const_u8 {
        self.module_bytes_.SubVector((*function).code.offset() as usize, (*function).code.end_offset() as usize)
    }

    #[inline]
    pub unsafe fn module_bytes(self) -> Vector_const_u8 { self.module_bytes_ }

    #[inline]
    pub unsafe fn start(self) -> *const u8 { self.module_bytes_.begin() }

    #[inline]
    pub unsafe fn length(self) -> usize { self.module_bytes_.size() }
}

// A helper for printing out the names of functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionName {
    pub func_index_: i32,
    pub name_: Vector_const_i8,
}

// Translate function index to the index relative to the first declared (i.e.
// non-imported) function.
#[inline]
pub unsafe fn declared_function_index(module: *const WasmModule, func_index: i32) -> i32 {
    let declared_idx = (func_index as u32).wrapping_sub((*module).num_imported_functions) as i32;
    declared_idx
}

// TruncatedUserString makes it easy to output names up to a certain length, and
// output a truncation followed by '...' if they exceed a limit.
// Use like this:
//   TruncatedUserString<> name (pc, len);
//   printf("... %.*s ...", name.length(), name.start())
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncatedUserString {
    pub start_: *const i8,
    pub length_: i32,
    pub buffer_: [i8; 50],
}

impl TruncatedUserString {
    #[inline]
    pub unsafe fn ctor_const_i8(this: *mut Self, name: Vector_const_i8) { Self::ctor(this, name.begin(), name.size()); }

    #[inline]
    pub unsafe fn ctor_u8_ptr(this: *mut Self, start: *const u8, len: usize) {
        Self::ctor(this, start as *const i8, len);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, start: *const i8, len: usize) {
        (*this).start_ = start;
        (*this).length_ = (len as i32).min(50);
        if len > 50 {
            rt::memcpy_inline(
                &raw mut (*this).buffer_ as *mut rt::c_void,
                start as *const rt::c_void,
                (50i32 - 3) as usize,
            );
            rt::memset_inline(
                (&raw mut (*this).buffer_ as *mut i8).add(50).sub(3) as *mut rt::c_void,
                b'.' as i32,
                3usize,
            );
            (*this).start_ = &raw mut (*this).buffer_ as *const i8;
        }
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> *const i8 { (*this).start_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }
}
