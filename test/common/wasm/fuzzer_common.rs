// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/fuzzer-common.cc, test/common/wasm/fuzzer-common.h

use crate::imports::{__errno_location, mincore, strcmp, strerror};
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__memory::shared_ptr::{
    op_eq_WasmModule, shared_ptr_NativeModule, shared_ptr_WasmModule, shared_ptr_const_WasmModule,
};
use crate::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__utility::pair::pair_const_usize_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{string, strstr_i8_ptr_i8_ptr_28cc0};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::unordered_map::{__hash_map_iterator_6810, unordered_map_usize_usize};
use crate::lib::unordered_set::unordered_set_usize;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpGTImpl_usize_usize, V8_Fatal,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray_const_u8, UniqueArray_u8, UniqueCopyOf_Vector_const_u8};
use crate::src::base::vector::{VectorOf_DirectHandleVector_Object_ref, Vector_const_i32, Vector_const_u8};
use crate::src::codegen::cpu_features::{CpuFeatures, SSE4_1};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_DebugSideTable, unique_ptr_const_i8_array};
use crate::src::copies::lib::__ostream::basic_ostream::{
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51,
    __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0, endl_i8_char_traits_i8,
    op_shl_StdoutStream_Brief_0,
};
use crate::src::copies::lib::__vector::vector::{
    GlobalTrace, MemoryTrace, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal, vector_WasmMemory,
    vector_WasmTable, vector_u32,
};
use crate::src::copies::lib::array::array_u8_2048;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagList, FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_Object, DirectHandle_WasmExportedFunction, DirectHandle_WasmInstanceObject,
    DirectHandle_WasmModuleObject, HandleScope,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Map, MaybeDirectHandle_WasmModuleObject,
};
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_String__Object_Tagged, Cast_Tuple2_Object_Tagged, Cast_WasmArray_Object_Tagged,
    Cast_WasmCustomMap_Object_Tagged, Cast_WasmFuncRef_Object_Tagged, Cast_WasmStruct_Object_Tagged,
    Cast_WasmTableObject_Object_Tagged,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::{
    HeapObject, IsString, IsTuple2, IsWasmArray, IsWasmCustomMap, IsWasmFuncRef, IsWasmStruct,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged_BackingStore_Ptr, CppGCManaged_NativeModule_Ptr};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Brief;
use crate::src::objects::oddball_predicates::{IsNull, IsWasmNull};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{
    Tagged_Object, Tagged_WasmArray, Tagged_WasmCustomMap, Tagged_WasmStruct, Tagged_WasmTrustedInstanceData,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::allocation::CommitPageSize;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::baseline::liftoff_compiler::{ExecuteLiftoffCompilation, LiftoffOptions, location_kind_for_deopt};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::compilation_environment::{CompilationEnv, CompilationState};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_compiler::{
    InitializeCompilationForTesting, TierUpAllForTesting, ValidateAndSetBuiltinImports,
};
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::struct_types::StructTypeBase;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeManager, WasmCodeRefScope};
use crate::src::wasm::wasm_constants::{
    kExternRefCode, kExternalFunction, kF32Code, kI32Code, kI64Code, kTypeSectionCode, kWasmArrayTypeCode,
    kWasmFunctionTypeCode, kWasmMagic, kWasmRecursiveTypeGroupCode, kWasmStructTypeCode, kWasmSubtypeCode,
    kWasmVersion,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures, compile_time_import};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, WasmGlobal, WasmModule};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmExportedFunctionData, WasmFuncRef, WasmInstanceObject, WasmInternalFunction,
    WasmMemoryObject, WasmModuleObject, WasmStruct, WasmTableObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result__shared_ptr_WasmModule, WasmError};
use crate::src::wasm::wasm_tier::kForDebugging;
use crate::src::wasm::wasm_tracing::{
    GetWasmTracesForTesting, GlobalTraceEntry, MemoryTraceEntry, PrintGlobalTraceString, PrintMemoryTraceString,
    WasmTracesForTesting,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__memory::unique_ptr::op_eq_const_i8_array_569b;
use crate::test_::common::copies::lib::__optional::optional::optional_ExecutionResult;
use crate::test_::common::copies::lib::__utility::pair::{
    get_0_WasmValue_WasmValue, get_0_ae9a, get_1_7bc8, get_1_WasmValue_WasmValue, pair_WasmValue_WasmValue,
};
use crate::test_::common::copies::lib::__vector::vector::{
    vector_pair_WasmValue_WasmValue, vector_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::initializer_list::{
    initializer_list_pair_WasmValue_WasmValue, initializer_list_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::variant::{
    get_WasmValue_WasmValue_PrintSymbol, get_if_PrintSymbol_0956, variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::src::base::logging::CmpEQImpl_const_Isolate_ptr_Isolate_ptr;
use crate::test_::common::copies::src::base::vector::{VectorOf_ZoneBuffer_ref, VectorOf_u8_array_ref};
use crate::test_::common::flag_utils::{FlagScope_bool, FlagScope_i32};
use crate::test_::common::wasm::wasm_module_runner::{
    CallWasmFunctionForTesting, GetExportedFunction, MakeDefaultArguments,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitModuleDis;

pub unsafe fn CompileAllFunctionsForReferenceExecution(native_module: *mut NativeModule, max_steps: *mut i32) -> bool {
    let module = NativeModule::module(native_module);
    let mut code_ref_scope = rt::room!(WasmCodeRefScope);
    WasmCodeRefScope::ctor(&raw mut code_ref_scope);
    let _code_ref_scope = rt::guard(&raw mut code_ref_scope);
    let mut env = CompilationEnv::ForModule(native_module);
    let _env = rt::guard(&raw mut env);
    let wire_bytes_accessor = ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
    let mut i = (*module).num_imported_functions as usize;
    while i < vector_WasmFunction::size(&raw const (*module).functions) {
        {
            let func: *const WasmFunction = vector_WasmFunction::op_index_const(&raw const (*module).functions, i);
            let func_code: Vector_const_u8 = wire_bytes_accessor.GetFunctionBytes(func);
            let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), func_code.begin(), func_code.end());
            rt::large!(result, WasmCompilationResult);
            ExecuteLiftoffCompilation(
                result,
                &raw mut env,
                &raw const func_body,
                &LiftoffOptions {
                    func_index: (*func).func_index as i32,
                    for_debugging: kForDebugging,
                    counter_updates: NativeModule::counter_updates(native_module),
                    detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                    breakpoints: Vector_const_i32::new(),
                    dead_breakpoints: Vector_const_i32::new(),
                    debug_sidetable: std::ptr::null_mut::<unique_ptr_DebugSideTable>(),
                    max_steps,
                    deopt_info_bytecode_offset: u32::MAX,
                    deopt_location_kind: location_kind_for_deopt::kNone,
                },
            );
            let _result = rt::guard(result);
            if !WasmCompilationResult::succeeded(result) {
                // Liftoff compilation can bailout on x64 / ia32 if SSE4.1 is unavailable.
                if !CpuFeatures::IsSupported(SSE4_1) {
                    return false;
                }
                rt::fatal!(V8_Fatal, c"Liftoff compilation failed on a valid module. Run with --trace-wasm-decoder (in a debug build) to see why.");
            }
            NativeModule::PublishCode(native_module, NativeModule::AddCompiledCode(native_module, result));
        }
        i = i.wrapping_add(1);
    }
    true
}

pub unsafe fn ValuesEquivalent(init_lhs: *const WasmValue, init_rhs: *const WasmValue, isolate: *mut Isolate) -> bool {
    // Stack of elements to be checked.
    let mut cmp = rt::room!(vector_pair_WasmValue_WasmValue);
    vector_pair_WasmValue_WasmValue::ctor(
        &raw mut cmp,
        initializer_list_pair_WasmValue_WasmValue {
            __begin_: &[pair_WasmValue_WasmValue::new_1304(init_lhs, init_rhs)] as *const [pair_WasmValue_WasmValue; 1]
                as *const pair_WasmValue_WasmValue,
            __size_: 1,
        },
    );
    let _cmp = rt::guard(&raw mut cmp);
    // Map of lhs objects we have already seen to their rhs object on the first
    // visit. This is needed to ensure a reasonable runtime for the check.
    // Example:
    //   (array.new $myArray 10 (array.new_default $myArray 10))
    // This creates a nested array where each outer array element is the same
    // inner array. Without memorizing the inner array, we'd end up performing
    // 100+ comparisons.
    let mut lhs_map = unordered_map_usize_usize::__Cr_new_d8524();
    let _lhs_map = rt::guard(&raw mut lhs_map);
    let CheckArray = ValuesEquivalent_Lambda_120 { cmp: &raw mut cmp, lhs_map: &raw mut lhs_map };
    let CheckStruct = ValuesEquivalent_Lambda_140 { cmp: &raw mut cmp, lhs_map: &raw mut lhs_map };
    while !vector_pair_WasmValue_WasmValue::empty(&raw const cmp) {
        let parts = *vector_pair_WasmValue_WasmValue::back(&raw mut cmp);
        let lhs: *const WasmValue = get_0_WasmValue_WasmValue(&raw const parts);
        let rhs: *const WasmValue = get_1_WasmValue_WasmValue(&raw const parts);
        vector_pair_WasmValue_WasmValue::pop_back(&raw mut cmp);
        if !WasmValue::type_(lhs).op_eq(WasmValue::type_(rhs)) {
            return false;
        }
        rt::check!(!WasmValue::type_(lhs).base.is_sentinel(), V8_Fatal, c"!lhs.type().is_sentinel()");
        if WasmValue::type_(lhs).base.is_numeric() {
            if !WasmValue::op_eq(lhs, rhs) {
                return false;
            }
            continue;
        }
        rt::check!(WasmValue::type_(lhs).base.is_ref(), V8_Fatal, c"lhs.type().is_ref()");
        let lhs_ref: Tagged_Object = WasmValue::to_ref(lhs).op_deref();
        let rhs_ref: Tagged_Object = WasmValue::to_ref(rhs).op_deref();
        // Nulls and Smis can be compared by pointer equality.
        if IsNull(lhs_ref) || IsWasmNull(lhs_ref) || IsSmi_Tagged_Object(lhs_ref) {
            if rhs_ref.base.op_ne_1_usize(lhs_ref.base) {
                return false;
            }
        } else if IsWasmFuncRef(lhs_ref) {
            if !IsWasmFuncRef(rhs_ref) {
                return false;
            }
            if WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    Cast_WasmFuncRef_Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            ) != WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    Cast_WasmFuncRef_Object_Tagged(rhs_ref, SourceLocation::CurrentIfDebug()).op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            ) {
                return false;
            }
        } else if IsWasmStruct(lhs_ref) {
            if !IsWasmStruct(rhs_ref) {
                return false;
            }
            if !ValuesEquivalent_Lambda_140::call_WasmStruct(
                &raw const CheckStruct,
                Cast_WasmStruct_Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()),
                Cast_WasmStruct_Object_Tagged(rhs_ref, SourceLocation::CurrentIfDebug()),
            ) {
                return false;
            }
        } else if IsWasmCustomMap(lhs_ref) {
            if !IsWasmCustomMap(rhs_ref) {
                return false;
            }
            if !ValuesEquivalent_Lambda_140::call_WasmCustomMap(
                &raw const CheckStruct,
                Cast_WasmCustomMap_Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()),
                Cast_WasmCustomMap_Object_Tagged(rhs_ref, SourceLocation::CurrentIfDebug()),
            ) {
                return false;
            }
        } else if IsWasmArray(lhs_ref) {
            if !IsWasmArray(rhs_ref) {
                return false;
            }
            if !ValuesEquivalent_Lambda_120::call(
                &raw const CheckArray,
                Cast_WasmArray_Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()),
                Cast_WasmArray_Object_Tagged(rhs_ref, SourceLocation::CurrentIfDebug()),
            ) {
                return false;
            }
        } else if IsString(lhs_ref) {
            if !IsString(rhs_ref) {
                return false;
            }
            if !String_::Equals(
                Cast_String__Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()).op_arrow(),
                Cast_String__Object_Tagged(rhs_ref, SourceLocation::CurrentIfDebug()),
            ) {
                return false;
            }
        } else {
            {
                rt::large_temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_03e51(
                    op_shl_StdoutStream_Brief_0(
                        __Cr_op_shl_StdoutStream_i8_array_0_StdoutStream_ref_i8_array_ref_570_2bdf0(
                            t_1.live(),
                            c"Equivalence checking not implemented for: ".as_ptr() as *const [i8; 43],
                        ),
                        &Brief::new_1(lhs_ref.base),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                )
            };
            V8_Fatal(
                c"Equivalence checking for instance type %d is not implemented (find printed object in output above)\n"
                    .as_ptr(),
                rt::va!(Map::instance_type(
                    HeapObject::map(
                        Cast_HeapObject_Object_Tagged(lhs_ref, SourceLocation::CurrentIfDebug()).op_arrow()
                    )
                    .op_arrow()
                ) as i32),
            );
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesEquivalent_Lambda_120 {
    pub cmp: *mut vector_pair_WasmValue_WasmValue,
    pub lhs_map: *mut unordered_map_usize_usize,
}

impl ValuesEquivalent_Lambda_120 {
    #[inline]
    pub unsafe fn call(this: *const Self, lhs: Tagged_WasmArray, rhs: Tagged_WasmArray) -> bool {
        let mut parts = unordered_map_usize_usize::insert(
            (*this).lhs_map,
            &mut pair_const_usize_usize::new_usize_usize_0_usize_ref(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter: *mut __hash_map_iterator_6810 = get_0_ae9a(&raw mut parts);
        let inserted: *mut bool = get_1_7bc8(&raw mut parts);
        if !*inserted {
            return (*(*iter).__Cr_op_arrow_const_83c75()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*lhs.op_arrow()).base.base.base).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*rhs.op_arrow()).base.base.base).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        if WasmArray::length(lhs.op_arrow()) != WasmArray::length(rhs.op_arrow()) {
            return false;
        }
        vector_pair_WasmValue_WasmValue::reserve(
            (*this).cmp,
            vector_pair_WasmValue_WasmValue::size((*this).cmp).wrapping_add(WasmArray::length(lhs.op_arrow()) as usize),
        );
        let mut i: u32 = 0;
        while i < WasmArray::length(lhs.op_arrow()) {
            vector_pair_WasmValue_WasmValue::emplace_back_WasmValue_WasmValue(
                (*this).cmp,
                &mut WasmArray::GetElement(lhs.op_arrow(), i),
                &mut WasmArray::GetElement(rhs.op_arrow(), i),
            );
            i = i.wrapping_add(1);
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValuesEquivalent_Lambda_140 {
    pub cmp: *mut vector_pair_WasmValue_WasmValue,
    pub lhs_map: *mut unordered_map_usize_usize,
}

impl ValuesEquivalent_Lambda_140 {
    #[inline]
    pub unsafe fn call_WasmCustomMap(this: *const Self, lhs: Tagged_WasmCustomMap, rhs: Tagged_WasmCustomMap) -> bool {
        let mut parts = unordered_map_usize_usize::insert(
            (*this).lhs_map,
            &mut pair_const_usize_usize::new_usize_usize_0_usize_ref(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter: *mut __hash_map_iterator_6810 = get_0_ae9a(&raw mut parts);
        let inserted: *mut bool = get_1_7bc8(&raw mut parts);
        if !*inserted {
            return (*(*iter).__Cr_op_arrow_const_83c75()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*lhs.op_arrow()).base.base).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*rhs.op_arrow()).base.base).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(&raw const (*lhs.op_arrow()).base.base).op_arrow()).op_arrow(),
            ),
        );
        let field_count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        for i in 0..field_count {
            vector_pair_WasmValue_WasmValue::emplace_back_WasmValue_WasmValue(
                (*this).cmp,
                &mut WasmCustomMap::GetFieldValue(lhs.op_arrow(), i),
                &mut WasmCustomMap::GetFieldValue(rhs.op_arrow(), i),
            );
        }
        true
    }

    #[inline]
    pub unsafe fn call_WasmStruct(this: *const Self, lhs: Tagged_WasmStruct, rhs: Tagged_WasmStruct) -> bool {
        let mut parts = unordered_map_usize_usize::insert(
            (*this).lhs_map,
            &mut pair_const_usize_usize::new_usize_usize_0_usize_ref(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter: *mut __hash_map_iterator_6810 = get_0_ae9a(&raw mut parts);
        let inserted: *mut bool = get_1_7bc8(&raw mut parts);
        if !*inserted {
            return (*(*iter).__Cr_op_arrow_const_83c75()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*lhs.op_arrow()).base.base.base).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(&raw const (*rhs.op_arrow()).base.base.base).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(&raw const (*lhs.op_arrow()).base.base.base).op_arrow()).op_arrow(),
            ),
        );
        let field_count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        for i in 0..field_count {
            vector_pair_WasmValue_WasmValue::emplace_back_WasmValue_WasmValue(
                (*this).cmp,
                &mut WasmStruct::GetFieldValue(lhs.op_arrow(), i),
                &mut WasmStruct::GetFieldValue(rhs.op_arrow(), i),
            );
        }
        true
    }
}

pub unsafe fn PrintValue(os: *mut ostream, value: *const WasmValue) {
    let mut print_stack = rt::room!(vector_variant_WasmValue_PrintSymbol);
    vector_variant_WasmValue_PrintSymbol::ctor(
        &raw mut print_stack,
        initializer_list_variant_WasmValue_PrintSymbol {
            __begin_: &[variant_WasmValue_PrintSymbol::new_WasmValue_ref_0_0b0a(value)]
                as *const [variant_WasmValue_PrintSymbol; 1]
                as *const variant_WasmValue_PrintSymbol,
            __size_: 1,
        },
    );
    let _print_stack = rt::guard(&raw mut print_stack);
    let mut seen_objects = unordered_set_usize::new();
    let _seen_objects = rt::guard(&raw mut seen_objects);
    while !vector_variant_WasmValue_PrintSymbol::empty(&raw const print_stack) {
        let mut task = *vector_variant_WasmValue_PrintSymbol::back(&raw mut print_stack);
        vector_variant_WasmValue_PrintSymbol::pop_back(&raw mut print_stack);
        let symbol = get_if_PrintSymbol_0956(&raw mut task);
        if !symbol.is_null() {
            match *symbol {
                print_value_print_symbol::kStructClose => {
                    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr());
                }
                print_value_print_symbol::kArrayClose => {
                    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
                }
                print_value_print_symbol::kComma => {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                _ => {}
            }
        } else {
            let current_val = *get_WasmValue_WasmValue_PrintSymbol(&raw mut task);
            if WasmValue::type_(&raw const current_val).base.is_numeric() {
                {
                    rt::temp!(t_1, string);
                    WasmValue::to_string(t_1.p(), &raw const current_val);
                    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live())
                };
            } else if WasmValue::type_(&raw const current_val).base.is_ref() {
                let ref_: Tagged_Object = WasmValue::to_ref(&raw const current_val).op_deref();
                if IsNull(ref_) || IsWasmNull(ref_) {
                    op_shl_char_traits_i8_i8_ptr(os, c"null".as_ptr());
                    continue;
                }
                if IsSmi_Tagged_Object(ref_) || IsWasmFuncRef(ref_) {
                    {
                        rt::temp!(t_2, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr()), {
                                WasmValue::to_string(t_2.p(), &raw const current_val);
                                t_2.live()
                            }),
                            c">".as_ptr(),
                        )
                    };
                    continue;
                }
                if unordered_set_usize::count(&raw const seen_objects, &ref_.base.ptr()) != 0 {
                    op_shl_char_traits_i8_i8_ptr(os, c"<repeat>".as_ptr());
                    continue;
                }
                unordered_set_usize::__Cr_insert_usize_ref_b7b15(&raw mut seen_objects, &mut ref_.base.ptr());
                let PrintStruct = PrintValue_Lambda { print_stack: &raw mut print_stack, os };
                if IsWasmStruct(ref_) {
                    PrintValue_Lambda::call_WasmStruct(
                        &raw const PrintStruct,
                        Cast_WasmStruct_Object_Tagged(ref_, SourceLocation::CurrentIfDebug()),
                    );
                } else if IsWasmCustomMap(ref_) {
                    PrintValue_Lambda::call_WasmCustomMap(
                        &raw const PrintStruct,
                        Cast_WasmCustomMap_Object_Tagged(ref_, SourceLocation::CurrentIfDebug()),
                    );
                } else if IsWasmArray(ref_) {
                    let array_ref = Cast_WasmArray_Object_Tagged(ref_, SourceLocation::CurrentIfDebug());
                    let len = WasmArray::length(array_ref.op_arrow());
                    vector_variant_WasmValue_PrintSymbol::push_back(
                        &raw mut print_stack,
                        &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(
                            print_value_print_symbol::kArrayClose,
                        ),
                    );
                    let mut i = len;
                    while {
                        let v_3 = i;
                        i = v_3.wrapping_sub(1);
                        v_3
                    } > 0
                    {
                        vector_variant_WasmValue_PrintSymbol::push_back(
                            &raw mut print_stack,
                            &mut variant_WasmValue_PrintSymbol::new_WasmValue_0_0_0_WasmValue_0_0(
                                &mut WasmArray::GetElement(array_ref.op_arrow(), i),
                            ),
                        );
                        if i > 0 {
                            vector_variant_WasmValue_PrintSymbol::push_back(
                                &raw mut print_stack,
                                &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(
                                    print_value_print_symbol::kComma,
                                ),
                            );
                        }
                    }
                    op_shl_char_traits_i8(os, b'[' as i8);
                } else {
                    {
                        rt::temp!(t_4, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr()), {
                                WasmValue::to_string(t_4.p(), &raw const current_val);
                                t_4.live()
                            }),
                            c">".as_ptr(),
                        )
                    };
                }
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c"?".as_ptr());
            }
        }
    }
}

pub type PrintValue_PrintSymbol = i32;
pub mod print_value_print_symbol {
    pub const kStructClose: i32 = 0;
    pub const kArrayClose: i32 = 1;
    pub const kComma: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintValue_Lambda {
    pub print_stack: *mut vector_variant_WasmValue_PrintSymbol,
    pub os: *mut ostream,
}

impl PrintValue_Lambda {
    #[inline]
    pub unsafe fn call_WasmCustomMap(this: *const Self, ref_: Tagged_WasmCustomMap) {
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(&raw const (*ref_.op_arrow()).base.base).op_arrow()).op_arrow(),
            ),
        );
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        vector_variant_WasmValue_PrintSymbol::push_back(
            (*this).print_stack,
            &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(print_value_print_symbol::kStructClose),
        );
        let mut i = count;
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            vector_variant_WasmValue_PrintSymbol::push_back(
                (*this).print_stack,
                &mut variant_WasmValue_PrintSymbol::new_WasmValue_0_0_0_WasmValue_0_0(
                    &mut WasmCustomMap::GetFieldValue(ref_.op_arrow(), i),
                ),
            );
            if i > 0 {
                vector_variant_WasmValue_PrintSymbol::push_back(
                    (*this).print_stack,
                    &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(print_value_print_symbol::kComma),
                );
            }
        }
        op_shl_char_traits_i8((*this).os, b'{' as i8);
    }

    #[inline]
    pub unsafe fn call_WasmStruct(this: *const Self, ref_: Tagged_WasmStruct) {
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(&raw const (*ref_.op_arrow()).base.base.base).op_arrow())
                    .op_arrow(),
            ),
        );
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        vector_variant_WasmValue_PrintSymbol::push_back(
            (*this).print_stack,
            &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(print_value_print_symbol::kStructClose),
        );
        let mut i = count;
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            vector_variant_WasmValue_PrintSymbol::push_back(
                (*this).print_stack,
                &mut variant_WasmValue_PrintSymbol::new_WasmValue_0_0_0_WasmValue_0_0(&mut WasmStruct::GetFieldValue(
                    ref_.op_arrow(),
                    i,
                )),
            );
            if i > 0 {
                vector_variant_WasmValue_PrintSymbol::push_back(
                    (*this).print_stack,
                    &mut variant_WasmValue_PrintSymbol::new_PrintSymbol_0_0_3b9d(print_value_print_symbol::kComma),
                );
            }
        }
        op_shl_char_traits_i8((*this).os, b'{' as i8);
    }
}

pub unsafe fn CompareAndPrintTraces_GlobalTraceEntry_fn(
    trace: *const GlobalTrace,
    ref_trace: *const GlobalTrace,
    native_module: *mut NativeModule,
    outs: *mut ostream,
    print_entry: Option<unsafe fn(*const GlobalTraceEntry, *mut NativeModule, *mut ostream)>,
) {
    let _cmp = CmpEQImpl_usize_usize(GlobalTrace::size(trace), GlobalTrace::size(ref_trace));
    rt::check!(_cmp, V8_Fatal, c"trace.size() == ref_trace.size()");
    // If the trace is small enough, just print everything.
    if GlobalTrace::size(trace) <= CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < GlobalTrace::size(trace) {
            if !GlobalTraceEntry::op_eq(GlobalTrace::op_index(trace, i), GlobalTrace::op_index(ref_trace, i)) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                        i.wrapping_add(1),
                    ),
                    c"\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
                rt::known(print_entry)(GlobalTrace::op_index(ref_trace, i), native_module, outs);
                op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
                rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
            }
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
            i = i.wrapping_add(1);
        }
        if mismatches == 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Traces are identical (".as_ptr()),
                    GlobalTrace::size(trace),
                ),
                c" entries).\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(outs, c"Found ".as_ptr()), mismatches),
                        c" mismatches in ".as_ptr(),
                    ),
                    GlobalTrace::size(trace),
                ),
                c" entries.\n".as_ptr(),
            );
        }
        return;
    }
    // Get the indices of each mismatch.
    let mut mismatch_indices = vector_usize::__Cr_new_ed013();
    let _mismatch_indices = rt::guard(&raw mut mismatch_indices);
    let mut i: usize = 0;
    while i < GlobalTrace::size(trace) {
        if !GlobalTraceEntry::op_eq(GlobalTrace::op_index(trace, i), GlobalTrace::op_index(ref_trace, i)) {
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut mismatch_indices, &raw const i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if vector_usize::__Cr_empty_const_71c0d(&raw const mismatch_indices) {
        let half: usize = CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint / 2;
        for i in 0..half {
            rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        let mut i: usize = GlobalTrace::size(trace).wrapping_sub(half);
        while i < GlobalTrace::size(trace) {
            rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"Traces are identical (".as_ptr()),
                GlobalTrace::size(trace),
            ),
            c" entries).\n".as_ptr(),
        );
        return;
    }
    // If there are mismatches, print the first mismatch with context and then the
    // rest of the mismatches.
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Found ".as_ptr()),
                    vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices),
                ),
                c" mismatches in ".as_ptr(),
            ),
            GlobalTrace::size(trace),
        ),
        c" entries.\n".as_ptr(),
    );
    let first_mismatch_idx = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, 0);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(outs, c"\nContext around the first mismatch at line ".as_ptr()),
            first_mismatch_idx.wrapping_add(1),
        ),
        c":\n".as_ptr(),
    );
    let start_context: usize =
        if first_mismatch_idx > CompareAndPrintTraces_GlobalTraceEntry_fn_kFirstMismatchContextSize {
            first_mismatch_idx.wrapping_sub(CompareAndPrintTraces_GlobalTraceEntry_fn_kFirstMismatchContextSize)
        } else {
            0
        };
    let end_context: usize = GlobalTrace::size(trace).min(
        first_mismatch_idx
            .wrapping_add(CompareAndPrintTraces_GlobalTraceEntry_fn_kFirstMismatchContextSize)
            .wrapping_add(1),
    );
    for i in start_context..end_context {
        if !GlobalTraceEntry::op_eq(GlobalTrace::op_index(trace, i), GlobalTrace::op_index(ref_trace, i)) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
            rt::known(print_entry)(GlobalTrace::op_index(ref_trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
            rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Match    at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c": ".as_ptr(),
            );
            rt::known(print_entry)(GlobalTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context: usize = end_context.wrapping_sub(1);
    let mismatches_to_print: usize = vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
        .min(CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx
            > (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, i.wrapping_sub(1))).wrapping_add(1)
        {
            op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                current_mismatch_idx.wrapping_add(1),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
        rt::known(print_entry)(GlobalTrace::op_index(ref_trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
        rt::known(print_entry)(GlobalTrace::op_index(trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
    }
    if vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
        > CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint
    {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"[... ".as_ptr()),
                vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
                    .wrapping_sub(CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint),
            ),
            c" more mismatches not shown]\n".as_ptr(),
        );
    }
}

pub unsafe fn CompareAndPrintTraces_MemoryTraceEntry_fn(
    trace: *const MemoryTrace,
    ref_trace: *const MemoryTrace,
    native_module: *mut NativeModule,
    outs: *mut ostream,
    print_entry: Option<unsafe fn(*const MemoryTraceEntry, *mut NativeModule, *mut ostream)>,
) {
    let _cmp = CmpEQImpl_usize_usize(MemoryTrace::size(trace), MemoryTrace::size(ref_trace));
    rt::check!(_cmp, V8_Fatal, c"trace.size() == ref_trace.size()");
    // If the trace is small enough, just print everything.
    if MemoryTrace::size(trace) <= CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < MemoryTrace::size(trace) {
            if !MemoryTraceEntry::op_eq(MemoryTrace::op_index(trace, i), MemoryTrace::op_index(ref_trace, i)) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                        i.wrapping_add(1),
                    ),
                    c"\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
                rt::known(print_entry)(MemoryTrace::op_index(ref_trace, i), native_module, outs);
                op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
                rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
            }
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
            i = i.wrapping_add(1);
        }
        if mismatches == 0 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Traces are identical (".as_ptr()),
                    MemoryTrace::size(trace),
                ),
                c" entries).\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(outs, c"Found ".as_ptr()), mismatches),
                        c" mismatches in ".as_ptr(),
                    ),
                    MemoryTrace::size(trace),
                ),
                c" entries.\n".as_ptr(),
            );
        }
        return;
    }
    // Get the indices of each mismatch.
    let mut mismatch_indices = vector_usize::__Cr_new_ed013();
    let _mismatch_indices = rt::guard(&raw mut mismatch_indices);
    let mut i: usize = 0;
    while i < MemoryTrace::size(trace) {
        if !MemoryTraceEntry::op_eq(MemoryTrace::op_index(trace, i), MemoryTrace::op_index(ref_trace, i)) {
            vector_usize::__Cr_push_back_usize_ref_dd770(&raw mut mismatch_indices, &raw const i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if vector_usize::__Cr_empty_const_71c0d(&raw const mismatch_indices) {
        let half: usize = CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint / 2;
        for i in 0..half {
            rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        let mut i: usize = MemoryTrace::size(trace).wrapping_sub(half);
        while i < MemoryTrace::size(trace) {
            rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"Traces are identical (".as_ptr()),
                MemoryTrace::size(trace),
            ),
            c" entries).\n".as_ptr(),
        );
        return;
    }
    // If there are mismatches, print the first mismatch with context and then the
    // rest of the mismatches.
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Found ".as_ptr()),
                    vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices),
                ),
                c" mismatches in ".as_ptr(),
            ),
            MemoryTrace::size(trace),
        ),
        c" entries.\n".as_ptr(),
    );
    let first_mismatch_idx = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, 0);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(outs, c"\nContext around the first mismatch at line ".as_ptr()),
            first_mismatch_idx.wrapping_add(1),
        ),
        c":\n".as_ptr(),
    );
    let start_context: usize =
        if first_mismatch_idx > CompareAndPrintTraces_MemoryTraceEntry_fn_kFirstMismatchContextSize {
            first_mismatch_idx.wrapping_sub(CompareAndPrintTraces_MemoryTraceEntry_fn_kFirstMismatchContextSize)
        } else {
            0
        };
    let end_context: usize = MemoryTrace::size(trace).min(
        first_mismatch_idx
            .wrapping_add(CompareAndPrintTraces_MemoryTraceEntry_fn_kFirstMismatchContextSize)
            .wrapping_add(1),
    );
    for i in start_context..end_context {
        if !MemoryTraceEntry::op_eq(MemoryTrace::op_index(trace, i), MemoryTrace::op_index(ref_trace, i)) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
            rt::known(print_entry)(MemoryTrace::op_index(ref_trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
            rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Match    at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c": ".as_ptr(),
            );
            rt::known(print_entry)(MemoryTrace::op_index(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context: usize = end_context.wrapping_sub(1);
    let mismatches_to_print: usize = vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
        .min(CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx
            > (*vector_usize::__Cr_op_index_usize_9ebea(&raw mut mismatch_indices, i.wrapping_sub(1))).wrapping_add(1)
        {
            op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                current_mismatch_idx.wrapping_add(1),
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
        rt::known(print_entry)(MemoryTrace::op_index(ref_trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
        rt::known(print_entry)(MemoryTrace::op_index(trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
    }
    if vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
        > CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint
    {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"[... ".as_ptr()),
                vector_usize::__Cr_size_const_9a6d6(&raw const mismatch_indices)
                    .wrapping_sub(CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint),
            ),
            c" more mismatches not shown]\n".as_ptr(),
        );
    }
}

pub const CompareAndPrintTraces_MemoryTraceEntry_fn_kMaxTracesToPrint: usize = 50;

pub const CompareAndPrintTraces_GlobalTraceEntry_fn_kMaxTracesToPrint: usize = 50;

pub const CompareAndPrintTraces_GlobalTraceEntry_fn_kFirstMismatchContextSize: usize = 10;

pub const CompareAndPrintTraces_MemoryTraceEntry_fn_kFirstMismatchContextSize: usize = 10;

pub unsafe fn CompareAndPrintMemoryTraces(
    memory_trace: *mut MemoryTrace,
    ref_memory_trace: *mut MemoryTrace,
    native_module: *mut NativeModule,
    outs: *mut ostream,
) {
    CompareAndPrintTraces_MemoryTraceEntry_fn(
        memory_trace,
        ref_memory_trace,
        native_module,
        outs,
        Some(PrintMemoryTraceString),
    );
}

pub unsafe fn CompareAndPrintGlobalTraces(
    global_trace: *mut GlobalTrace,
    ref_global_trace: *mut GlobalTrace,
    native_module: *mut NativeModule,
    outs: *mut ostream,
) {
    CompareAndPrintTraces_GlobalTraceEntry_fn(
        global_trace,
        ref_global_trace,
        native_module,
        outs,
        Some(PrintGlobalTraceString),
    );
}

pub unsafe fn CompileTimeImportsForFuzzing(ret: *mut CompileTimeImports) {
    CompileTimeImports::ctor(ret);
    let _result = rt::guard(ret);
    CompileTimeImports::Add(ret, compile_time_import::kJsString);
    CompileTimeImports::Add(ret, compile_time_import::kTextDecoder);
    CompileTimeImports::Add(ret, compile_time_import::kTextEncoder);
    _result.forget();
}

// Compile a baseline module. We pass a pointer to a max step counter and a
// nondeterminsm flag that are updated during execution by Liftoff.
pub unsafe fn CompileReferenceModule(
    isolate: *mut Isolate,
    wire_bytes: Vector_const_u8,
    max_steps: *mut i32,
) -> MaybeDirectHandle_WasmModuleObject {
    // Create the native module.
    let mut native_module = shared_ptr_NativeModule::new();
    let _native_module = rt::guard(&raw mut native_module);
    let kNoVerifyFunctions: bool = false;
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let mut detected_features = WasmDetectedFeatures::new();
    let mut module_res = rt::room!(Result__shared_ptr_WasmModule);
    DecodeWasmModule(&raw mut module_res, enabled_features, wire_bytes, kNoVerifyFunctions, &raw mut detected_features);
    let _module_res = rt::guard(&raw mut module_res);
    rt::check!(Result__shared_ptr_WasmModule::ok(&raw const module_res), V8_Fatal, c"module_res.ok()");
    let mut module = shared_ptr_WasmModule::__Cr_new_shared_ptr_WasmModule_ref_4aa13(
        Result__shared_ptr_WasmModule::value(&raw mut module_res),
    );
    let _module = rt::guard(&raw mut module);
    rt::check!(!op_eq_WasmModule(module, std::ptr::null_mut::<rt::c_void>()), V8_Fatal, c"(module) != nullptr");
    let mut compile_imports = rt::room!(CompileTimeImports);
    CompileTimeImportsForFuzzing(&raw mut compile_imports);
    let _compile_imports = rt::guard(&raw mut compile_imports);
    let mut imports_error = rt::room!(WasmError);
    ValidateAndSetBuiltinImports(
        &raw mut imports_error,
        module.get(),
        wire_bytes,
        &raw const compile_imports,
        &raw mut detected_features,
    );
    let _imports_error = rt::guard(&raw mut imports_error);
    rt::check!(!WasmError::has_error(&raw const imports_error), V8_Fatal, c"!imports_error.has_error()");
    let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
    {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, shared_ptr_NativeModule);
        *t_2.p() = WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            enabled_features,
            detected_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            shared_ptr_const_WasmModule::new_WasmModule_0(module),
            code_size_estimate,
        );
        shared_ptr_NativeModule::__Cr_op_assign_shared_ptr_NativeModule_ref_b74f8(&raw mut native_module, t_2.live())
    };
    {
        rt::temp!(t_4, UniqueArray_u8);
        rt::temp!(t_3, UniqueArray_const_u8);
        NativeModule::SetWireBytes(native_module.op_arrow(), {
            UniqueArray_const_u8::ctor_u8(t_3.p(), {
                UniqueCopyOf_Vector_const_u8(t_4.p(), wire_bytes);
                t_4.live()
            });
            t_3.live()
        });
    }
    // The value is -3 so that it is different than the compilation ID of actual
    // compilations, different than the sentinel value of the CompilationState
    // (-1) and the value used by native module deserialization (-2).
    let dummy_fuzzing_compilation_id: i32 = -3;
    CompilationState::set_compilation_id(
        NativeModule::compilation_state(native_module.op_arrow()),
        dummy_fuzzing_compilation_id,
    );
    InitializeCompilationForTesting(native_module.get());
    // Compile all functions with Liftoff.
    // This can fail on missing CPU features.
    if !CompileAllFunctionsForReferenceExecution(native_module.get(), max_steps) {
        return MaybeDirectHandle_WasmModuleObject::new();
    }
    // Create the module object.
    let script = WasmEngine::GetOrCreateScript(
        GetWasmEngine(),
        isolate,
        &raw const native_module,
        *CompileReferenceModule_kNoSourceUrl.p(),
    );
    TypeCanonicalizer::PrepareForCanonicalTypeId(
        isolate,
        WasmModule::MaxCanonicalTypeIndex(module.op_arrow()),
        SharedFlag::base_new_bool_ref_a8397((*module.op_arrow()).has_shared_part),
    );
    MaybeDirectHandle_WasmModuleObject::new_WasmModuleObject(WasmModuleObject::New(
        isolate,
        script,
        MaybeDirectHandle_Map::new(),
    ))
}

// Create the module object.
pub static CompileReferenceModule_kNoSourceUrl: rt::Const<string_view> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionResult {
    pub instance: DirectHandle_WasmInstanceObject,
    pub exception: unique_ptr_const_i8_array,
    pub result: i32,
    pub should_execute_non_reference: bool,
}

impl rt::Destroy for ExecutionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecutionResult) { ExecutionResult::dtor(this) }
}

impl ExecutionResult {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            instance: (*p1).instance,
            exception: unique_ptr_const_i8_array::new(&raw mut (*p1).exception),
            result: (*p1).result,
            should_execute_non_reference: (*p1).should_execute_non_reference,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_i8_array::dtor(&raw mut (*this).exception); }
}

pub unsafe fn ExecuteReferenceRun(
    isolate: *mut Isolate,
    wire_bytes: Vector_const_u8,
    exported_main_function_index: i32,
    max_executed_instructions: i32,
) -> ExecutionResult {
    // The reference module uses a special compilation mode of Liftoff for
    // termination detection, and that would be undone by flushing that code.
    let mut no_liftoff_code_flushing = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(&raw mut no_liftoff_code_flushing, &raw mut (*v8_flags.p()).flush_liftoff_code, false);
    let _no_liftoff_code_flushing = rt::guard(&raw mut no_liftoff_code_flushing);
    let mut max_steps = max_executed_instructions;
    let mut reference_module_zone = rt::room!(Zone);
    Zone::ctor(&raw mut reference_module_zone, Isolate::allocator(isolate), c"wasm reference module".as_ptr());
    let _reference_module_zone = rt::guard(&raw mut reference_module_zone);
    let mut module_ref = DirectHandle_WasmModuleObject::new();
    if !CompileReferenceModule(isolate, wire_bytes, &raw mut max_steps).ToHandle_WasmModuleObject(&raw mut module_ref) {
        return ExecutionResult {
            instance: DirectHandle_WasmInstanceObject::new(),
            exception: unique_ptr_const_i8_array::new_default_delete_const_i8_array_0(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    let mut instance_ref = DirectHandle_WasmInstanceObject::new();
    // Try to instantiate the reference instance, return if it fails.
    {
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"ExecuteAgainstReference".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        if !WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            &raw mut thrower,
            module_ref,
            MaybeDirectHandle_JSReceiver::new(),
            MaybeDirectHandle_Map::new(),
        )
        .ToHandle_WasmInstanceObject(&raw mut instance_ref)
        {
            Isolate::clear_exception(isolate);
            ErrorThrower::Reset(&raw mut thrower);
            return ExecutionResult {
                instance: DirectHandle_WasmInstanceObject::new(),
                exception: unique_ptr_const_i8_array::new_default_delete_const_i8_array_0(),
                result: -1,
                should_execute_non_reference: false,
            };
        }
    }
    // Get the "main" exported function. We checked before that this exists.
    let mut main_function = DirectHandle_WasmExportedFunction::new();
    rt::check!(
        GetExportedFunction(isolate, instance_ref, c"main".as_ptr())
            .ToHandle_WasmExportedFunction(&raw mut main_function),
        V8_Fatal,
        c"testing::GetExportedFunction(isolate, instance_ref, \"main\") .ToHandle(&main_function)"
    );
    let mut oom_callback_data = ExecuteReferenceRun_OomCallbackData {
        isolate,
        max_steps: &raw mut max_steps,
        heap_limit_reached: false,
        initial_limit: 0,
    };
    let heap_limit_callback = ExecuteReferenceRun_Lambda { _empty: 0 };
    Heap::AddNearHeapLimitCallback(
        Isolate::heap(isolate),
        ExecuteReferenceRun_Lambda::to_fn(&raw const heap_limit_callback),
        &raw mut oom_callback_data as *mut rt::c_void,
    );
    let func_data = SharedFunctionInfo::wasm_exported_function_data(
        JSFunction::shared(main_function.op_arrow().op_arrow().op_arrow() as *const JSFunction).op_arrow(),
    );
    let sig = (*vector_WasmFunction::op_index_const(
        &raw const (*WasmTrustedInstanceData::module(
            WasmExportedFunctionData::instance_data(func_data.op_arrow()).op_arrow(),
        ))
        .functions,
        WasmExportedFunctionData::function_index(func_data.op_arrow()) as usize,
    ))
    .sig;
    let mut compiled_args = rt::room!(DirectHandleVector_Object);
    MakeDefaultArguments(&raw mut compiled_args, isolate, sig);
    let _compiled_args = rt::guard(&raw mut compiled_args);
    let mut exception = unique_ptr_const_i8_array::new_default_delete_const_i8_array_0();
    let _exception = rt::guard(&raw mut exception);
    let result_ref = CallWasmFunctionForTesting(
        isolate,
        instance_ref,
        c"main".as_ptr(),
        VectorOf_DirectHandleVector_Object_ref(&raw mut compiled_args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        &raw mut exception,
    );
    let mut execute: bool = true;
    // Reached max steps, do not try to execute the test module as it might
    // never terminate.
    if max_steps < 0 {
        execute = false;
    }
    // If there is nondeterminism, we cannot guarantee the behavior of the test
    // module, and in particular it may not terminate.
    if WasmEngine::clear_nondeterminism() {
        execute = false;
    }
    // Similar to max steps reached, also discard modules that need too much
    // memory.
    Heap::RemoveNearHeapLimitCallback(
        Isolate::heap(isolate),
        ExecuteReferenceRun_Lambda::to_fn(&raw const heap_limit_callback),
        oom_callback_data.initial_limit,
    );
    if oom_callback_data.heap_limit_reached {
        execute = false;
        StackGuard::ClearTerminateExecution(Isolate::stack_guard(isolate));
    }
    if exception.to_bool() {
        if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow, which may happen nondeterministically. We
            // cannot guarantee the behavior of the test module, and in particular it
            // may not terminate.
            execute = false;
        }
    }
    if !execute {
        // Before discarding the module, see if Turbofan runs into any DCHECKs.
        TierUpAllForTesting(
            isolate,
            WasmInstanceObject::trusted_data(
                instance_ref.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        );
        return ExecutionResult {
            instance: DirectHandle_WasmInstanceObject::new(),
            exception: unique_ptr_const_i8_array::new_default_delete_const_i8_array_0(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    ExecutionResult {
        instance: instance_ref,
        exception: unique_ptr_const_i8_array::new(&raw mut exception),
        result: result_ref,
        should_execute_non_reference: true,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteReferenceRun_OomCallbackData {
    pub isolate: *mut Isolate,
    pub max_steps: *mut i32,
    pub heap_limit_reached: bool,
    pub initial_limit: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecuteReferenceRun_Lambda {
    pub _empty: u8,
}

impl ExecuteReferenceRun_Lambda {
    #[inline]
    pub unsafe fn __invoke(raw_data: *mut rt::c_void, current_limit: usize, initial_limit: usize) -> usize {
        Self::call(std::ptr::null::<Self>(), raw_data, current_limit, initial_limit)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        raw_data: *mut rt::c_void,
        current_limit: usize,
        initial_limit: usize,
    ) -> usize {
        let data = raw_data as *mut ExecuteReferenceRun_OomCallbackData;
        if (*data).heap_limit_reached {
            return initial_limit;
        }
        (*data).heap_limit_reached = true;
        (*data).initial_limit = initial_limit;
        // We can not throw an exception directly at this point, so we try to stop
        // execution as soon as possible by
        // 1) requesting termination (on the next stack check, or checked in runtime
        //    functions), and
        // 2) resetting max_steps to 0, which will make the reference run stop on
        //    the next instruction.
        StackGuard::RequestTerminateExecution(Isolate::stack_guard((*data).isolate));
        *(*data).max_steps = 0;
        // Return a generously raised limit to maximize the chance to finish
        // executing until one of the two conditions created above is detected.
        initial_limit.wrapping_mul(4)
    }
}

// This function instantiates and runs the module for the actual, non-reference
// run.
pub unsafe fn ExecuteNonReferenceRun(
    ret: *mut optional_ExecutionResult,
    isolate: *mut Isolate,
    module: *const WasmModule,
    module_object: DirectHandle_WasmModuleObject,
    exported_main: i32,
) {
    let mut instance = DirectHandle_WasmInstanceObject::new();
    {
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"ExecuteNonReferenceRun".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        if !WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            &raw mut thrower,
            module_object,
            MaybeDirectHandle_JSReceiver::new(),
            MaybeDirectHandle_Map::new(),
        )
        .ToHandle_WasmInstanceObject(&raw mut instance)
        {
            rt::check!(ErrorThrower::error(&raw const thrower), V8_Fatal, c"thrower.error()");
            // The only reason to fail this instantiation should be OOM, because
            // there is a previous instantiation in the reference run.
            if !strstr_i8_ptr_i8_ptr_28cc0(ErrorThrower::error_msg(&raw mut thrower), c"Out of memory".as_ptr())
                .is_null()
            {
                // The initial memory size might be too large for instantiation
                // (especially on 32 bit systems), therefore do not treat it as a fuzzer
                // failure.
                *ret = optional_ExecutionResult::new();
                return;
            }
            V8_Fatal(
                c"Instantiation failed unexpectedly: %s".as_ptr(),
                rt::va!(ErrorThrower::error_msg(&raw mut thrower)),
            );
        }
        rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
    }
    let mut exception = unique_ptr_const_i8_array::new_default_delete_const_i8_array_0();
    let _exception = rt::guard(&raw mut exception);
    let sig = (*vector_WasmFunction::op_index_const(&raw const (*module).functions, exported_main as usize)).sig;
    let mut compiled_args = rt::room!(DirectHandleVector_Object);
    MakeDefaultArguments(&raw mut compiled_args, isolate, sig);
    let _compiled_args = rt::guard(&raw mut compiled_args);
    let result = CallWasmFunctionForTesting(
        isolate,
        instance,
        c"main".as_ptr(),
        VectorOf_DirectHandleVector_Object_ref(&raw mut compiled_args)
            .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        &raw mut exception,
    );
    if exception.to_bool() {
        if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow. The reference run didn't have one,
            // otherwise we wouldn't have gotten here; but we have seen cases where
            // TF stack frames are slightly larger and optimized code hence
            // runs into a stack overflow where unoptimized code didn't.
            // Just ignore this, it's not a bug.
            *ret = optional_ExecutionResult::new();
            return;
        }
    }
    *ret = {
        optional_ExecutionResult::new_ExecutionResult_0(
            &mut rt::scoped(ExecutionResult {
                instance,
                exception: unique_ptr_const_i8_array::new(&raw mut exception),
                result,
                should_execute_non_reference: false,
            })
            .0,
        )
    };
}

pub unsafe fn FindExportedMainFunction(module: *const WasmModule, wire_bytes: Vector_const_u8) -> i32 {
    let range_1: *const vector_WasmExport = &raw const (*module).export_table;
    for exp in rt::each(vector_WasmExport::begin_const(range_1).__i_, vector_WasmExport::end_const(range_1).__i_) {
        if (*exp).kind != kExternalFunction {
            continue;
        }
        let name = string_view::new_i8_ptr_usize(
            wire_bytes.begin().offset((*exp).name.offset() as isize) as *const i8,
            (*exp).name.length() as usize,
        );
        if !op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"main".as_ptr(), __size_: 4 }) {
            continue;
        }
        return (*exp).index as i32;
    }
    -1
}

pub unsafe fn GlobalsMatch(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged_WasmTrustedInstanceData,
    ref_instance_data: Tagged_WasmTrustedInstanceData,
    print_difference: bool,
) -> bool {
    let globals_count = vector_WasmGlobal::size(&raw const (*module).globals);
    let mut global_mismatches: i32 = 0;
    for i in 0..globals_count {
        let global: *const WasmGlobal = vector_WasmGlobal::op_index_const(&raw const (*module).globals, i);
        let value = WasmTrustedInstanceData::GetGlobalValue(instance_data.op_arrow(), isolate, global);
        let ref_value = WasmTrustedInstanceData::GetGlobalValue(ref_instance_data.op_arrow(), isolate, global);
        if !ValuesEquivalent(&raw const value, &raw const ref_value, isolate) {
            if print_difference {
                rt::large!(ss, ostringstream);
                ostringstream::ctor(ss);
                let _ss = rt::guard(ss);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"Error: Global variables at index ".as_ptr()),
                        i,
                    ),
                    c" have different values!\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Reference: ".as_ptr());
                PrintValue(ss as *mut ostream, &raw const ref_value);
                op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n  - Actual:    ".as_ptr());
                PrintValue(ss as *mut ostream, &raw const value);
                {
                    rt::temp!(t_1, string);
                    OS::PrintError(
                        c"%s\n".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), ss);
                            t_1.live()
                        })),
                    );
                }
            }
            global_mismatches = global_mismatches.wrapping_add(1);
        }
    }
    global_mismatches == 0
}

// Compares two memory regions efficiently by skipping non-resident pages.
// Processes memory in batches to minimize metadata overhead.
pub unsafe fn sparse_memory_equal(addr1: *mut u8, addr2: *mut u8, total_length: usize) -> bool {
    if total_length == 0 {
        return true;
    }
    let page_size = CommitPageSize();
    let total_pages: usize = rt::div(total_length, page_size);
    // Process in fixed-size stack-allocated batches (32 KB on Windows, 2 KB on
    // POSIX) to avoid large heap allocations when near the OS commit limit.
    let kBatchPages: usize = 1024;
    rt::large!(storage, array_u8_2048);
    let mut page_offset: usize = 0;
    while page_offset < total_pages {
        let batch_pages: usize = kBatchPages.min(total_pages.wrapping_sub(page_offset));
        let batch_addr1: *mut u8 = addr1.add(page_offset.wrapping_mul(page_size));
        let batch_addr2: *mut u8 = addr2.add(page_offset.wrapping_mul(page_size));
        let vec1 = array_u8_2048::data(storage);
        let vec2: *mut u8 = array_u8_2048::data(storage).add(batch_pages);
        let batch_byte_length: usize = batch_pages.wrapping_mul(page_size);
        if mincore(batch_addr1 as *mut rt::c_void, batch_byte_length, vec1) != 0
            || mincore(batch_addr2 as *mut rt::c_void, batch_byte_length, vec2) != 0
        {
            V8_Fatal(c"mincore failed: %s".as_ptr(), rt::va!(strerror(*__errno_location())));
        }
        let is_resident = sparse_memory_equal_Lambda { _empty: 0 };
        for i in 0..batch_pages {
            let p1_res = sparse_memory_equal_Lambda::call(&raw const is_resident, *vec1.add(i));
            let p2_res = sparse_memory_equal_Lambda::call(&raw const is_resident, *vec2.add(i));
            // Compare pages if at least one is resident.
            if !p1_res && !p2_res {
                continue;
            }
            if rt::memcmp(
                batch_addr1.add(i.wrapping_mul(page_size)) as *const rt::c_void,
                batch_addr2.add(i.wrapping_mul(page_size)) as *const rt::c_void,
                page_size,
            ) != 0
            {
                return false;
            }
        }
        page_offset = page_offset.wrapping_add(kBatchPages);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sparse_memory_equal_Lambda {
    pub _empty: u8,
}

impl sparse_memory_equal_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u8) -> bool { (val & 1) != 0 }
}

pub unsafe fn MemoriesMatch(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged_WasmTrustedInstanceData,
    ref_instance_data: Tagged_WasmTrustedInstanceData,
    print_difference: bool,
) -> bool {
    let mut memory_mismatches: i32 = 0;
    let memories_count = vector_WasmMemory::size(&raw const (*module).memories);
    for i in 0..memories_count {
        let memory_index = (*vector_WasmMemory::op_index_const(&raw const (*module).memories, i)).index as i32;
        let memory = WasmTrustedInstanceData::memory_object(instance_data.op_arrow(), memory_index);
        let ref_memory = WasmTrustedInstanceData::memory_object(ref_instance_data.op_arrow(), memory_index);
        let mut store = WasmMemoryObject::backing_store(memory.op_arrow());
        let _store = rt::guard(&raw mut store);
        let mut ref_store = WasmMemoryObject::backing_store(ref_memory.op_arrow());
        let _ref_store = rt::guard(&raw mut ref_store);
        let memory_size =
            BackingStore::byte_length(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut store), memory_order_relaxed);
        let ref_memory_size = BackingStore::byte_length(
            CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut ref_store),
            memory_order_relaxed,
        );
        if ref_memory_size != memory_size {
            memory_mismatches = memory_mismatches.wrapping_add(1);
            if print_difference {
                rt::large!(ss, ostringstream);
                ostringstream::ctor(ss);
                let _ss = rt::guard(ss);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"Error: Memories at index ".as_ptr()),
                        i,
                    ),
                    c" have different sizes!\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Reference: ".as_ptr()),
                        ref_memory_size,
                    ),
                    c" bytes\n;".as_ptr(),
                );
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Actual:    ".as_ptr()),
                            memory_size,
                        ),
                        c" bytes".as_ptr(),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                {
                    rt::temp!(t_1, string);
                    OS::PrintError(
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), ss);
                            t_1.live()
                        })),
                    );
                }
            }
            continue;
        }
        let data = BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut store)) as *mut u8;
        let ref_data =
            BackingStore::buffer_start(CppGCManaged_BackingStore_Ptr::op_arrow(&raw mut ref_store)) as *mut u8;
        let memory_equal = sparse_memory_equal(ref_data, data, memory_size);
        if memory_equal {
            continue;
        }
        memory_mismatches = memory_mismatches.wrapping_add(1);
        if !print_difference {
            continue;
        }
        let block_size: i32 = 16;
        let print_mem_block = MemoriesMatch_Lambda { _empty: 0 };
        if memory_size != 0 {
            rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
            rt::check!(!ref_data.is_null(), V8_Fatal, c"(ref_data) != nullptr");
            let mut j: usize = 0;
            while j < memory_size {
                if rt::memcmp(
                    ref_data.add(j) as *const rt::c_void,
                    data.add(j) as *const rt::c_void,
                    block_size as usize,
                ) != 0
                {
                    rt::large!(ss, ostringstream);
                    ostringstream::ctor(ss);
                    let _ss_2 = rt::guard(ss);
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(
                                        ostream::__Cr_op_shl_fn_912af(
                                            op_shl_char_traits_i8_i8_ptr(
                                                ostream::op_shl_usize(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_usize(
                                                            ostream::__Cr_op_shl_fn_912af(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    ss as *mut ostream,
                                                                    c"Error: Memory difference found in range 0x"
                                                                        .as_ptr(),
                                                                ),
                                                                Some(hex),
                                                            ),
                                                            j,
                                                        ),
                                                        c"-0x".as_ptr(),
                                                    ),
                                                    j.wrapping_add(block_size as usize),
                                                ),
                                                c" (".as_ptr(),
                                            ),
                                            Some(dec),
                                        ),
                                        j,
                                    ),
                                    c"-".as_ptr(),
                                ),
                                j.wrapping_add(block_size as usize),
                            ),
                            c")!\n".as_ptr(),
                        ),
                        Some(hex),
                    );
                    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Reference: ".as_ptr());
                    MemoriesMatch_Lambda::call(&raw const print_mem_block, ss as *mut ostream, ref_data.add(j));
                    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n  - Actual:    ".as_ptr());
                    MemoriesMatch_Lambda::call(&raw const print_mem_block, ss as *mut ostream, data.add(j));
                    ostream::__Cr_op_shl_fn_912af(ss as *mut ostream, Some(dec));
                    op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n               ".as_ptr());
                    for k in 0..block_size as usize {
                        if *ref_data.add(j.wrapping_add(k)) != *data.add(j.wrapping_add(k)) {
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"^^ ".as_ptr());
                        } else {
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"   ".as_ptr());
                        }
                        if k.wrapping_add(1) % 4 == 0 {
                            op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c" ".as_ptr());
                        }
                    }
                    {
                        rt::temp!(t_2, string);
                        OS::PrintError(
                            c"%s\n".as_ptr(),
                            rt::va!(string::c_str({
                                ostringstream::str__const(t_2.p(), ss);
                                t_2.live()
                            })),
                        );
                    }
                }
                j = j.wrapping_add(block_size as usize);
            }
        }
    }
    memory_mismatches == 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoriesMatch_Lambda {
    pub _empty: u8,
}

impl MemoriesMatch_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, os: *mut ostream, buffer: *const u8) {
        for k in 0..16usize {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    crate::lib::iomanip::op_shl_char_traits_i8(
                        op_shl_i8_char_traits_i8(os, setw(2)),
                        setfill_i8(b'0' as i8),
                    ),
                    *buffer.add(k) as u32,
                ),
                c" ".as_ptr(),
            );
            if k.wrapping_add(1) % 4 == 0 {
                op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr());
            }
        }
    }
}

pub unsafe fn TablesMatch(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: Tagged_WasmTrustedInstanceData,
    ref_instance_data: Tagged_WasmTrustedInstanceData,
    print_difference: bool,
) -> bool {
    let tables_count = vector_WasmTable::size(&raw const (*module).tables);
    let tables = WasmTrustedInstanceData::tables(instance_data.op_arrow());
    let ref_tables = WasmTrustedInstanceData::tables(ref_instance_data.op_arrow());
    let mut table_mismatches: i32 = 0;
    for i in 0..tables_count {
        let table_index = i as i32;
        let table = Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                tables.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let ref_table = Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                ref_tables.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let length = WasmTableObject::current_length(table.op_arrow());
        let ref_length = WasmTableObject::current_length(ref_table.op_arrow());
        if ref_length != length {
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::large!(ss, ostringstream);
                ostringstream::ctor(ss);
                let _ss = rt::guard(ss);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"Error: Tables at index ".as_ptr()),
                        i,
                    ),
                    c" have different lengths!\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Reference: ".as_ptr()),
                        ref_length,
                    ),
                    c"\n".as_ptr(),
                );
                ostream::__Cr_op_shl_fn_54236(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Actual:    ".as_ptr()),
                        length,
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                {
                    rt::temp!(t_1, string);
                    OS::PrintError(
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), ss);
                            t_1.live()
                        })),
                    );
                }
            }
            continue;
        }
        let table_entries = WasmTableObject::entries(table.op_arrow());
        let ref_table_entries = WasmTableObject::entries(ref_table.op_arrow());
        for j in 0..length {
            // TODO(clemensb): Avoid handle allocation.
            let entry = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    table_entries.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    j as u32,
                ),
                isolate,
            );
            let ref_entry = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    ref_table_entries.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    j as u32,
                ),
                isolate,
            );
            // TODO(clemensb): Avoid putting Tuple2 in WasmValue.
            rt::large!(value, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                value,
                entry,
                WasmTableObject::canonical_type(table.op_arrow(), module),
            );
            rt::large!(ref_value, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                ref_value,
                ref_entry,
                WasmTableObject::canonical_type(ref_table.op_arrow(), module),
            );
            // Tuple2 is used as placeholder in tables (see
            // `WasmTableObject::SetFunctionTablePlaceholder`). They reference the
            // instance and the function index; just check the stored function index.
            if !IsWasmNull(entry.op_deref()) && IsTuple2(entry.op_deref()) {
                if !IsWasmNull(ref_entry.op_deref())
                    && IsTuple2(ref_entry.op_deref())
                    && Tuple2::value2(
                        Cast_Tuple2_Object_Tagged(entry.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    )
                    .base
                    .op_eq_1_usize(
                        Tuple2::value2(
                            Cast_Tuple2_Object_Tagged(ref_entry.op_deref(), SourceLocation::CurrentIfDebug())
                                .op_arrow(),
                        )
                        .base,
                    )
                {
                    continue;
                }
            } else if ValuesEquivalent(value, ref_value, isolate) {
                continue;
            }
            table_mismatches = table_mismatches.wrapping_add(1);
            if print_difference {
                rt::large!(ss, ostringstream);
                ostringstream::ctor(ss);
                let _ss_2 = rt::guard(ss);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ss as *mut ostream,
                                    c"Error: Table entries at index ".as_ptr(),
                                ),
                                j,
                            ),
                            c" of table ".as_ptr(),
                        ),
                        i,
                    ),
                    c" have different values!\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"  - Reference: ".as_ptr());
                PrintValue(ss as *mut ostream, ref_value);
                op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\n  - Actual:    ".as_ptr());
                PrintValue(ss as *mut ostream, value);
                {
                    rt::temp!(t_2, string);
                    OS::PrintError(
                        c"%s\n".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_2.p(), ss);
                            t_2.live()
                        })),
                    );
                }
            }
        }
    }
    table_mismatches == 0
}

pub unsafe fn ExecuteAgainstReference(
    isolate: *mut Isolate,
    module_object: DirectHandle_WasmModuleObject,
    max_executed_instructions: i32,
) -> i32 {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut native_module = WasmModuleObject::native_module(module_object.op_arrow().op_arrow().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_NativeModule_Ptr::op_arrow(&raw mut native_module));
    let exported_main = FindExportedMainFunction(module, wire_bytes);
    if exported_main < 0 {
        return -1;
    }
    // We do not instantiate the module if there is a start function, because a
    // start function can contain an infinite loop which we cannot handle.
    if (*module).start_function_index >= 0 {
        return -1;
    }
    let mut ref_result = ExecuteReferenceRun(isolate, wire_bytes, exported_main, max_executed_instructions);
    let _ref_result = rt::guard(&raw mut ref_result);
    if !ref_result.should_execute_non_reference {
        return -1;
    }
    let mut result_opt = rt::room!(optional_ExecutionResult);
    ExecuteNonReferenceRun(&raw mut result_opt, isolate, module, module_object, exported_main);
    let _result_opt = rt::guard(&raw mut result_opt);
    if !optional_ExecutionResult::to_bool(&raw const result_opt) {
        // The execution of non-reference run can fail if it runs OOM during
        // instantiation or overflows the stack.
        return -1;
    }
    let result: *const ExecutionResult = optional_ExecutionResult::op_deref(&raw mut result_opt);
    // Also the second run can hit nondeterminism which was not hit before (when
    // growing memory). In that case, do not compare results.
    // TODO(384781857): Due to nondeterminism, the second run could even not
    // terminate. If this happens often enough we should do something about this.
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    if !op_eq_const_i8_array_569b(ref_result.exception, std::ptr::null_mut::<rt::c_void>())
        != !op_eq_const_i8_array_569b((*result).exception, std::ptr::null_mut::<rt::c_void>())
        || (ref_result.exception.to_bool() && strcmp(ref_result.exception.get(), (*result).exception.get()) != 0)
    {
        V8_Fatal(
            c"Exception mismatch! Expected: <%s>; got: <%s>".as_ptr(),
            rt::va!(
                if ref_result.exception.to_bool() { ref_result.exception.get() } else { c"<no exception>".as_ptr() },
                if (*result).exception.to_bool() { (*result).exception.get() } else { c"<no exception>".as_ptr() }
            ),
        );
    }
    if !(*result).exception.to_bool() {
        let _cmp = CmpEQImpl_i32_i32(ref_result.result, (*result).result);
        rt::check!(_cmp, V8_Fatal, c"ref_result.result == result.result");
    }
    let instance_data = WasmInstanceObject::trusted_data(
        (*result).instance.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let ref_instance_data = WasmInstanceObject::trusted_data(
        ref_result.instance.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let globals_match: bool = GlobalsMatch(isolate, module, instance_data, ref_instance_data, true);
    let memories_match: bool = MemoriesMatch(isolate, module, instance_data, ref_instance_data, true);
    let tables_match: bool = TablesMatch(isolate, module, instance_data, ref_instance_data, true);
    if globals_match && memories_match && tables_match {
        return 0;
    }
    if !tables_match && (globals_match && memories_match) {
        rt::fatal!(V8_Fatal, c"\nMismatch detected in tables! Tracing for tables is not implemented yet.");
    }
    OS::PrintError(
        c"\nMismatch detected in global variables, memories or tables - rerunning with tracing enabled.\n".as_ptr(),
        rt::va!(),
    );
    let should_trace_globals: bool = !globals_match;
    let should_trace_memory: bool = !memories_match;
    // Disable module cache so that the module is actually recompiled and the
    // runtime calls for tracing are generated.
    let mut no_native_module_cache = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(&raw mut no_native_module_cache, &raw mut (*v8_flags.p()).wasm_native_module_cache, false);
    let _no_native_module_cache = rt::guard(&raw mut no_native_module_cache);
    let mut trace_globals_scope = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(
        &raw mut trace_globals_scope,
        &raw mut (*v8_flags.p()).trace_wasm_globals,
        should_trace_globals,
    );
    let _trace_globals_scope = rt::guard(&raw mut trace_globals_scope);
    let mut trace_memory_scope = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(&raw mut trace_memory_scope, &raw mut (*v8_flags.p()).trace_wasm_memory, should_trace_memory);
    let _trace_memory_scope = rt::guard(&raw mut trace_memory_scope);
    let traces: *mut WasmTracesForTesting = GetWasmTracesForTesting();
    // This flag makes sure the runtime functions store the traces instead of
    // printing them to stdout.
    (*traces).should_store_trace = true;
    if Isolate::has_exception(isolate) {
        Isolate::clear_exception(isolate);
    }
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    let mut ref_result_traced = ExecuteReferenceRun(isolate, wire_bytes, exported_main, max_executed_instructions);
    let _ref_result_traced = rt::guard(&raw mut ref_result_traced);
    rt::check!(
        ref_result_traced.should_execute_non_reference,
        V8_Fatal,
        c"ref_result_traced.should_execute_non_reference"
    );
    // Copy the traces from the reference run to preserve them.
    let mut ref_memory_trace = MemoryTrace::new_MemoryTrace_ref(&raw mut (*traces).memory_trace);
    let _ref_memory_trace = rt::guard(&raw mut ref_memory_trace);
    let mut ref_global_trace = GlobalTrace::new_GlobalTrace_ref(&raw mut (*traces).global_trace);
    let _ref_global_trace = rt::guard(&raw mut ref_global_trace);
    // Reset the vectors to store the traces for the actual run.
    MemoryTrace::clear(&raw mut (*traces).memory_trace);
    GlobalTrace::clear(&raw mut (*traces).global_trace);
    let mut module_object_traced = DirectHandle_WasmModuleObject::new();
    {
        let mut thrower = rt::room!(ErrorThrower);
        ErrorThrower::ctor(&raw mut thrower, isolate, c"ExecuteAgainstReference (traced compile)".as_ptr());
        let _thrower = rt::guard(&raw mut thrower);
        let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
        let maybe_module: MaybeDirectHandle_WasmModuleObject = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_3, UniqueArray_u8);
            rt::temp!(t_2, UniqueArray_const_u8);
            WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                enabled_features,
                {
                    CompileTimeImportsForFuzzing(t_1.p());
                    t_1.live()
                },
                &raw mut thrower,
                {
                    UniqueArray_const_u8::ctor_u8(t_2.p(), {
                        UniqueCopyOf_Vector_const_u8(t_3.p(), wire_bytes);
                        t_3.live()
                    });
                    t_2.live()
                },
                string_view::__Cr_new_41bb1(),
                MaybeDirectHandle_Map::new(),
            )
        };
        module_object_traced = maybe_module.ToHandleChecked();
        rt::check!(!ErrorThrower::error(&raw const thrower), V8_Fatal, c"!thrower.error()");
    }
    let mut result_traced_opt = rt::room!(optional_ExecutionResult);
    ExecuteNonReferenceRun(&raw mut result_traced_opt, isolate, module, module_object_traced, exported_main);
    let _result_traced_opt = rt::guard(&raw mut result_traced_opt);
    rt::check!(optional_ExecutionResult::to_bool(&raw const result_traced_opt), V8_Fatal, c"result_traced_opt");
    let result_traced: *const ExecutionResult = optional_ExecutionResult::op_deref(&raw mut result_traced_opt);
    let instance_data_traced = WasmInstanceObject::trusted_data(
        (*result_traced).instance.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let ref_instance_data_traced = WasmInstanceObject::trusted_data(
        ref_result_traced.instance.op_arrow().op_arrow().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let globals_match_traced = GlobalsMatch(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    let memories_match_traced = MemoriesMatch(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    if globals_match_traced && memories_match_traced {
        rt::fatal!(V8_Fatal, c"Mismatch disappeared when re-running with tracing enabled.");
    }
    let mut memory_trace = MemoryTrace::new_MemoryTrace_ref(&raw mut (*traces).memory_trace);
    let _memory_trace = rt::guard(&raw mut memory_trace);
    let mut global_trace = GlobalTrace::new_GlobalTrace_ref(&raw mut (*traces).global_trace);
    let _global_trace = rt::guard(&raw mut global_trace);
    if should_trace_memory {
        rt::large!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss = rt::guard(ss);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\nMemory trace.\n".as_ptr());
        CompareAndPrintMemoryTraces(
            &raw mut memory_trace,
            &raw mut ref_memory_trace,
            CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module),
            ss as *mut ostream,
        );
        {
            rt::temp!(t_4, string);
            OS::PrintError(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_4.p(), ss);
                    t_4.live()
                })),
            );
        }
    }
    if should_trace_globals {
        rt::large!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\nGlobal trace.\n".as_ptr());
        CompareAndPrintGlobalTraces(
            &raw mut global_trace,
            &raw mut ref_global_trace,
            CppGCManaged_NativeModule_Ptr::raw(&raw mut native_module),
            ss as *mut ostream,
        );
        {
            rt::temp!(t_5, string);
            OS::PrintError(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_5.p(), ss);
                    t_5.live()
                })),
            );
        }
    }
    if !tables_match {
        OS::PrintError(c"\nTracing for tables is not implemented yet.".as_ptr(), rt::va!());
    }
    rt::fatal!(V8_Fatal, c"Execution mismatch. Tracing has been printed.")
}

pub unsafe fn GenerateTestCase(isolate: *mut Isolate, wire_bytes: ModuleWireBytes, compiles: bool) {
    rt::large!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    GenerateTestCase_StdoutStream_ref(
        os,
        isolate,
        wire_bytes,
        compiles,
        false,
        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
    );
    ostream::flush(os as *mut ostream);
}

pub unsafe fn GenerateTestCase_StdoutStream_ref(
    os: *mut StdoutStream,
    isolate: *mut Isolate,
    wire_bytes: ModuleWireBytes,
    compiles: bool,
    emit_call_main: bool,
    extra_flags: string_view,
) {
    // Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
    // this case we do not want multiple outputs by this function.
    // Similarly if we explicitly execute the same test multiple times (via
    // `-runs=N`).
    if __atomic_base_bool_0::exchange(
        GenerateTestCase_did_output_before.p() as *mut __atomic_base_bool_0,
        true,
        memory_order_seq_cst,
    ) {
        return;
    }
    let kVerifyFunctions: bool = false;
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let mut unused_detected_features = WasmDetectedFeatures::new();
    let mut module_res = rt::room!(Result__shared_ptr_WasmModule);
    DecodeWasmModule(
        &raw mut module_res,
        enabled_features,
        wire_bytes.module_bytes(),
        kVerifyFunctions,
        &raw mut unused_detected_features,
    );
    let _module_res = rt::guard(&raw mut module_res);
    if !Result__shared_ptr_WasmModule::ok(&raw const module_res) {
        V8_Fatal(
            c"Check failed: %s.".as_ptr(),
            rt::va!(string::c_str(WasmError::message(Result__shared_ptr_WasmModule::error_const(
                &raw const module_res
            )))),
        );
    }
    let module: *mut WasmModule = (*Result__shared_ptr_WasmModule::value_const(&raw const module_res)).get();
    rt::check!(!module.is_null(), V8_Fatal, c"(module) != nullptr");
    let mut allocator = rt::room!(AccountingAllocator);
    AccountingAllocator::ctor(&raw mut allocator);
    let _allocator = rt::guard(&raw mut allocator);
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, &raw mut allocator, c"constant expression zone".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    rt::large!(out, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(out);
    let _out = rt::guard(out);
    rt::large!(names, NamesProvider);
    NamesProvider::ctor(names, module, wire_bytes.module_bytes());
    let _names = rt::guard(names);
    rt::large!(disassembler, MjsunitModuleDis);
    MjsunitModuleDis::ctor(disassembler, out, module, names, wire_bytes, &raw mut allocator, !compiles);
    let _disassembler = rt::guard(disassembler);
    MjsunitModuleDis::PrintModule(disassembler, extra_flags, emit_call_main);
    let offsets: bool = false;
    MultiLineStringBuilder::WriteTo(out, os as *mut ostream, offsets, std::ptr::null_mut::<vector_u32>());
}

// Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
// this case we do not want multiple outputs by this function.
// Similarly if we explicitly execute the same test multiple times (via
// `-runs=N`).
pub static GenerateTestCase_did_output_before: rt::Global<atomic_bool> = rt::Global::zeroed();

pub static kDummyModuleWireBytes: rt::Global<[u8; 28]> = rt::Global::new([
    kWasmMagic as u8,
    (kWasmMagic >> 8) as u8,
    (kWasmMagic >> 16) as u8,
    (kWasmMagic >> 24) as u8,
    kWasmVersion as u8,
    (kWasmVersion >> 8) as u8,
    (kWasmVersion >> 16) as u8,
    (kWasmVersion >> 24) as u8,
    kTypeSectionCode as u8,
    18,
    2 & ((1 << 7) - 1),
    kWasmRecursiveTypeGroupCode,
    2 & ((1 << 7) - 1),
    kWasmArrayTypeCode,
    kF32Code,
    1,
    kWasmSubtypeCode,
    0,
    kWasmStructTypeCode,
    2 & ((1 << 7) - 1),
    kI64Code,
    0,
    kExternRefCode,
    0,
    kWasmFunctionTypeCode,
    0,
    1,
    kI32Code,
]);

pub unsafe fn AddDummyTypesToTypeCanonicalizer(isolate: *mut Isolate) {
    let type_count = TypeCanonicalizer::GetCurrentNumberOfTypes(GetTypeCanonicalizer());
    let is_valid: bool = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::SyncValidate(
            GetWasmEngine(),
            isolate,
            WasmEnabledFeatures::new(),
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            VectorOf_u8_array_ref(kDummyModuleWireBytes.p()).to_Vector_const_u8_u8(),
        )
    };
    rt::check!(is_valid, V8_Fatal, c"is_valid");
    let _cmp = CmpGTImpl_usize_usize(TypeCanonicalizer::GetCurrentNumberOfTypes(GetTypeCanonicalizer()), type_count);
    rt::check!(_cmp, V8_Fatal, c"GetTypeCanonicalizer()->GetCurrentNumberOfTypes() > type_count");
}

pub unsafe fn EnableExperimentalWasmFeatures(isolate: *mut crate::include::v8_isolate::Isolate) {
    // Call the constructor exactly once (per process!). The compiler will
    // properly synchronize this.
    if EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard.begin() {
        *EnableExperimentalWasmFeatures_one_time_enable_experimental_features.p() =
            EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures::new(isolate);
        EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard.end();
    }
    let _cmp = CmpEQImpl_const_Isolate_ptr_Isolate_ptr(
        (*EnableExperimentalWasmFeatures_one_time_enable_experimental_features.p()).isolate,
        isolate,
    );
    rt::check!(_cmp, V8_Fatal, c"one_time_enable_experimental_features.isolate == isolate");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures {
    pub isolate: *const crate::include::v8_isolate::Isolate,
}

impl EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures {
    #[inline]
    pub unsafe fn new(isolate: *mut crate::include::v8_isolate::Isolate) -> Self {
        let this = Self { isolate: isolate };
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_stringref, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_imported_strings_utf8, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_acquire_release, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_compact_imports, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_custom_descriptors, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_wide_arithmetic, true);
        // The "pure Wasm" part of this proposal is considered ready for
        // fuzzing, the JS-related part (prototypes etc) not yet.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_custom_descriptors, true);
        // Fuzz revectorization, which is otherwise still considered experimental.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_revectorize, true);
        // Enforce implications from enabling features.
        FlagList::EnforceFlagImplications();
        // Last, install any conditional features. Implications are handled
        // implicitly.
        crate::include::v8_isolate::Isolate::InstallConditionalFeatures(
            isolate,
            crate::include::v8_isolate::Isolate::GetCurrentContext(isolate),
        );
        this
    }
}

// Call the constructor exactly once (per process!). The compiler will
// properly synchronize this.
pub static EnableExperimentalWasmFeatures_one_time_enable_experimental_features: rt::Global<
    EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures,
> = rt::Global::zeroed();

pub static EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub unsafe fn ResetTypeCanonicalizer(isolate: *mut crate::include::v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    // Make sure that there are no NativeModules left referencing the canonical
    // types. Collecting NativeModules can require two rounds of GC.
    let mut i: i32 = 0;
    while i < 2 && WasmEngine::NativeModuleCount(GetWasmEngine()) != 0 {
        {
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, Isolate::heap(i_isolate));
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
            crate::include::v8_isolate::Isolate::RequestGarbageCollectionForTesting(
                isolate,
                crate::include::v8_isolate::Isolate::kFullGarbageCollection,
            );
        }
        i = i.wrapping_add(1);
    }
    TypeCanonicalizer::EmptyStorageForTesting(GetTypeCanonicalizer());
    TypeCanonicalizer::ClearWasmCanonicalTypesForTesting(i_isolate);
    AddDummyTypesToTypeCanonicalizer(i_isolate);
}

impl WasmExecutionFuzzer {
    pub unsafe fn FuzzWasmModule(this: *mut Self, mut data: Vector_const_u8, require_valid: bool) -> i32 {
        let support = FuzzerSupport::Get();
        let isolate = FuzzerSupport::GetIsolate(support);
        // Strictly enforce the input size limit. Note that setting "max_len" on the
        // fuzzer target is not enough, since different fuzzers are used and not all
        // respect that limit.
        if data.size() > ((**(this as *const *const WasmExecutionFuzzer_vtable)).max_input_size)(this) {
            return -1;
        }
        let i_isolate = isolate as *mut Isolate;
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, FuzzerSupport::GetContext(support));
        let _context_scope = rt::guard(&raw mut context_scope);
        // We explicitly enable staged WebAssembly features here to increase fuzzer
        // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
        // the flag by itself.
        EnableExperimentalWasmFeatures(isolate);
        // Allow mixed old and new EH instructions in the same module for fuzzing, to
        // help us test the interaction between the two EH proposals without requiring
        // multiple modules.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing, true);
        let mut allocator = rt::room!(AccountingAllocator);
        AccountingAllocator::ctor(&raw mut allocator);
        let _allocator = rt::guard(&raw mut allocator);
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, &raw mut allocator, c"FuzzWasmModule".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        // The first byte specifies which flags are set.
        let mut flags_byte = if data.empty() { 0i32 } else { *data.op_index(0) as i32 } as u8;
        if !data.empty() {
            Vector_const_u8::op_add_assign(&raw mut data, 1);
        }
        // Enable Wasm type assertions half the time.
        let assert_types: bool = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        let mut assert_types_scope = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut assert_types_scope, &raw mut (*v8_flags.p()).wasm_assert_types, assert_types);
        let _assert_types_scope = rt::guard(&raw mut assert_types_scope);
        // Enable rescheduling of operations in the Turboshaft graph half the time.
        let turbofan_random_rescheduling: bool = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        let mut rescheduling_scope = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut rescheduling_scope,
            &raw mut (*v8_flags.p()).wasm_random_rescheduling,
            turbofan_random_rescheduling,
        );
        let _rescheduling_scope = rt::guard(&raw mut rescheduling_scope);
        // The next byte specifies some internal configuration, like which function
        // is compiled with which compiler.
        let mut configuration_byte = if data.empty() { 0i32 } else { *data.op_index(0) as i32 } as u8;
        if !data.empty() {
            Vector_const_u8::op_add_assign(&raw mut data, 1);
        }
        // Derive the compiler configuration for the first four functions from the
        // configuration byte, to choose for each function between:
        // 0: TurboFan
        // 1: Liftoff
        // 2: Liftoff for debugging
        let mut tier_mask: u8 = 0;
        let mut debug_mask: u8 = 0;
        let mut i: i32 = 0;
        while i < 4 {
            let compiler_config: i32 = configuration_byte as i32 % 3;
            tier_mask |= ((compiler_config == 0) as i32).wrapping_shl(i as u32) as u8;
            debug_mask |= ((compiler_config == 2) as i32).wrapping_shl(i as u32) as u8;
            i = i.wrapping_add(1);
            configuration_byte = (configuration_byte as i32 / 3) as u8;
        }
        configuration_byte = 0;
        // The purpose of setting the tier mask (which affects the initial
        // compilation of each function) is to deterministically test a combination
        // of Liftoff and Turbofan.
        let mut tier_mask_scope = rt::room!(FlagScope_i32);
        FlagScope_i32::ctor(
            &raw mut tier_mask_scope,
            &raw mut (*v8_flags.p()).wasm_tier_mask_for_testing,
            tier_mask as i32,
        );
        let _tier_mask_scope = rt::guard(&raw mut tier_mask_scope);
        let mut debug_mask_scope = rt::room!(FlagScope_i32);
        FlagScope_i32::ctor(
            &raw mut debug_mask_scope,
            &raw mut (*v8_flags.p()).wasm_debug_mask_for_testing,
            debug_mask as i32,
        );
        let _debug_mask_scope = rt::guard(&raw mut debug_mask_scope);
        let mut buffer = ZoneBuffer::new(&raw mut zone, ZoneBuffer::kInitialSize);
        if !((**(this as *const *const WasmExecutionFuzzer_vtable)).GenerateModule)(
            this,
            i_isolate,
            &raw mut zone,
            data,
            &raw mut buffer,
        ) {
            return -1;
        }
        SyncCompileAndExecuteAgainstReference(
            isolate,
            VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8(),
            require_valid,
        )
    }
}

pub unsafe fn SyncCompileAndExecuteAgainstReference(
    isolate: *mut crate::include::v8_isolate::Isolate,
    wire_bytes: Vector_const_u8,
    require_valid: bool,
) -> i32 {
    let i_isolate = isolate as *mut Isolate;
    // Clear recursive groups: The fuzzer creates random types in every run. These
    // are saved as recursive groups as part of the type canonicalizer, but types
    // from previous runs just waste memory.
    ResetTypeCanonicalizer(isolate);
    // Clear any exceptions from a prior run.
    if Isolate::has_exception(i_isolate) {
        Isolate::clear_exception(i_isolate);
    }
    let mut try_catch = rt::room!(TryCatch);
    TryCatch::ctor(&raw mut try_catch, isolate);
    let _try_catch = rt::guard(&raw mut try_catch);
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let enabled_features = WasmEnabledFeatures::FromIsolate(i_isolate);
    let valid: bool = {
        rt::temp!(t_1, CompileTimeImports);
        WasmEngine::SyncValidate(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            wire_bytes,
        )
    };
    if (*v8_flags.p()).wasm_fuzzer_gen_test.to_bool() {
        GenerateTestCase(i_isolate, ModuleWireBytes::new(wire_bytes), valid);
    }
    let mut eager_compile = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(&raw mut eager_compile, &raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
    let _eager_compile = rt::guard(&raw mut eager_compile);
    // We want to keep dynamic tiering enabled because that changes the code
    // Liftoff generates as well as optimizing compilers' behavior (especially
    // around inlining). We switch it to synchronous mode to avoid the
    // nondeterminism of background jobs finishing at random times.
    let mut sync_tier_up = rt::room!(FlagScope_bool);
    FlagScope_bool::ctor(&raw mut sync_tier_up, &raw mut (*v8_flags.p()).wasm_sync_tier_up, true);
    let _sync_tier_up = rt::guard(&raw mut sync_tier_up);
    let mut thrower = rt::room!(ErrorThrower);
    ErrorThrower::ctor(&raw mut thrower, i_isolate, c"WasmFuzzerSyncCompile".as_ptr());
    let _thrower = rt::guard(&raw mut thrower);
    let compiled_module: MaybeDirectHandle_WasmModuleObject = {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_4, UniqueArray_u8);
        rt::temp!(t_3, UniqueArray_const_u8);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_2.p());
                t_2.live()
            },
            &raw mut thrower,
            {
                UniqueArray_const_u8::ctor_u8(t_3.p(), {
                    UniqueCopyOf_Vector_const_u8(t_4.p(), wire_bytes);
                    t_4.live()
                });
                t_3.live()
            },
            string_view::__Cr_new_41bb1(),
            MaybeDirectHandle_Map::new(),
        )
    };
    let _cmp = CmpEQImpl_bool_bool(valid, !compiled_module.is_null());
    rt::check!(_cmp, V8_Fatal, c"valid == !compiled_module.is_null()");
    let _cmp = CmpEQImpl_bool_bool(!valid, ErrorThrower::error(&raw const thrower));
    rt::check!(_cmp, V8_Fatal, c"!valid == thrower.error()");
    if require_valid && !valid {
        V8_Fatal(
            c"Generated module should validate, but got: %s".as_ptr(),
            rt::va!(ErrorThrower::error_msg(&raw mut thrower)),
        );
    }
    ErrorThrower::Reset(&raw mut thrower);
    // Do not execute invalid modules, and return `-1` to avoid adding them to the
    // corpus. Even though invalid modules are also somewhat interesting to fuzz,
    // we will get them often enough via mutations, so we do not add them to the
    // corpus.
    if !valid {
        return -1;
    }
    ExecuteAgainstReference(i_isolate, compiled_module.ToHandleChecked(), kDefaultMaxFuzzerExecutedInstructions)
}

pub const kDefaultMaxFuzzerExecutedInstructions: i32 = 1_000_000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer_vtable {
    pub destroy: unsafe fn(*mut WasmExecutionFuzzer),
    pub delete: unsafe fn(*mut WasmExecutionFuzzer),
    pub max_input_size: unsafe fn(*const WasmExecutionFuzzer) -> usize,
    pub GenerateModule:
        unsafe fn(*mut WasmExecutionFuzzer, *mut Isolate, *mut Zone, Vector_const_u8, *mut ZoneBuffer) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer {
    pub vptr: *const rt::Table,
}
