// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/fuzzer-common.cc, test/common/wasm/fuzzer-common.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{__errno_location, mincore, strcmp, strerror};
use crate::include::v8_context::Context_Scope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate_Scope;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_9506};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{unique_ptr_DebugSideTable, unique_ptr_const_i8_array};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ExecutionResult_0};
use crate::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_StdoutStream_Brief_0, op_shl_i8_array_ref};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_get_T_616_631ff, __Cr_get_T_616_81f49, pair,
};
use crate::lib::__vector::vector::{
    GlobalTrace, MemoryTrace, vector_BigO, vector_ElementOfImplCorpusType, vector_WasmExport, vector_WasmFunction,
    vector_WasmGlobal, vector_WasmMemory, vector_WasmTable, vector_pair_WasmValue_WasmValue,
    vector_variant_WasmValue_PrintSymbol,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_WasmValue_WasmValue};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{string, strstr_i8_ptr_i8_ptr_28cc0};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{__hash_map_iterator, unordered_map_usize_usize};
use crate::lib::unordered_set::unordered_set_usize;
use crate::lib::variant::{__Cr_get_T_1393_641f3, variant_WasmValue_PrintSymbol};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpGTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_904f3,
};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, base_UniqueCopyOf_T_189_36b79};
use crate::src::base::vector::{VectorOf_DirectHandleVector_Object_ref, base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::codegen::cpu_features::{CpuFeatures, SSE4_1};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagList, FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::{
    HeapObject, IsString, IsTuple2, IsWasmArray, IsWasmCustomMap, IsWasmFuncRef, IsWasmStruct,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Brief, Object};
use crate::src::objects::oddball_predicates::{IsNull, IsWasmNull};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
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
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};
use crate::src::wasm::wasm_module_builder::ZoneBuffer;
use crate::src::wasm::wasm_objects::{
    WasmArray, WasmCustomMap, WasmExportedFunction, WasmExportedFunctionData, WasmFuncRef, WasmInstanceObject,
    WasmInternalFunction, WasmMemoryObject, WasmModuleObject, WasmStruct, WasmTableObject, WasmTrustedInstanceData,
    WasmTypeInfo,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result__shared_ptr_WasmModule, WasmError};
use crate::src::wasm::wasm_tier::kForDebugging;
use crate::src::wasm::wasm_tracing::{
    GetWasmTracesForTesting, GlobalTraceEntry, MemoryTraceEntry, PrintGlobalTraceString, PrintMemoryTraceString,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::lib::__memory::unique_ptr::op_eq_const_i8_array_569b;
use crate::test_::common::copies::lib::variant::get_if_PrintSymbol_0956;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::wasm_module_runner::{
    CallWasmFunctionForTesting, GetExportedFunction, MakeDefaultArguments,
};
use crate::test_::fuzzer::fuzzer_support::FuzzerSupport;
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitModuleDis;

/// This has to come after windows.h.
pub unsafe fn CompileAllFunctionsForReferenceExecution(native_module: *mut NativeModule, max_steps: *mut i32) -> bool {
    let module = NativeModule::module(native_module);
    rt::local!(code_ref_scope, WasmCodeRefScope);
    WasmCodeRefScope::ctor(code_ref_scope);
    let _code_ref_scope = rt::guard(code_ref_scope);
    let mut env = CompilationEnv::ForModule(native_module);
    let _env = rt::guard(&raw mut env);
    let wire_bytes_accessor = ModuleWireBytes::new(NativeModule::wire_bytes(native_module));
    let mut i = (*module).num_imported_functions as usize;
    while i < vector_WasmFunction::size(&raw const (*module).functions) {
        {
            let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, i);
            let func_code = wire_bytes_accessor.GetFunctionBytes(func);
            let func_body = FunctionBody::new((*func).sig, (*func).code.offset(), func_code.begin(), func_code.end());
            rt::local!(result, WasmCompilationResult);
            ExecuteLiftoffCompilation(
                result,
                &raw mut env,
                &raw const func_body,
                &LiftoffOptions {
                    func_index: (*func).func_index as i32,
                    for_debugging: kForDebugging,
                    counter_updates: NativeModule::counter_updates(native_module),
                    detected_features: std::ptr::null_mut::<WasmDetectedFeatures>(),
                    breakpoints: base_Vector_d161b::<i32>::new(),
                    dead_breakpoints: base_Vector_d161b::<i32>::new(),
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
    rt::local!(cmp, vector_pair_WasmValue_WasmValue);
    vector_pair_WasmValue_WasmValue::__Cr_ctor_T_05a4d(
        cmp,
        initializer_list_pair_WasmValue_WasmValue {
            __begin_: &[pair::<WasmValue, WasmValue>::new_1304(init_lhs, init_rhs)]
                as *const [pair<WasmValue, WasmValue>; 1] as *const pair<WasmValue, WasmValue>,
            __size_: 1,
        },
    );
    let _cmp = rt::guard(cmp);
    // Map of lhs objects we have already seen to their rhs object on the first
    // visit. This is needed to ensure a reasonable runtime for the check.
    // Example:
    //   (array.new $myArray 10 (array.new_default $myArray 10))
    // This creates a nested array where each outer array element is the same
    // inner array. Without memorizing the inner array, we'd end up performing
    // 100+ comparisons.
    let mut lhs_map = unordered_map_usize_usize::new();
    let _lhs_map = rt::guard(&raw mut lhs_map);
    let CheckArray = ValuesEquivalent_Lambda_120 { cmp, lhs_map: &raw mut lhs_map };
    let CheckStruct = ValuesEquivalent_Lambda_140 { cmp, lhs_map: &raw mut lhs_map };
    while !vector_pair_WasmValue_WasmValue::empty(cmp) {
        let parts = *vector_pair_WasmValue_WasmValue::back(cmp);
        let lhs = __Cr_get_T_616_81f49::<WasmValue, WasmValue>(&raw const parts);
        let rhs = __Cr_get_T_616_631ff::<WasmValue, WasmValue>(&raw const parts);
        vector_pair_WasmValue_WasmValue::__Cr_pop_back_a6347(cmp);
        if !WasmValue::type_(lhs).op_eq(WasmValue::type_(rhs)) {
            return false;
        }
        // top, bottom, void can't get here.
        rt::check!(!WasmValue::type_(lhs).base.is_sentinel(), V8_Fatal, c"!lhs.type().is_sentinel()");
        if WasmValue::type_(lhs).base.is_numeric() {
            if !WasmValue::op_eq(lhs, rhs) {
                return false;
            }
            continue;
        }
        rt::check!(WasmValue::type_(lhs).base.is_ref(), V8_Fatal, c"lhs.type().is_ref()");
        let lhs_ref = WasmValue::to_ref(lhs).internal_op_deref_const_1a7e3();
        let rhs_ref = WasmValue::to_ref(rhs).internal_op_deref_const_1a7e3();
        // Nulls and Smis can be compared by pointer equality.
        if IsNull(lhs_ref) || IsWasmNull(lhs_ref) || IsSmi_Tagged_Object(lhs_ref) {
            if rhs_ref.base.op_ne::<1>(lhs_ref.base) {
                return false;
            }
        } else if IsWasmFuncRef(lhs_ref) {
            if !IsWasmFuncRef(rhs_ref) {
                return false;
            }
            if WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                        lhs_ref,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                )
                .op_arrow(),
            ) != WasmInternalFunction::function_index(
                WasmFuncRef::internal(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmFuncRef>(
                        rhs_ref,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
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
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmStruct>(
                    lhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmStruct>(
                    rhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
            ) {
                return false;
            }
        } else if IsWasmCustomMap(lhs_ref) {
            if !IsWasmCustomMap(rhs_ref) {
                return false;
            }
            if !ValuesEquivalent_Lambda_140::call_WasmCustomMap(
                &raw const CheckStruct,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmCustomMap>(
                    lhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmCustomMap>(
                    rhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
            ) {
                return false;
            }
        } else if IsWasmArray(lhs_ref) {
            if !IsWasmArray(rhs_ref) {
                return false;
            }
            if !ValuesEquivalent_Lambda_120::call(
                &raw const CheckArray,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
                    lhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
                    rhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
            ) {
                return false;
            }
        } else if IsString(lhs_ref) {
            if !IsString(rhs_ref) {
                return false;
            }
            if !String_::Equals(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    lhs_ref,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    rhs_ref,
                    SourceLocation::CurrentIfDebug(),
                ),
            ) {
                return false;
            }
        } else {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(
                    op_shl_StdoutStream_Brief_0(
                        op_shl_i8_array_ref::<StdoutStream, 43>(
                            t_1.live(),
                            c"Equivalence checking not implemented for: ".as_ptr() as *const [i8; 43],
                        ),
                        &Brief::new::<1>(lhs_ref.base),
                    ),
                    c"\n".as_ptr() as *const [i8; 2],
                );
            }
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
    pub unsafe fn call(
        this: *const Self,
        lhs: internal_Tagged_c3d49<WasmArray, Tagged_HeapObject>,
        rhs: internal_Tagged_c3d49<WasmArray, Tagged_HeapObject>,
    ) -> bool {
        let mut parts = unordered_map_usize_usize::__Cr_insert_T_c5501(
            (*this).lhs_map,
            &mut pair::<usize, usize>::__Cr_new_T_T_155_a811d(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter =
            __Cr_get_T_610_8d36b::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        if !*inserted {
            return (*(*iter).op_arrow()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(lhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(rhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        if WasmArray::length(lhs.op_arrow()) != WasmArray::length(rhs.op_arrow()) {
            return false;
        }
        vector_pair_WasmValue_WasmValue::__Cr_reserve_usize_4df19(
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
    pub unsafe fn call_WasmCustomMap(
        this: *const Self,
        lhs: internal_Tagged_c3d49<WasmCustomMap, Tagged_HeapObject>,
        rhs: internal_Tagged_c3d49<WasmCustomMap, Tagged_HeapObject>,
    ) -> bool {
        let mut parts = unordered_map_usize_usize::__Cr_insert_T_c5501(
            (*this).lhs_map,
            &mut pair::<usize, usize>::__Cr_new_T_T_155_a811d(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter =
            __Cr_get_T_610_8d36b::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        if !*inserted {
            return (*(*iter).op_arrow()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(lhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(rhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(lhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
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
    pub unsafe fn call_WasmStruct(
        this: *const Self,
        lhs: internal_Tagged_c3d49<WasmStruct, Tagged_HeapObject>,
        rhs: internal_Tagged_c3d49<WasmStruct, Tagged_HeapObject>,
    ) -> bool {
        let mut parts = unordered_map_usize_usize::__Cr_insert_T_c5501(
            (*this).lhs_map,
            &mut pair::<usize, usize>::__Cr_new_T_T_155_a811d(lhs.base.base.ptr(), rhs.base.base.ptr()),
        );
        let iter =
            __Cr_get_T_610_8d36b::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator<*mut __hash_node_9506>>, bool>(&raw mut parts);
        if !*inserted {
            return (*(*iter).op_arrow()).second == rhs.base.base.ptr();
        }
        if !WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(lhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )
        .op_eq(WasmTypeInfo::type_(
            Map::wasm_type_info(HeapObject::map(rhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
        )) {
            return false;
        }
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(lhs.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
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
    rt::local!(print_stack, vector_variant_WasmValue_PrintSymbol);
    vector_variant_WasmValue_PrintSymbol::__Cr_ctor_T_494ed(
        print_stack,
        initializer_list::<variant_WasmValue_PrintSymbol> {
            __begin_: &[variant_WasmValue_PrintSymbol::new_WasmValue_ref_0_0b0a(value)]
                as *const [variant_WasmValue_PrintSymbol; 1]
                as *const variant_WasmValue_PrintSymbol,
            __size_: 1,
        },
    );
    let _print_stack = rt::guard(print_stack);
    let mut seen_objects = unordered_set_usize::new();
    let _seen_objects = rt::guard(&raw mut seen_objects);
    while !vector_variant_WasmValue_PrintSymbol::empty(print_stack) {
        let mut task = *vector_variant_WasmValue_PrintSymbol::back(print_stack);
        vector_variant_WasmValue_PrintSymbol::__Cr_pop_back_a6347(print_stack);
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
            let current_val = *__Cr_get_T_1393_641f3(&raw mut task);
            if WasmValue::type_(&raw const current_val).base.is_numeric() {
                {
                    rt::temp!(t_1, string);
                    WasmValue::to_string(t_1.p(), &raw const current_val);
                    op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live());
                }
            } else if WasmValue::type_(&raw const current_val).base.is_ref() {
                let ref_ = WasmValue::to_ref(&raw const current_val).internal_op_deref_const_1a7e3();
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
                        );
                    }
                    continue;
                }
                if unordered_set_usize::count_usize_ref(&raw const seen_objects, &ref_.base.ptr()) != 0 {
                    op_shl_char_traits_i8_i8_ptr(os, c"<repeat>".as_ptr());
                    continue;
                }
                unordered_set_usize::__Cr_insert_usize_ref_b7b15(&raw mut seen_objects, &mut ref_.base.ptr());
                let PrintStruct = PrintValue_Lambda { print_stack, os };
                if IsWasmStruct(ref_) {
                    PrintValue_Lambda::call_WasmStruct(
                        &raw const PrintStruct,
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmStruct>(
                            ref_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsWasmCustomMap(ref_) {
                    PrintValue_Lambda::call_WasmCustomMap(
                        &raw const PrintStruct,
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmCustomMap>(
                            ref_,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsWasmArray(ref_) {
                    let array_ref = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
                        ref_,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let len = WasmArray::length(array_ref.op_arrow());
                    vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                        print_stack,
                        &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(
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
                        vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                            print_stack,
                            &mut variant_WasmValue_PrintSymbol::new_WasmValue_ref(&mut WasmArray::GetElement(
                                array_ref.op_arrow(),
                                i,
                            )),
                        );
                        if i > 0 {
                            vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                                print_stack,
                                &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(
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
                        );
                    }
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
    pub unsafe fn call_WasmCustomMap(this: *const Self, ref_: internal_Tagged_c3d49<WasmCustomMap, Tagged_HeapObject>) {
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(ref_.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
            ),
        );
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
            (*this).print_stack,
            &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(print_value_print_symbol::kStructClose),
        );
        let mut i = count;
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                (*this).print_stack,
                &mut variant_WasmValue_PrintSymbol::new_WasmValue_ref(&mut WasmCustomMap::GetFieldValue(
                    ref_.op_arrow(),
                    i,
                )),
            );
            if i > 0 {
                vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                    (*this).print_stack,
                    &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(print_value_print_symbol::kComma),
                );
            }
        }
        op_shl_char_traits_i8((*this).os, b'{' as i8);
    }

    #[inline]
    pub unsafe fn call_WasmStruct(this: *const Self, ref_: internal_Tagged_c3d49<WasmStruct, Tagged_HeapObject>) {
        let type_ = TypeCanonicalizer::LookupStruct(
            GetTypeCanonicalizer(),
            WasmTypeInfo::type_index(
                Map::wasm_type_info(HeapObject::map(ref_.op_arrow() as *const HeapObject).op_arrow()).op_arrow(),
            ),
        );
        let count = StructTypeBase::field_count(type_ as *const StructTypeBase);
        vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
            (*this).print_stack,
            &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(print_value_print_symbol::kStructClose),
        );
        let mut i = count;
        while {
            let v_1 = i;
            i = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                (*this).print_stack,
                &mut variant_WasmValue_PrintSymbol::new_WasmValue_ref(&mut WasmStruct::GetFieldValue(
                    ref_.op_arrow(),
                    i,
                )),
            );
            if i > 0 {
                vector_variant_WasmValue_PrintSymbol::__Cr_push_back_T_6da8b(
                    (*this).print_stack,
                    &mut variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(print_value_print_symbol::kComma),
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
    if GlobalTrace::size(trace) <= CompareAndPrintTraces_kMaxTracesToPrint {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < GlobalTrace::size(trace) {
            if !GlobalTraceEntry::op_eq(
                GlobalTrace::op_index_const(trace, i),
                GlobalTrace::op_index_const(ref_trace, i),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                        i.wrapping_add(1),
                    ),
                    c"\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
                rt::known(print_entry)(GlobalTrace::op_index_const(ref_trace, i), native_module, outs);
                op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
                rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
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
    let mut mismatch_indices = vector_ElementOfImplCorpusType::new();
    let _mismatch_indices = rt::guard(&raw mut mismatch_indices);
    let mut i: usize = 0;
    while i < GlobalTrace::size(trace) {
        if !GlobalTraceEntry::op_eq(GlobalTrace::op_index_const(trace, i), GlobalTrace::op_index_const(ref_trace, i)) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut mismatch_indices, i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if vector_ElementOfImplCorpusType::empty(&raw const mismatch_indices) {
        let half: usize = 50 / 2;
        for i in 0..half {
            rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        let mut i = GlobalTrace::size(trace).wrapping_sub(half);
        while i < GlobalTrace::size(trace) {
            rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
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
                    vector_ElementOfImplCorpusType::size(&raw const mismatch_indices),
                ),
                c" mismatches in ".as_ptr(),
            ),
            GlobalTrace::size(trace),
        ),
        c" entries.\n".as_ptr(),
    );
    let first_mismatch_idx = *vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, 0);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(outs, c"\nContext around the first mismatch at line ".as_ptr()),
            first_mismatch_idx.wrapping_add(1),
        ),
        c":\n".as_ptr(),
    );
    let start_context: usize = if first_mismatch_idx > CompareAndPrintTraces_kFirstMismatchContextSize {
        first_mismatch_idx.wrapping_sub(CompareAndPrintTraces_kFirstMismatchContextSize)
    } else {
        0
    };
    let end_context = GlobalTrace::size(trace)
        .min(first_mismatch_idx.wrapping_add(CompareAndPrintTraces_kFirstMismatchContextSize).wrapping_add(1));
    for i in start_context..end_context {
        if !GlobalTraceEntry::op_eq(GlobalTrace::op_index_const(trace, i), GlobalTrace::op_index_const(ref_trace, i)) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
            rt::known(print_entry)(GlobalTrace::op_index_const(ref_trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
            rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Match    at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c": ".as_ptr(),
            );
            rt::known(print_entry)(GlobalTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context = end_context.wrapping_sub(1);
    let mismatches_to_print =
        vector_ElementOfImplCorpusType::size(&raw const mismatch_indices).min(CompareAndPrintTraces_kMaxTracesToPrint);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx
            > (*vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, i.wrapping_sub(1))).wrapping_add(1)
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
        rt::known(print_entry)(GlobalTrace::op_index_const(ref_trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
        rt::known(print_entry)(GlobalTrace::op_index_const(trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
    }
    if vector_ElementOfImplCorpusType::size(&raw const mismatch_indices) > CompareAndPrintTraces_kMaxTracesToPrint {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"[... ".as_ptr()),
                vector_ElementOfImplCorpusType::size(&raw const mismatch_indices)
                    .wrapping_sub(CompareAndPrintTraces_kMaxTracesToPrint),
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
    if MemoryTrace::size(trace) <= CompareAndPrintTraces_kMaxTracesToPrint {
        let mut mismatches: u32 = 0;
        let mut i: usize = 0;
        while i < MemoryTrace::size(trace) {
            if !MemoryTraceEntry::op_eq(
                MemoryTrace::op_index_const(trace, i),
                MemoryTrace::op_index_const(ref_trace, i),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                        i.wrapping_add(1),
                    ),
                    c"\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
                rt::known(print_entry)(MemoryTrace::op_index_const(ref_trace, i), native_module, outs);
                op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
                rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
                mismatches = mismatches.wrapping_add(1);
            } else {
                rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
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
    let mut mismatch_indices = vector_ElementOfImplCorpusType::new();
    let _mismatch_indices = rt::guard(&raw mut mismatch_indices);
    let mut i: usize = 0;
    while i < MemoryTrace::size(trace) {
        if !MemoryTraceEntry::op_eq(MemoryTrace::op_index_const(trace, i), MemoryTrace::op_index_const(ref_trace, i)) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut mismatch_indices, i);
        }
        i = i.wrapping_add(1);
    }
    // If there are no mismatches, print the start and end of the trace.
    if vector_ElementOfImplCorpusType::empty(&raw const mismatch_indices) {
        let half: usize = 50 / 2;
        for i in 0..half {
            rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(outs, c"[...]\n".as_ptr());
        let mut i = MemoryTrace::size(trace).wrapping_sub(half);
        while i < MemoryTrace::size(trace) {
            rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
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
                    vector_ElementOfImplCorpusType::size(&raw const mismatch_indices),
                ),
                c" mismatches in ".as_ptr(),
            ),
            MemoryTrace::size(trace),
        ),
        c" entries.\n".as_ptr(),
    );
    let first_mismatch_idx = *vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, 0);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(outs, c"\nContext around the first mismatch at line ".as_ptr()),
            first_mismatch_idx.wrapping_add(1),
        ),
        c":\n".as_ptr(),
    );
    let start_context: usize = if first_mismatch_idx > CompareAndPrintTraces_kFirstMismatchContextSize {
        first_mismatch_idx.wrapping_sub(CompareAndPrintTraces_kFirstMismatchContextSize)
    } else {
        0
    };
    let end_context = MemoryTrace::size(trace)
        .min(first_mismatch_idx.wrapping_add(CompareAndPrintTraces_kFirstMismatchContextSize).wrapping_add(1));
    for i in start_context..end_context {
        if !MemoryTraceEntry::op_eq(MemoryTrace::op_index_const(trace, i), MemoryTrace::op_index_const(ref_trace, i)) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Mismatch at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(outs, c"  Reference: ".as_ptr());
            rt::known(print_entry)(MemoryTrace::op_index_const(ref_trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
            rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(outs, c"Match    at line ".as_ptr()),
                    i.wrapping_add(1),
                ),
                c": ".as_ptr(),
            );
            rt::known(print_entry)(MemoryTrace::op_index_const(trace, i), native_module, outs);
            op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
        }
    }
    // Print the rest of mismatches.
    let last_printed_idx_in_context = end_context.wrapping_sub(1);
    let mismatches_to_print =
        vector_ElementOfImplCorpusType::size(&raw const mismatch_indices).min(CompareAndPrintTraces_kMaxTracesToPrint);
    for i in 1..mismatches_to_print {
        let current_mismatch_idx = *vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, i);
        // Skip if this mismatch was already shown in the initial context.
        if current_mismatch_idx <= last_printed_idx_in_context {
            continue;
        }
        // If there's a gap between this mismatch and the previous one, print
        // "[...]".
        if current_mismatch_idx
            > (*vector_ElementOfImplCorpusType::op_index(&raw mut mismatch_indices, i.wrapping_sub(1))).wrapping_add(1)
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
        rt::known(print_entry)(MemoryTrace::op_index_const(ref_trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n  Actual:    ".as_ptr());
        rt::known(print_entry)(MemoryTrace::op_index_const(trace, current_mismatch_idx), native_module, outs);
        op_shl_char_traits_i8_i8_ptr(outs, c"\n".as_ptr());
    }
    if vector_ElementOfImplCorpusType::size(&raw const mismatch_indices) > CompareAndPrintTraces_kMaxTracesToPrint {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(outs, c"[... ".as_ptr()),
                vector_ElementOfImplCorpusType::size(&raw const mismatch_indices)
                    .wrapping_sub(CompareAndPrintTraces_kMaxTracesToPrint),
            ),
            c" more mismatches not shown]\n".as_ptr(),
        );
    }
}

pub const CompareAndPrintTraces_kMaxTracesToPrint: usize = 50;

pub const CompareAndPrintTraces_kFirstMismatchContextSize: usize = 10;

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
    core::mem::forget(_result);
}

/// Compile a baseline module. We pass a pointer to a max step counter and a
/// nondeterminsm flag that are updated during execution by Liftoff.
pub unsafe fn CompileReferenceModule(
    isolate: *mut Isolate,
    wire_bytes: base_Vector_d161b<u8>,
    max_steps: *mut i32,
) -> MaybeDirectHandle<WasmModuleObject> {
    // Create the native module.
    let mut native_module = shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_2f63b();
    let _native_module = rt::guard(&raw mut native_module);
    let kNoVerifyFunctions = false;
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let mut detected_features = WasmDetectedFeatures::new();
    rt::local!(module_res, Result__shared_ptr_WasmModule);
    DecodeWasmModule(module_res, enabled_features, wire_bytes, kNoVerifyFunctions, &raw mut detected_features);
    let _module_res = rt::guard(module_res);
    rt::check!(Result__shared_ptr_WasmModule::ok(module_res), V8_Fatal, c"module_res.ok()");
    let mut module =
        shared_ptr::<WasmModule, *mut WasmModule>::__Cr_new_T_8c1f9(Result__shared_ptr_WasmModule::value(module_res));
    let _module = rt::guard(&raw mut module);
    rt::check!(
        !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<WasmModule>(module, std::ptr::null_mut::<rt::c_void>()),
        V8_Fatal,
        c"(module) != nullptr"
    );
    rt::local!(compile_imports, CompileTimeImports);
    CompileTimeImportsForFuzzing(compile_imports);
    let _compile_imports = rt::guard(compile_imports);
    rt::local!(imports_error, WasmError);
    ValidateAndSetBuiltinImports(imports_error, module.get(), wire_bytes, compile_imports, &raw mut detected_features);
    let _imports_error = rt::guard(imports_error);
    // The module was compiled before.
    rt::check!(!WasmError::has_error(imports_error), V8_Fatal, c"!imports_error.has_error()");
    let code_size_estimate = WasmCodeManager::EstimateNativeModuleCodeSize(module.get());
    {
        rt::temp!(t_1, CompileTimeImports);
        rt::temp!(t_2, shared_ptr<NativeModule, *mut NativeModule>);
        *t_2.p() = WasmEngine::NewNativeModule(
            GetWasmEngine(),
            isolate,
            enabled_features,
            detected_features,
            {
                CompileTimeImportsForFuzzing(t_1.p());
                t_1.live()
            },
            shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_407_63fd7(module),
            code_size_estimate,
        );
        shared_ptr::<NativeModule, *mut NativeModule>::__Cr_op_assign_T_9eac1(&raw mut native_module, t_2.live());
    }
    {
        rt::temp!(t_4, UniqueArray<u8, *mut u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        NativeModule::SetWireBytes(native_module.op_arrow(), {
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_3.p(), {
                base_UniqueCopyOf_T_189_36b79::<u8>(t_4.p(), wire_bytes);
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
        return MaybeDirectHandle::<WasmModuleObject>::new();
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
        StrongAlias::<SharedFlagTag, bool>::base_new_T_feac3((*module.op_arrow()).has_shared_part),
    );
    MaybeDirectHandle::<WasmModuleObject>::new_T_259::<WasmModuleObject>(WasmModuleObject::New(
        isolate,
        script,
        MaybeDirectHandle::<Map>::new(),
    ))
}

/// Create the module object.
pub static CompileReferenceModule_kNoSourceUrl: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecutionResult {
    pub instance: DirectHandle<WasmInstanceObject>,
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
            exception: unique_ptr_const_i8_array::__Cr_new_T_288ed(&raw mut (*p1).exception),
            result: (*p1).result,
            should_execute_non_reference: (*p1).should_execute_non_reference,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_const_i8_array::__Cr_dtor_a338f(&raw mut (*this).exception); }
}

pub unsafe fn ExecuteReferenceRun(
    isolate: *mut Isolate,
    wire_bytes: base_Vector_d161b<u8>,
    exported_main_function_index: i32,
    max_executed_instructions: i32,
) -> ExecutionResult {
    // The reference module uses a special compilation mode of Liftoff for
    // termination detection, and that would be undone by flushing that code.
    rt::local!(no_liftoff_code_flushing, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        no_liftoff_code_flushing,
        &raw mut (*v8_flags.p()).flush_liftoff_code,
        false,
    );
    let _no_liftoff_code_flushing = rt::guard(no_liftoff_code_flushing);
    let mut max_steps = max_executed_instructions;
    rt::local!(reference_module_zone, Zone);
    Zone::ctor(reference_module_zone, Isolate::allocator(isolate), c"wasm reference module".as_ptr());
    let _reference_module_zone = rt::guard(reference_module_zone);
    let mut module_ref = DirectHandle::<WasmModuleObject>::new();
    if !CompileReferenceModule(isolate, wire_bytes, &raw mut max_steps)
        .internal_ToHandle_T_const_282_87837(&raw mut module_ref)
    {
        return ExecutionResult {
            instance: DirectHandle::<WasmInstanceObject>::new(),
            exception: unique_ptr_const_i8_array::__Cr_new_435_25e41(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    let mut instance_ref = DirectHandle::<WasmInstanceObject>::new();
    // Before execution, there should be no dangling nondeterminism registered on
    // the engine, no pending exception, and no termination request.
    // Try to instantiate the reference instance, return if it fails.
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"ExecuteAgainstReference".as_ptr());
        let _thrower = rt::guard(thrower);
        if !WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            thrower,
            module_ref,
            /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut instance_ref)
        {
            Isolate::clear_exception(isolate);
            ErrorThrower::Reset(thrower); // Ignore errors.
            return ExecutionResult {
                instance: DirectHandle::<WasmInstanceObject>::new(),
                exception: unique_ptr_const_i8_array::__Cr_new_435_25e41(),
                result: -1,
                should_execute_non_reference: false,
            };
        }
    }
    // Get the "main" exported function. We checked before that this exists.
    let mut main_function = DirectHandle::<WasmExportedFunction>::new();
    rt::check!(
        GetExportedFunction(isolate, instance_ref, c"main".as_ptr())
            .internal_ToHandle_T_const_282_87837(&raw mut main_function),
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
        JSFunction::shared(main_function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSFunction)
            .op_arrow(),
    );
    let sig = (*vector_WasmFunction::op_index_const(
        &raw const (*WasmTrustedInstanceData::module(
            WasmExportedFunctionData::instance_data(func_data.op_arrow()).op_arrow(),
        ))
        .functions,
        WasmExportedFunctionData::function_index(func_data.op_arrow()) as usize,
    ))
    .sig;
    rt::local!(compiled_args, DirectHandleVector<Object>);
    MakeDefaultArguments(compiled_args, isolate, sig);
    let _compiled_args = rt::guard(compiled_args);
    let mut exception = unique_ptr_const_i8_array::__Cr_new_435_25e41();
    let _exception = rt::guard(&raw mut exception);
    let result_ref = CallWasmFunctionForTesting(
        isolate,
        instance_ref,
        c"main".as_ptr(),
        VectorOf_DirectHandleVector_Object_ref(compiled_args).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        &raw mut exception,
    );
    let mut execute = true;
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
    if exception.__Cr_to_bool_const_f345d() {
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
                instance_ref.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ),
        );
        return ExecutionResult {
            instance: DirectHandle::<WasmInstanceObject>::new(),
            exception: unique_ptr_const_i8_array::__Cr_new_435_25e41(),
            result: -1,
            should_execute_non_reference: false,
        };
    }
    ExecutionResult {
        instance: instance_ref,
        exception: unique_ptr_const_i8_array::__Cr_new_T_288ed(&raw mut exception),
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

/// This function instantiates and runs the module for the actual, non-reference
/// run.
pub unsafe fn ExecuteNonReferenceRun(
    ret: *mut __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0>,
    isolate: *mut Isolate,
    module: *const WasmModule,
    module_object: DirectHandle<WasmModuleObject>,
    exported_main: i32,
) {
    let mut instance = DirectHandle::<WasmInstanceObject>::new();
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"ExecuteNonReferenceRun".as_ptr());
        let _thrower = rt::guard(thrower);
        if !WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            isolate,
            thrower,
            module_object,
            /* no imports */ MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .internal_ToHandle_T_const_282_87837(&raw mut instance)
        {
            rt::check!(ErrorThrower::error(thrower), V8_Fatal, c"thrower.error()");
            // The only reason to fail this instantiation should be OOM, because
            // there is a previous instantiation in the reference run.
            if !strstr_i8_ptr_i8_ptr_28cc0(ErrorThrower::error_msg(thrower), c"Out of memory".as_ptr()).is_null() {
                // The initial memory size might be too large for instantiation
                // (especially on 32 bit systems), therefore do not treat it as a fuzzer
                // failure.
                *ret = __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_new_5e35f();
                return;
            }
            V8_Fatal(c"Instantiation failed unexpectedly: %s".as_ptr(), rt::va!(ErrorThrower::error_msg(thrower)));
        }
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    }
    let mut exception = unique_ptr_const_i8_array::__Cr_new_435_25e41();
    let _exception = rt::guard(&raw mut exception);
    let sig = (*vector_WasmFunction::op_index_const(&raw const (*module).functions, exported_main as usize)).sig;
    rt::local!(compiled_args, DirectHandleVector<Object>);
    MakeDefaultArguments(compiled_args, isolate, sig);
    let _compiled_args = rt::guard(compiled_args);
    let result = CallWasmFunctionForTesting(
        isolate,
        instance,
        c"main".as_ptr(),
        VectorOf_DirectHandleVector_Object_ref(compiled_args).to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        &raw mut exception,
    );
    if exception.__Cr_to_bool_const_f345d() {
        if strcmp(exception.get(), c"RangeError: Maximum call stack size exceeded".as_ptr()) == 0 {
            // There was a stack overflow. The reference run didn't have one,
            // otherwise we wouldn't have gotten here; but we have seen cases where
            // TF stack frames are slightly larger and optimized code hence
            // runs into a stack overflow where unoptimized code didn't.
            // Just ignore this, it's not a bug.
            *ret = __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_new_5e35f();
            return;
        }
    }
    *ret = {
        __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::new_ExecutionResult_0(
            &mut rt::scoped(ExecutionResult {
                instance,
                exception: unique_ptr_const_i8_array::__Cr_new_T_288ed(&raw mut exception),
                result,
                should_execute_non_reference: false,
            })
            .0,
        )
    };
}

pub unsafe fn FindExportedMainFunction(module: *const WasmModule, wire_bytes: base_Vector_d161b<u8>) -> i32 {
    for exp in rt::each(
        vector_WasmExport::begin_const(&raw const (*module).export_table).__i_,
        vector_WasmExport::end_const(&raw const (*module).export_table).__i_,
    ) {
        if (*exp).kind != kExternalFunction {
            continue;
        }
        let name = basic_string_view::<i8, char_traits_i8>::new_T(
            wire_bytes.begin().offset((*exp).name.offset() as isize) as *const i8,
            (*exp).name.length() as usize,
        );
        if !op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"main".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            continue;
        }
        return (*exp).index as i32;
    }
    -1
}

pub unsafe fn GlobalsMatch(
    isolate: *mut Isolate,
    module: *const WasmModule,
    instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    ref_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    print_difference: bool,
) -> bool {
    let globals_count = vector_WasmGlobal::size(&raw const (*module).globals);
    let mut global_mismatches: i32 = 0;
    for i in 0..globals_count {
        let global = vector_WasmGlobal::op_index_const(&raw const (*module).globals, i);
        let value = WasmTrustedInstanceData::GetGlobalValue(instance_data.op_arrow(), isolate, global);
        let ref_value = WasmTrustedInstanceData::GetGlobalValue(ref_instance_data.op_arrow(), isolate, global);
        if !ValuesEquivalent(&raw const value, &raw const ref_value, isolate) {
            if print_difference {
                rt::local!(ss, ostringstream);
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
                        rt::va!(string::__Cr_c_str_const_e0295({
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

/// Compares two memory regions efficiently by skipping non-resident pages.
/// Processes memory in batches to minimize metadata overhead.
pub unsafe fn sparse_memory_equal(addr1: *mut u8, addr2: *mut u8, total_length: usize) -> bool {
    if total_length == 0 {
        return true;
    }
    let page_size = CommitPageSize();
    let total_pages: usize = rt::div(total_length, page_size);
    // Process in fixed-size stack-allocated batches (32 KB on Windows, 2 KB on
    // POSIX) to avoid large heap allocations when near the OS commit limit.
    let kBatchPages: usize = 1024;
    rt::local!(storage, __Cr_array_b7f31<u8, 2048>);
    let mut page_offset: usize = 0;
    while page_offset < total_pages {
        let batch_pages = kBatchPages.min(total_pages.wrapping_sub(page_offset));
        let batch_addr1 = addr1.add(page_offset.wrapping_mul(page_size));
        let batch_addr2 = addr2.add(page_offset.wrapping_mul(page_size));
        let vec1 = __Cr_array_b7f31::<u8, 2048>::data(storage);
        let vec2 = __Cr_array_b7f31::<u8, 2048>::data(storage).add(batch_pages);
        let batch_byte_length = batch_pages.wrapping_mul(page_size);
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
    instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    ref_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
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
            BackingStore::byte_length(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut store), memory_order_relaxed);
        let ref_memory_size = BackingStore::byte_length(
            CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut ref_store),
            memory_order_relaxed,
        );
        if ref_memory_size != memory_size {
            memory_mismatches = memory_mismatches.wrapping_add(1);
            if print_difference {
                rt::local!(ss, ostringstream);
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
                        rt::va!(string::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_1.p(), ss);
                            t_1.live()
                        })),
                    );
                }
            }
            continue;
        }
        let data = BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut store)) as *mut u8;
        let ref_data =
            BackingStore::buffer_start(CppGCManaged_Ptr::<BackingStore>::op_arrow(&raw mut ref_store)) as *mut u8;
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
                    rt::local!(ss, ostringstream);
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
                            rt::va!(string::__Cr_c_str_const_e0295({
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
    instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    ref_instance_data: internal_Tagged_c3d49<WasmTrustedInstanceData, Tagged_HeapObject>,
    print_difference: bool,
) -> bool {
    let tables_count = vector_WasmTable::size(&raw const (*module).tables);
    let tables = WasmTrustedInstanceData::tables(instance_data.op_arrow());
    let ref_tables = WasmTrustedInstanceData::tables(ref_instance_data.op_arrow());
    let mut table_mismatches: i32 = 0;
    for i in 0..tables_count {
        let table_index = i as i32;
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                tables.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_index as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let ref_table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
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
                rt::local!(ss, ostringstream);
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
                        rt::va!(string::__Cr_c_str_const_e0295({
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
            let entry = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    table_entries.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    j as u32,
                ),
                isolate,
            );
            let ref_entry = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    ref_table_entries.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    j as u32,
                ),
                isolate,
            );
            // TODO(clemensb): Avoid putting Tuple2 in WasmValue.
            rt::local!(value, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                value,
                entry,
                WasmTableObject::canonical_type(table.op_arrow(), module),
            );
            rt::local!(ref_value, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                ref_value,
                ref_entry,
                WasmTableObject::canonical_type(ref_table.op_arrow(), module),
            );
            // Tuple2 is used as placeholder in tables (see
            // `WasmTableObject::SetFunctionTablePlaceholder`). They reference the
            // instance and the function index; just check the stored function index.
            if !IsWasmNull(entry.internal_op_deref_const_1a7e3()) && IsTuple2(entry.internal_op_deref_const_1a7e3()) {
                if !IsWasmNull(ref_entry.internal_op_deref_const_1a7e3())
                    && IsTuple2(ref_entry.internal_op_deref_const_1a7e3())
                    && Tuple2::value2(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Tuple2>(
                            entry.internal_op_deref_const_1a7e3(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    )
                    .base
                    .op_eq::<1>(
                        Tuple2::value2(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Tuple2>(
                                ref_entry.internal_op_deref_const_1a7e3(),
                                SourceLocation::CurrentIfDebug(),
                            )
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
                rt::local!(ss, ostringstream);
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
                        rt::va!(string::__Cr_c_str_const_e0295({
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

// First creates a reference module fully compiled with Liftoff, with
// instrumentation to stop after a given number of steps and to record any
// nondeterminism while executing. If execution finishes within {max_steps},
// {module_object} is instantiated, its "main" function is executed, and the
// result is compared against the reference execution. If non-determinism was
// detected during the reference execution, the result is allowed to differ.

/// Returns 0 or -1, see {WasmExecutionFuzzer::FuzzWasmModule}.
pub unsafe fn ExecuteAgainstReference(
    isolate: *mut Isolate,
    module_object: DirectHandle<WasmModuleObject>,
    max_executed_instructions: i32,
) -> i32 {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut native_module =
        WasmModuleObject::native_module(module_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let _native_module = rt::guard(&raw mut native_module);
    let module = NativeModule::module(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
    let wire_bytes = NativeModule::wire_bytes(CppGCManaged_Ptr::<NativeModule>::op_arrow(&raw mut native_module));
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
    rt::local!(result_opt, __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0>);
    ExecuteNonReferenceRun(result_opt, isolate, module, module_object, exported_main);
    let _result_opt = rt::guard(result_opt);
    if !__Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_to_bool_const_a5a8d(
        result_opt,
    ) {
        // The execution of non-reference run can fail if it runs OOM during
        // instantiation or overflows the stack.
        return -1;
    }
    let result =
        __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_op_deref_6c06b(result_opt)
            as *const ExecutionResult;
    // Also the second run can hit nondeterminism which was not hit before (when
    // growing memory). In that case, do not compare results.
    // TODO(384781857): Due to nondeterminism, the second run could even not
    // terminate. If this happens often enough we should do something about this.
    if WasmEngine::clear_nondeterminism() {
        return -1;
    }
    if !op_eq_const_i8_array_569b(ref_result.exception, std::ptr::null_mut::<rt::c_void>())
        != !op_eq_const_i8_array_569b((*result).exception, std::ptr::null_mut::<rt::c_void>())
        || (ref_result.exception.__Cr_to_bool_const_f345d()
            && strcmp(ref_result.exception.get(), (*result).exception.get()) != 0)
    {
        V8_Fatal(
            c"Exception mismatch! Expected: <%s>; got: <%s>".as_ptr(),
            rt::va!(
                if ref_result.exception.__Cr_to_bool_const_f345d() {
                    ref_result.exception.get()
                } else {
                    c"<no exception>".as_ptr()
                },
                if (*result).exception.__Cr_to_bool_const_f345d() {
                    (*result).exception.get()
                } else {
                    c"<no exception>".as_ptr()
                }
            ),
        );
    }
    if !(*result).exception.__Cr_to_bool_const_f345d() {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(ref_result.result, (*result).result);
        rt::check!(_cmp, V8_Fatal, c"ref_result.result == result.result");
    }
    let instance_data = WasmInstanceObject::trusted_data(
        (*result).instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let ref_instance_data = WasmInstanceObject::trusted_data(
        ref_result.instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let globals_match = GlobalsMatch(isolate, module, instance_data, ref_instance_data, true);
    let memories_match = MemoriesMatch(isolate, module, instance_data, ref_instance_data, true);
    let tables_match = TablesMatch(isolate, module, instance_data, ref_instance_data, true);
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
    let should_trace_globals = !globals_match;
    let should_trace_memory = !memories_match;
    // Disable module cache so that the module is actually recompiled and the
    // runtime calls for tracing are generated.
    rt::local!(no_native_module_cache, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        no_native_module_cache,
        &raw mut (*v8_flags.p()).wasm_native_module_cache,
        false,
    );
    let _no_native_module_cache = rt::guard(no_native_module_cache);
    rt::local!(trace_globals_scope, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        trace_globals_scope,
        &raw mut (*v8_flags.p()).trace_wasm_globals,
        should_trace_globals,
    );
    let _trace_globals_scope = rt::guard(trace_globals_scope);
    rt::local!(trace_memory_scope, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(
        trace_memory_scope,
        &raw mut (*v8_flags.p()).trace_wasm_memory,
        should_trace_memory,
    );
    let _trace_memory_scope = rt::guard(trace_memory_scope);
    let traces = GetWasmTracesForTesting();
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
    let mut ref_memory_trace = MemoryTrace::__Cr_new_T_8c437(&raw mut (*traces).memory_trace);
    let _ref_memory_trace = rt::guard(&raw mut ref_memory_trace);
    let mut ref_global_trace = GlobalTrace::__Cr_new_T_8c437(&raw mut (*traces).global_trace);
    let _ref_global_trace = rt::guard(&raw mut ref_global_trace);
    // Reset the vectors to store the traces for the actual run.
    MemoryTrace::__Cr_clear_b473f(&raw mut (*traces).memory_trace);
    GlobalTrace::__Cr_clear_b473f(&raw mut (*traces).global_trace);
    let module_object_traced: DirectHandle<WasmModuleObject>;
    {
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, isolate, c"ExecuteAgainstReference (traced compile)".as_ptr());
        let _thrower = rt::guard(thrower);
        let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
        let maybe_module: MaybeDirectHandle<WasmModuleObject> = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_3, UniqueArray<u8, *mut u8>);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            WasmEngine::SyncCompile(
                GetWasmEngine(),
                isolate,
                enabled_features,
                {
                    CompileTimeImportsForFuzzing(t_1.p());
                    t_1.live()
                },
                thrower,
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_2.p(), {
                        base_UniqueCopyOf_T_189_36b79::<u8>(t_3.p(), wire_bytes);
                        t_3.live()
                    });
                    t_2.live()
                },
                basic_string_view::<i8, char_traits_i8>::new(),
                MaybeDirectHandle::<Map>::new(),
            )
        };
        module_object_traced = maybe_module.ToHandleChecked();
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
    }
    rt::local!(result_traced_opt, __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0>);
    ExecuteNonReferenceRun(result_traced_opt, isolate, module, module_object_traced, exported_main);
    let _result_traced_opt = rt::guard(result_traced_opt);
    rt::check!(
        __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_to_bool_const_a5a8d(
            result_traced_opt
        ),
        V8_Fatal,
        c"result_traced_opt"
    );
    let result_traced =
        __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_op_deref_6c06b(
            result_traced_opt,
        ) as *const ExecutionResult;
    let instance_data_traced = WasmInstanceObject::trusted_data(
        (*result_traced).instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let ref_instance_data_traced = WasmInstanceObject::trusted_data(
        ref_result_traced.instance.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        IsolateForSandbox::new_Isolate(isolate),
    );
    let globals_match_traced = GlobalsMatch(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    let memories_match_traced = MemoriesMatch(isolate, module, instance_data_traced, ref_instance_data_traced, false);
    if globals_match_traced && memories_match_traced {
        rt::fatal!(V8_Fatal, c"Mismatch disappeared when re-running with tracing enabled.");
    }
    let mut memory_trace = MemoryTrace::__Cr_new_T_8c437(&raw mut (*traces).memory_trace);
    let _memory_trace = rt::guard(&raw mut memory_trace);
    let mut global_trace = GlobalTrace::__Cr_new_T_8c437(&raw mut (*traces).global_trace);
    let _global_trace = rt::guard(&raw mut global_trace);
    if should_trace_memory {
        rt::local!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss = rt::guard(ss);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\nMemory trace.\n".as_ptr());
        CompareAndPrintMemoryTraces(
            &raw mut memory_trace,
            &raw mut ref_memory_trace,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            ss as *mut ostream,
        );
        {
            rt::temp!(t_4, string);
            OS::PrintError(
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
                    ostringstream::str__const(t_4.p(), ss);
                    t_4.live()
                })),
            );
        }
    }
    if should_trace_globals {
        rt::local!(ss, ostringstream);
        ostringstream::ctor(ss);
        let _ss_2 = rt::guard(ss);
        op_shl_char_traits_i8_i8_ptr(ss as *mut ostream, c"\nGlobal trace.\n".as_ptr());
        CompareAndPrintGlobalTraces(
            &raw mut global_trace,
            &raw mut ref_global_trace,
            CppGCManaged_Ptr::<NativeModule>::raw(&raw mut native_module),
            ss as *mut ostream,
        );
        {
            rt::temp!(t_5, string);
            OS::PrintError(
                c"%s".as_ptr(),
                rt::va!(string::__Cr_c_str_const_e0295({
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
    rt::local!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    GenerateTestCase_StdoutStream_ref(
        os,
        isolate,
        wire_bytes,
        compiles,
        false,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    );
    ostream::flush(os as *mut ostream);
}

pub unsafe fn GenerateTestCase_StdoutStream_ref(
    os: *mut StdoutStream,
    isolate: *mut Isolate,
    wire_bytes: ModuleWireBytes,
    compiles: bool,
    emit_call_main: bool,
    extra_flags: basic_string_view<i8, char_traits_i8>,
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
    let kVerifyFunctions = false;
    let enabled_features = WasmEnabledFeatures::FromIsolate(isolate);
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(module_res, Result__shared_ptr_WasmModule);
    DecodeWasmModule(
        module_res,
        enabled_features,
        wire_bytes.module_bytes(),
        kVerifyFunctions,
        &raw mut unused_detected_features,
    );
    let _module_res = rt::guard(module_res);
    if !Result__shared_ptr_WasmModule::ok(module_res) {
        V8_Fatal(
            c"Check failed: %s.".as_ptr(),
            rt::va!(string::__Cr_c_str_const_e0295(WasmError::message(Result__shared_ptr_WasmModule::error_const(
                module_res
            )))),
        );
    }
    let module = (*Result__shared_ptr_WasmModule::value_const(module_res)).get();
    rt::check!(!module.is_null(), V8_Fatal, c"(module) != nullptr");
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"constant expression zone".as_ptr());
    let _zone = rt::guard(zone);
    rt::local!(out, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(out);
    let _out = rt::guard(out);
    rt::local!(names, NamesProvider);
    NamesProvider::ctor(names, module, wire_bytes.module_bytes());
    let _names = rt::guard(names);
    rt::local!(disassembler, MjsunitModuleDis);
    MjsunitModuleDis::ctor(disassembler, out, module, names, wire_bytes, allocator, !compiles);
    let _disassembler = rt::guard(disassembler);
    MjsunitModuleDis::PrintModule(disassembler, extra_flags, emit_call_main);
    let offsets = false; // Not supported by MjsunitModuleDis.
    MultiLineStringBuilder::WriteTo(out, os as *mut ostream, offsets, std::ptr::null_mut::<vector_BigO>());
}

/// Libfuzzer sometimes runs a test twice (for detecting memory leaks), and in
/// this case we do not want multiple outputs by this function.
/// Similarly if we explicitly execute the same test multiple times (via
/// `-runs=N`).
pub static GenerateTestCase_did_output_before: rt::Global<__Cr_atomic_d82f7<bool, __atomic_base_bool_0>> =
    rt::Global::zeroed();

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

/// Validate a module containing a few wasm-gc types. This can be done to
/// prepulate the TypeCanonicalizer with a few canonical types, so that a
/// module-specific type index is more likely to be different from its canonical
/// type index.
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
            base_VectorOf_T_256_260ef::<u8, 28>(kDummyModuleWireBytes.p()).to_Vector_const_u8_u8(),
        )
    };
    rt::check!(is_valid, V8_Fatal, c"is_valid");
    // As the types are reset on each run by the fuzzer, the validation should
    // have added new types to the TypeCanonicalizer.
    let _cmp = CmpGTImpl_usize_usize(TypeCanonicalizer::GetCurrentNumberOfTypes(GetTypeCanonicalizer()), type_count);
    rt::check!(_cmp, V8_Fatal, c"GetTypeCanonicalizer()->GetCurrentNumberOfTypes() > type_count");
}

/// On the first call, enables all staged wasm features and experimental features
/// that are ready for fuzzing. All subsequent calls are no-ops. This avoids race
/// conditions with threads reading the flags. Fuzzers are executed in their own
/// process anyway, so this should not interfere with anything.
pub unsafe fn EnableExperimentalWasmFeatures(isolate: *mut crate::include::v8_isolate::Isolate) {
    // Call the constructor exactly once (per process!). The compiler will
    // properly synchronize this.
    if EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard.begin() {
        *EnableExperimentalWasmFeatures_one_time_enable_experimental_features.p() =
            EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures::new(isolate);
        EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard.end();
    }
    // Ensure that within the same process we always pass the same isolate. You
    // would get surprising results otherwise.
    let _cmp = base_CmpEQImpl_T_T_424_904f3::<crate::include::v8_isolate::Isolate>(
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
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_stringref, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_imported_strings_utf8, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_acquire_release, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_compact_imports, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_custom_descriptors, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_wide_arithmetic, true);
        // Enable non-staged experimental features or other experimental flags
        // that we also want to fuzz, e.g., new optimizations.
        // Note: If you add a Wasm feature here, you will also have to add the
        // respective flag(s) to the mjsunit/wasm/generate-random-module.js test,
        // otherwise that fails on an unsupported feature.
        // You may also want to add the flag(s) to the JS file header in
        // `PrintModule()` of `mjsunit-module-disassembler-impl.h`, to make bugs
        // easier to reproduce with generated mjsunit test cases.

        // The "pure Wasm" part of this proposal is considered ready for
        // fuzzing, the JS-related part (prototypes etc) not yet.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_custom_descriptors, true);
        // Fuzz revectorization, which is otherwise still considered experimental.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_revectorize, true);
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

/// Call the constructor exactly once (per process!). The compiler will
/// properly synchronize this.
pub static EnableExperimentalWasmFeatures_one_time_enable_experimental_features: rt::Global<
    EnableExperimentalWasmFeatures_EnableExperimentalWasmFeatures,
> = rt::Global::zeroed();

pub static EnableExperimentalWasmFeatures_one_time_enable_experimental_features_guard: rt::StaticGuard =
    rt::StaticGuard::new();

/// Clear the type canonicalizer storage and re-add the dummy types.
pub unsafe fn ResetTypeCanonicalizer(isolate: *mut crate::include::v8_isolate::Isolate) {
    let i_isolate = isolate as *mut Isolate;
    // Make sure that there are no NativeModules left referencing the canonical
    // types. Collecting NativeModules can require two rounds of GC.
    let mut i: i32 = 0;
    while i < 2 && WasmEngine::NativeModuleCount(GetWasmEngine()) != 0 {
        {
            // We need to invoke GC without stack, otherwise the native module may
            // survive.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(i_isolate));
            let _no_stack_scanning = rt::guard(no_stack_scanning);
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
    /// The main entry point: Generate a module from the data, using
    /// `GenerateModule` defined below. Returns `-1` if the test case is not
    /// interesting for fuzzing; otherwise returns `0`.
    /// This should be returned to libfuzzer to indicate that the test case should
    /// not be added to the corpus (see
    /// https://llvm.org/docs/LibFuzzer.html#rejecting-unwanted-inputs).
    pub unsafe fn FuzzWasmModule(this: *mut Self, mut data: base_Vector_d161b<u8>, require_valid: bool) -> i32 {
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
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, FuzzerSupport::GetContext(support));
        let _context_scope = rt::guard(context_scope);
        // We explicitly enable staged WebAssembly features here to increase fuzzer
        // coverage. For libfuzzer fuzzers it is not possible that the fuzzer enables
        // the flag by itself.
        EnableExperimentalWasmFeatures(isolate);
        // Allow mixed old and new EH instructions in the same module for fuzzing, to
        // help us test the interaction between the two EH proposals without requiring
        // multiple modules.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing, true);
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"FuzzWasmModule".as_ptr());
        let _zone = rt::guard(zone);
        // The first byte specifies which flags are set.
        let mut flags_byte = if data.empty() { 0i32 } else { *data.op_index(0) as i32 } as u8;
        if !data.empty() {
            base_Vector_d161b::<u8>::op_add_assign(&raw mut data, 1);
        }
        // Enable Wasm type assertions half the time.
        let assert_types = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::local!(assert_types_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            assert_types_scope,
            &raw mut (*v8_flags.p()).wasm_assert_types,
            assert_types,
        );
        let _assert_types_scope = rt::guard(assert_types_scope);
        // Enable rescheduling of operations in the Turboshaft graph half the time.
        let turbofan_random_rescheduling = (flags_byte & 1) != 0;
        flags_byte >>= 1;
        rt::local!(rescheduling_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            rescheduling_scope,
            &raw mut (*v8_flags.p()).wasm_random_rescheduling,
            turbofan_random_rescheduling,
        );
        let _rescheduling_scope = rt::guard(rescheduling_scope);
        // The next byte specifies some internal configuration, like which function
        // is compiled with which compiler.
        let mut configuration_byte = if data.empty() { 0i32 } else { *data.op_index(0) as i32 } as u8;
        if !data.empty() {
            base_Vector_d161b::<u8>::op_add_assign(&raw mut data, 1);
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
            let compiler_config = configuration_byte as i32 % 3;
            tier_mask |= ((compiler_config == 0) as i32).wrapping_shl(i as u32) as u8;
            debug_mask |= ((compiler_config == 2) as i32).wrapping_shl(i as u32) as u8;
            i = i.wrapping_add(1);
            configuration_byte = (configuration_byte as i32 / 3) as u8;
        }
        configuration_byte = 0;
        // The purpose of setting the tier mask (which affects the initial
        // compilation of each function) is to deterministically test a combination
        // of Liftoff and Turbofan.
        rt::local!(tier_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(tier_mask_scope, &raw mut (*v8_flags.p()).wasm_tier_mask_for_testing, tier_mask as i32);
        let _tier_mask_scope = rt::guard(tier_mask_scope);
        rt::local!(debug_mask_scope, FlagScope<i32>);
        FlagScope::<i32>::ctor(
            debug_mask_scope,
            &raw mut (*v8_flags.p()).wasm_debug_mask_for_testing,
            debug_mask as i32,
        );
        let _debug_mask_scope = rt::guard(debug_mask_scope);
        let mut buffer = ZoneBuffer::new(zone, ZoneBuffer::kInitialSize);
        if !((**(this as *const *const WasmExecutionFuzzer_vtable)).GenerateModule)(
            this,
            i_isolate,
            zone,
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
    wire_bytes: base_Vector_d161b<u8>,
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
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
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
    rt::local!(eager_compile, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(eager_compile, &raw mut (*v8_flags.p()).wasm_lazy_compilation, false);
    let _eager_compile = rt::guard(eager_compile);
    // We want to keep dynamic tiering enabled because that changes the code
    // Liftoff generates as well as optimizing compilers' behavior (especially
    // around inlining). We switch it to synchronous mode to avoid the
    // nondeterminism of background jobs finishing at random times.
    rt::local!(sync_tier_up, FlagScope<bool>);
    FlagScope::<bool>::ctor_FlagValue_bool_ptr(sync_tier_up, &raw mut (*v8_flags.p()).wasm_sync_tier_up, true);
    let _sync_tier_up = rt::guard(sync_tier_up);
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, i_isolate, c"WasmFuzzerSyncCompile".as_ptr());
    let _thrower = rt::guard(thrower);
    let compiled_module: MaybeDirectHandle<WasmModuleObject> = {
        rt::temp!(t_2, CompileTimeImports);
        rt::temp!(t_4, UniqueArray<u8, *mut u8>);
        rt::temp!(t_3, UniqueArray<u8, *const u8>);
        WasmEngine::SyncCompile(
            GetWasmEngine(),
            i_isolate,
            enabled_features,
            {
                CompileTimeImportsForFuzzing(t_2.p());
                t_2.live()
            },
            thrower,
            {
                UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(t_3.p(), {
                    base_UniqueCopyOf_T_189_36b79::<u8>(t_4.p(), wire_bytes);
                    t_4.live()
                });
                t_3.live()
            },
            basic_string_view::<i8, char_traits_i8>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
    };
    let _cmp = CmpEQImpl_bool_bool(valid, !compiled_module.is_null());
    rt::check!(_cmp, V8_Fatal, c"valid == !compiled_module.is_null()");
    let _cmp = CmpEQImpl_bool_bool(!valid, ErrorThrower::error(thrower));
    rt::check!(_cmp, V8_Fatal, c"!valid == thrower.error()");
    if require_valid && !valid {
        V8_Fatal(c"Generated module should validate, but got: %s".as_ptr(), rt::va!(ErrorThrower::error_msg(thrower)));
    }
    ErrorThrower::Reset(thrower);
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

pub const kMaxFuzzerInputSize: i32 = 512;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer_vtable {
    pub destroy: unsafe fn(*mut WasmExecutionFuzzer),
    pub delete: unsafe fn(*mut WasmExecutionFuzzer),
    pub max_input_size: unsafe fn(*const WasmExecutionFuzzer) -> usize,
    pub GenerateModule:
        unsafe fn(*mut WasmExecutionFuzzer, *mut Isolate, *mut Zone, base_Vector_d161b<u8>, *mut ZoneBuffer) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmExecutionFuzzer {
    pub vptr: *const rt::Table,
}

pub static WasmExecutionFuzzer_VTABLE: rt::Const<(rt::VTable<WasmExecutionFuzzer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmExecutionFuzzer_vtable {
            destroy: WasmExecutionFuzzer::dtor,
            delete: |p0| unsafe {
                WasmExecutionFuzzer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            max_input_size: WasmExecutionFuzzer::max_input_size,
            GenerateModule: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl WasmExecutionFuzzer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const WasmExecutionFuzzer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn max_input_size(this: *const Self) -> usize { kMaxFuzzerInputSize as usize }
}
