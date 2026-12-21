// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/ranges_operations.h, third_party/libc++/src/include/__functional/reference_wrapper.h

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_platform::{JobDelegate, TraceStateObserver};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_wasm::{CompiledWasmModule, ModuleCachingInterface};
use crate::lib::functional;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{
    EqualToVoid, HashPtr, LessVoid, RangesLess, __hash_impl, __hash_impl_2, __is_null_fn, __is_null_fn_2,
    __maybe_derive_from_unary_function, __policy, __policy_func, __policy_func_101, __policy_func_106,
    __policy_func_117, __policy_func_118, __policy_func_120, __policy_func_19, __policy_func_4, __policy_func_6,
    __policy_func_72, __policy_func_73, __policy_func_81, __policy_func_82, __policy_func_83, __policy_func_85,
    __policy_func_97, __policy_storage, __throw_bad_function_call_2, equal_to, function_28, function_4, function_41,
    function_5, function_6, function_8, function_9, greater, hash, less,
};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::string::{cmp, string};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{ResultDuration,
ResultInstant, ResultParsedDate, ResultParsedDateTime, ResultParsedZonedDateTime, ResultPlainTime};
use crate::lib::tuple::tuple_3;
use crate::lib::type_traits::{__invoke_r_void_2, false_type};
use crate::lib::variant::VariantWasmModuleObject;
use crate::lib::vector::vector;
use crate::src::base::once;
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::base::thread_id::ThreadId;
use crate::src::baseline::baseline_compiler::{TryEmitInlineSmiCompareClosure, TryEmitInlineSmiCompareClosure_2};
use crate::src::builtins::builtins::{Builtin, lt};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::{TNode, UintPtrT, Word32T};
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, IsStaticFlag, SilenceNanMode, VariableMode, WasmCodePointer,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::{heap_refs, turbofan_types};
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::TopLevelLiveRange;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::common_operator::{
    DeoptimizeParameters, LoadTrustedPointerParameters, ObjectStateInfo, RegionObservability, TypedObjectStateInfo,
    eq_deoptimize_parameters,
};
use crate::src::compiler::escape_analysis::{EffectGraphReducerReduction, EscapeAnalysisClosure, Variable};
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
use crate::src::compiler::graph_assembler::GraphAssemblerLabel0;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, SharedFunctionInfoRef, eq_object_ref};
use crate::src::compiler::js_call_reducer::{
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4, JSCallReducerAssemblerClosure,
    JSCallReducerAssemblerFor1ZeroUntilClosure, JSCallReducerAssemblerFor1ZeroUntilClosure_2,
    JSCallReducerAssemblerForZeroUntilClosure, JSCallReducerAssemblerForZeroUntilClosure_2,
    ReduceArrayPrototypeIndexOfIncludesClosure, ReduceStringPrototypeSliceClosure,
    ReduceStringPrototypeSubstringClosure,
};
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, ConstructForwardVarargsParameters, ToObjectMode,
};
use crate::src::compiler::js_typed_lowering::{
    JSTypedLoweringReduceJSLoadContextClosure, JSTypedLoweringReduceJSLoadContextClosure_2,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{S128ImmediateParameter, ShiftKind, StorePairRepresentation, TruncateKind, eq};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::{
    NewBytecodeHandlerCompilationJobClosure, NewBytecodeHandlerCompilationJobTSAClosure,
    NewCSLinkageCodeStubBuiltinCompilationJobClosure, NewJSLinkageCodeStubBuiltinCompilationJobClosure,
};
use crate::src::compiler::simplified_operator::{BigIntOperationHint, NumberOperationHint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducerCreateSubstringClosure, MachineLoweringReducerCreateSubstringClosure_2,
    ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure, ReduceStringLocaleCompareIntlClosure,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    AnalyzeClosure, TypeInferenceReducerRefineTypesAfterBranchClosure,
    TypeInferenceReducerRefineTypesAfterBranchClosure_2,
};
use crate::src::compiler::turboshaft::typer::{
    AddClosure, DivideClosure, MaxClosure, MinClosure, MultiplyClosure, PowerClosure, SubtractClosure,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::copies::base::once::{CallOnceClosure, CallOnceClosureCodeRange};
use crate::src::copies::lib::tuple::cmp_value_node;
use crate::src::copies::lib::utility::{eq_store_representation, eq_u32_i32, eq_u32_machine_type};
use crate::src::debug::debug::{ClearAllDebuggerHintsClosure, RemoveAllCoverageInfosClosure};
use crate::src::debug::debug_interface::{GetPrivateMembersClosure, GetPrivateMembersClosure_2};
use crate::src::debug::debug_scopes::{
    DeclaresLocalsClosure, GetVariableInfoClosure, ScopeIteratorScopeType, ScopeObjectClosure,
};
use crate::src::execution::isolate::{Isolate, PromiseHandler};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::finalization_registry_cleanup_task::RunInternalClosure;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::{ClearFlushedJsFunctionsClosure, ParallelItem, ProcessJSWeakRefsClosure};
use crate::src::heap::scavenger::ProcessWeakCellsClosure;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_locale::GetKeywordValuesFromLocaleClosure;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::{
    MapUpdaterCompleteInobjectSlackTrackingClosure, MapUpdaterCompleteInobjectSlackTrackingClosure_2,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::shared_function_info::SharedFunctionInfoClosure;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::objects::union::Number;
use crate::src::profiler::heap_snapshot_generator::CollectTemporaryNativeContextTagsClosure;
use crate::src::regexp::regexp_bytecodes;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::canonical_types::{CanonicalGroup, CanonicalSingletonGroup};
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_js::{
    ImplSetMoreFunctionsCanBeSerializedCallbackClosure, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __is_null(__ptr: Option<unsafe fn(*mut Heap, usize, usize, bool)>) -> bool { __ptr.is_none() }

pub static CREATE_POLICY_COLLECT_TEMPORARY_NATIVE_CONTEXT_TAGS_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_collect_temporary_native_context_tags_closure),
        __destroy: Some(__policy::__large_destroy_c_collect_temporary_native_context_tags_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_4),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_set_more_functions_can_be_serialized_callback_closure_2),
        __destroy: Some(__policy::__large_destroy_c_set_more_functions_can_be_serialized_callback_closure_2),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_double_array_min_max_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_double_array_min_max_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_locale_compare_intl_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_locale_compare_intl_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_2),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_set_more_functions_can_be_serialized_callback_closure),
        __destroy: Some(__policy::__large_destroy_c_set_more_functions_can_be_serialized_callback_closure),
        __is_null: false,
        __type_info: Ptr::null(),
    });

pub static CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_new_array_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_new_array_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_try_emit_inline_smi_compare_closure),
    __destroy: Some(__policy::__large_destroy_c_try_emit_inline_smi_compare_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_refine_types_after_branch_closure),
    __destroy: Some(__policy::__large_destroy_c_refine_types_after_branch_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_try_emit_inline_smi_compare_closure_2),
    __destroy: Some(__policy::__large_destroy_c_try_emit_inline_smi_compare_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_CALL_ONCE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_once_closure),
    __destroy: Some(__policy::__large_destroy_c_call_once_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_refine_types_after_branch_closure_2),
    __destroy: Some(__policy::__large_destroy_c_refine_types_after_branch_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_call_once_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallOnceClosureCodeRange>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_try_emit_inline_smi_compare_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_try_emit_inline_smi_compare_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_new_array_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_double_array_min_max_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_locale_compare_intl_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_refine_types_after_branch_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(Ptr::new(p0))
        .raw()
    }

    pub unsafe extern "C" fn __large_clone_c_refine_types_after_branch_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_collect_temporary_native_context_tags_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CollectTemporaryNativeContextTagsClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_set_more_functions_can_be_serialized_callback_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_destroy_c_call_once_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallOnceClosureCodeRange>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_try_emit_inline_smi_compare_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_try_emit_inline_smi_compare_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_new_array_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_double_array_min_max_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_locale_compare_intl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_refine_types_after_branch_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_refine_types_after_branch_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(
            Ptr::new(p0),
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_collect_temporary_native_context_tags_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectTemporaryNativeContextTagsClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_set_more_functions_can_be_serialized_callback_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>().is_null() {
            __s.cast::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_set_more_functions_can_be_serialized_callback_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy_set_more_functions_can_be_serialized_callback_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_set_more_functions_can_be_serialized_callback_closure_2(__s: Ptr<rt::c_void>) {
        if !__s.cast::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>().is_null() {
            __s.cast::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy_set_more_functions_can_be_serialized_callback_closure_2(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const i8) -> bool> {
    pub unsafe fn __empty_func_plain_str(p0: *const __policy_storage, p1: *const i8) -> bool {
        Self::__empty_func_3::<Ptr<i8>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_fn_str(p0: *const __policy_storage, p1: *const i8) -> bool {
        Self::__call_func_with_arg_fn::<Ptr<i8>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_str),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn(&self, __f: Option<unsafe fn(*const i8) -> bool>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn::<*const i8>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_str);
        self.m().__policy = __policy::__create::<Option<unsafe fn(*const i8) -> bool>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(*const i8) -> bool>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*const i8) -> bool>>())
                    .cast::<Option<unsafe fn(*const i8) -> bool>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_2(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> bool> {
    pub unsafe fn __empty_func_plain_i32(p0: *const __policy_storage, p1: i32) -> bool {
        Self::__empty_func_3(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_4() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_i32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_12(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> i32> {
    pub unsafe fn __empty_func_plain_i32_2(p0: *const __policy_storage, p1: i32) -> i32 {
        Self::__empty_func_3(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_6() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_i32_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_35(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, isize) -> isize> {
    pub unsafe fn __empty_func_plain_isize(p0: *const __policy_storage, p1: isize) -> isize {
        Self::__empty_func_3(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_7() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_isize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_40(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> {
    #[inline]
    pub unsafe fn __empty_func_str(ret: Ptr<string>, p1: Ptr<__policy_storage>, p2: Ptr<i8>) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __empty_func_plain_str_2(p0: *mut string, p1: *const __policy_storage, p2: *const i8) {
        Self::__empty_func_str(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_get_keyword_values_from_locale_closure_2(
        p0: *mut string,
        p1: *const __policy_storage,
        p2: *const i8,
    ) {
        Self::__call_func_get_keyword_values_from_locale_closure::<Collator>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_get_keyword_values_from_locale_closure(
        p0: *mut string,
        p1: *const __policy_storage,
        p2: *const i8,
    ) {
        Self::__call_func_get_keyword_values_from_locale_closure::<Calendar>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn new_8() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_str_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_keyword_values_from_locale_closure_2(
        &self,
        __f: Ptr<GetKeywordValuesFromLocaleClosure<Collator>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_keyword_values_from_locale_closure_2);
        self.m().__policy = __policy::__create::<GetKeywordValuesFromLocaleClosure<Collator>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetKeywordValuesFromLocaleClosure<Collator>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocaleClosure<Collator>>())
                    .cast::<GetKeywordValuesFromLocaleClosure<Collator>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_keyword_values_from_locale_closure(
        &self,
        __f: Ptr<GetKeywordValuesFromLocaleClosure<Calendar>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_keyword_values_from_locale_closure);
        self.m().__policy = __policy::__create::<GetKeywordValuesFromLocaleClosure<Calendar>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetKeywordValuesFromLocaleClosure<Calendar>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocaleClosure<Calendar>>())
                    .cast::<GetKeywordValuesFromLocaleClosure<Calendar>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_46(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_str(&self, ret: Ptr<string>, __args: Ptr<i8>) {
        rt::known(self.__func)(ret.raw(), self.__buf.p().raw(), __args.raw());
    }
}

impl __policy_func_19 {
    pub unsafe fn __empty_func_plain_15(p0: *mut vector<string, allocator<string>>, p1: *const __policy_storage) {
        Self::__empty_func(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_23() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_15),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_35(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_19(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_62(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_15(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    pub unsafe fn __empty_func_plain_89(p0: *const __policy_storage) -> usize { Self::__empty_func_2(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn new_97() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_89),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_152(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> usize> {
    pub unsafe fn __empty_func_plain_usize(p0: *const __policy_storage, p1: usize) -> usize {
        Self::__empty_func_3(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_98() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_usize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_153(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Float32) -> Float32> {
    pub unsafe fn __empty_func_plain_float32(p0: *const __policy_storage, p1: *mut Float32) -> Float32 {
        Self::__empty_func_3::<Ptr<Float32>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_103() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_float32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_160(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Float64) -> Float64> {
    pub unsafe fn __empty_func_plain_float64(p0: *const __policy_storage, p1: *mut Float64) -> Float64 {
        Self::__empty_func_3::<Ptr<Float64>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_104() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_float64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_161(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_83 {
    pub unsafe fn __empty_func_plain_map_handle(
        p0: *const __policy_storage,
        p1: *mut Handle_2<Map>,
    ) -> MaybeHandle<Map> {
        Self::__empty_func_3::<Ptr<Handle_2<Map>>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_105() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_map_handle),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_169(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> {
    pub unsafe fn __empty_func_plain_90(p0: *const __policy_storage) -> TNode<Boolean> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_106() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_90),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_116(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_172(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_85 {
    pub unsafe fn __empty_func_plain_number(p0: *const __policy_storage, p1: *mut TNode<Number>) -> TNode<Boolean> {
        Self::__empty_func_3::<Ptr<TNode<Number>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func_with_arg_3::<
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
            _,
            _,
            _,
            _,
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func_with_arg_3::<
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
            _,
            _,
            _,
            _,
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_for_zero_until_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func_with_arg_3::<JSCallReducerAssemblerForZeroUntilClosure, _, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_for1_zero_until_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func_with_arg_3::<JSCallReducerAssemblerFor1ZeroUntilClosure, _, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn new_107() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_number),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure(
        &self,
        __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure);
        self.m().__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>())
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_2(
        &self,
        __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_2);
        self.m().__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>())
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_zero_until_closure(&self, __f: Ptr<JSCallReducerAssemblerForZeroUntilClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_for_zero_until_closure);
        self.m().__policy = __policy::__create::<JSCallReducerAssemblerForZeroUntilClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSCallReducerAssemblerForZeroUntilClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerForZeroUntilClosure>())
                    .cast::<JSCallReducerAssemblerForZeroUntilClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_for1_zero_until_closure(&self, __f: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_for1_zero_until_closure);
        self.m().__policy = __policy::__create::<JSCallReducerAssemblerFor1ZeroUntilClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSCallReducerAssemblerFor1ZeroUntilClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerFor1ZeroUntilClosure>())
                    .cast::<JSCallReducerAssemblerFor1ZeroUntilClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_117(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_173(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> {
    pub unsafe fn __empty_func_plain_92(p0: *const __policy_storage) -> TNode<Object> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_js_load_context_closure(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func::<JSTypedLoweringReduceJSLoadContextClosure, Number>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_js_load_context_closure_2(p0: *const __policy_storage) -> TNode<Object> {
        Self::__call_func::<JSTypedLoweringReduceJSLoadContextClosure_2, Number>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_109() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_92),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure(
        &self,
        __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_js_load_context_closure);
        self.m().__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSTypedLoweringReduceJSLoadContextClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure>())
                    .cast::<JSTypedLoweringReduceJSLoadContextClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_2(
        &self,
        __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_js_load_context_closure_2);
        self.m().__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSTypedLoweringReduceJSLoadContextClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_2>())
                    .cast::<JSTypedLoweringReduceJSLoadContextClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_121(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_188(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> {
    pub unsafe fn __empty_func_plain_93(p0: *const __policy_storage) -> TNode<String> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_110() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_93),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_123(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_195(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> {
    pub unsafe fn __empty_func_plain_95(p0: *const __policy_storage) -> TNode<UintPtrT> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_112() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_95),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_125(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_199(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> {
    pub unsafe fn __empty_func_plain_96(p0: *const __policy_storage) -> TNode<Number> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_string_prototype_substring_closure(
        p0: *const __policy_storage,
    ) -> TNode<Number> {
        Self::__call_func::<ReduceStringPrototypeSubstringClosure, Smi>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_string_prototype_slice_closure(
        p0: *const __policy_storage,
    ) -> TNode<Number> {
        Self::__call_func::<ReduceStringPrototypeSliceClosure, Smi>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_index_of_includes_closure(
        p0: *const __policy_storage,
    ) -> TNode<Number> {
        Self::__call_func::<ReduceArrayPrototypeIndexOfIncludesClosure, Smi>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_113() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_96),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_substring_closure(
        &self,
        __f: Ptr<ReduceStringPrototypeSubstringClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_string_prototype_substring_closure);
        self.m().__policy = __policy::__create::<ReduceStringPrototypeSubstringClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ReduceStringPrototypeSubstringClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ReduceStringPrototypeSubstringClosure>())
                    .cast::<ReduceStringPrototypeSubstringClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure(
        &self,
        __f: Ptr<ReduceStringPrototypeSliceClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_string_prototype_slice_closure);
        self.m().__policy = __policy::__create::<ReduceStringPrototypeSliceClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ReduceStringPrototypeSliceClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ReduceStringPrototypeSliceClosure>())
                    .cast::<ReduceStringPrototypeSliceClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_index_of_includes_closure(
        &self,
        __f: Ptr<ReduceArrayPrototypeIndexOfIncludesClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_array_prototype_index_of_includes_closure);
        self.m().__policy = __policy::__create::<ReduceArrayPrototypeIndexOfIncludesClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ReduceArrayPrototypeIndexOfIncludesClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeIndexOfIncludesClosure>())
                    .cast::<ReduceArrayPrototypeIndexOfIncludesClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_127(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_202(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_97 {
    pub unsafe fn __empty_func_plain_number_2(p0: *const __policy_storage, p1: *mut TNode<Number>) -> TNode<Number> {
        Self::__empty_func_3::<Ptr<TNode<Number>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_3(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func_with_arg_3::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure, _, _, _, _>(
            Ptr::new(p0),
            *p1,
        )
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_4(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func_with_arg_3::<
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
            _,
            _,
            _,
            _,
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_for_zero_until_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func_with_arg_3::<JSCallReducerAssemblerForZeroUntilClosure_2, _, _, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_for1_zero_until_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func_with_arg_3::<JSCallReducerAssemblerFor1ZeroUntilClosure_2, _, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn new_114() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_number_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_3(
        &self,
        __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_3);
        self.m().__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>())
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_4(
        &self,
        __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_4);
        self.m().__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>())
                    .cast::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_zero_until_closure_2(
        &self,
        __f: Ptr<JSCallReducerAssemblerForZeroUntilClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_for_zero_until_closure_2);
        self.m().__policy = __policy::__create::<JSCallReducerAssemblerForZeroUntilClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSCallReducerAssemblerForZeroUntilClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerForZeroUntilClosure_2>())
                    .cast::<JSCallReducerAssemblerForZeroUntilClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_for1_zero_until_closure_2(
        &self,
        __f: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_for1_zero_until_closure_2);
        self.m().__policy = __policy::__create::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>())
                    .cast::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_128(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_204(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> {
    pub unsafe fn __empty_func_plain_97(p0: *const __policy_storage) -> TNode<Word32T> {
        Self::__empty_func_2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_115() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_97),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_129(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_206(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_policy_storage(p1: Ptr<__policy_storage>) { __throw_bad_function_call_2() }

    pub unsafe fn __empty_func_plain_98(p0: *const __policy_storage) { Self::__empty_func_policy_storage(Ptr::new(p0)) }

    pub unsafe fn __call_func_plain_call_once_closure_2(p0: *const __policy_storage) {
        Self::__call_func_2::<CallOnceClosure>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_call_once_closure_4(p0: *const __policy_storage) {
        Self::__call_func_5::<CallOnceClosureCodeRange>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_call_once_closure(p0: *const __policy_storage) {
        Self::__call_func_2::<once::CallOnceClosure<StartupData>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new_117() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_98),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_3(&self, __f: Ptr<once::CallOnceClosure<StartupData>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure);
        self.m().__policy = __policy::__create::<once::CallOnceClosure<StartupData>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<once::CallOnceClosure<StartupData>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<once::CallOnceClosure<StartupData>>())
                    .cast::<once::CallOnceClosure<StartupData>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_5(&self, __f: Ptr<CallOnceClosureCodeRange>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure_4);
        self.m().__policy = __policy::__create::<CallOnceClosureCodeRange>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CallOnceClosureCodeRange>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosureCodeRange>()).cast::<CallOnceClosureCodeRange>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure(&self, __f: Ptr<CallOnceClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure_2);
        self.m().__policy = __policy::__create::<CallOnceClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallOnceClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<CallOnceClosure>()).cast::<CallOnceClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_137(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_104(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn assign_90(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> {
    pub unsafe fn __empty_func_plain_native_module(p0: *const __policy_storage, p1: *const shared_ptr<NativeModule>) {
        Self::__empty_func_4::<Ptr<shared_ptr<NativeModule>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_set_more_functions_can_be_serialized_callback_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_with_arg_2::<
            ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
            _,
            Ptr<shared_ptr<NativeModule>>,
            (),
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_with_arg_2::<
            WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
            _,
            Ptr<shared_ptr<NativeModule>>,
            (),
        >(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn new_119() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_native_module),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_more_functions_can_be_serialized_callback_closure(
        &self,
        __f: Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_set_more_functions_can_be_serialized_callback_closure);
        self.m().__policy = __policy::__create::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(),
                ImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>())
                    .cast::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(),
                ImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_more_functions_can_be_serialized_callback_closure_2(
        &self,
        __f: Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_set_more_functions_can_be_serialized_callback_closure_2);
        self.m().__policy = __policy::__create::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(),
                WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>())
                    .cast::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(),
                WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_move_106(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_223(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_92(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func_101 {
    pub unsafe fn __empty_func_plain_i32_u8(
        p0: *const __policy_storage,
        p1: i32,
        p2: *mut span<u8>,
        p3: *mut span<u8>,
        p4: *mut string_view,
    ) {
        Self::__empty_func_7(Ptr::new(p0), p1, Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
    }

    #[inline]
    pub unsafe fn new_122() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_i32_u8),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_move_108(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_234(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_93(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn call_i32_u8(
        &self,
        __args: i32,
        __args_2: Ptr<span<u8>>,
        __args_3: Ptr<span<u8>>,
        __args_4: Ptr<string_view>,
    ) {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2.raw(), __args_3.raw(), __args_4.raw());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    pub unsafe fn __empty_func_plain_wasm_module_object(p0: *const __policy_storage, p1: *mut VariantWasmModuleObject) {
        Self::__empty_func_4::<Ptr<VariantWasmModuleObject>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_125() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_wasm_module_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_148(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_241(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    pub unsafe fn __empty_func_plain_module_caching_interface(
        p0: *const __policy_storage,
        p1: *mut ModuleCachingInterface,
    ) {
        Self::__empty_func_4::<Ptr<ModuleCachingInterface>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_128() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_module_caching_interface),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_247(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_117 {
    pub unsafe fn __empty_func_plain_number_object(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
        p2: *mut TNode<Object>,
    ) {
        Self::__empty_func_5::<Ptr<TNode<Number>>, Ptr<TNode<Object>>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn new_133() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_number_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_158(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_281(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> {
    pub unsafe fn __empty_func_plain_map_tagged(p0: *const __policy_storage, p1: *mut Tagged<Map>) {
        Self::__empty_func_4::<Ptr<Tagged<Map>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_complete_inobject_slack_tracking_closure(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_with_arg::<MapUpdaterCompleteInobjectSlackTrackingClosure, _, Tagged<Map>>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_complete_inobject_slack_tracking_closure_2(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_with_arg::<MapUpdaterCompleteInobjectSlackTrackingClosure_2, _, Tagged<Map>>(
            Ptr::new(p0),
            *p1,
        )
    }

    #[inline]
    pub unsafe fn new_134() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_map_tagged),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_complete_inobject_slack_tracking_closure(
        &self,
        __f: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_complete_inobject_slack_tracking_closure);
        self.m().__policy = __policy::__create::<MapUpdaterCompleteInobjectSlackTrackingClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<MapUpdaterCompleteInobjectSlackTrackingClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<MapUpdaterCompleteInobjectSlackTrackingClosure>())
                    .cast::<MapUpdaterCompleteInobjectSlackTrackingClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_complete_inobject_slack_tracking_closure_2(
        &self,
        __f: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_complete_inobject_slack_tracking_closure_2);
        self.m().__policy = __policy::__create::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_284(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    pub unsafe fn __empty_func_plain_void(p0: *const __policy_storage, p1: *mut rt::c_void, p2: *mut string_view) {
        Self::__empty_func_5::<Ptr<rt::c_void>, Ptr<string_view>>(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn new_138() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_void),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_172(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_303(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    pub unsafe fn __empty_func_plain_str_crash_key_size(
        p0: *const __policy_storage,
        p1: *const i8,
        p2: i32,
    ) -> *mut rt::c_void {
        Self::__empty_func_6::<i8, _, Ptr<rt::c_void>>(Ptr::new(p0), Ptr::new(p1), CrashKeySize::from_raw(p2)).raw()
    }

    #[inline]
    pub unsafe fn new_139() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_str_crash_key_size),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_174(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_305(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_str_crash_key_size(&self, __args: Ptr<i8>, __args_2: CrashKeySize) -> Ptr<rt::c_void> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2 as i32))
    }
}

impl __policy_func_4 {
    pub unsafe fn __call_func_plain_analyze_closure_2(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_with_3_args::<
            AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
            Ptr<ostream>,
            Ptr<Graph>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), *p3)
    }

    pub unsafe fn __call_func_plain_analyze_closure(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_with_3_args::<
            AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>,
            Ptr<ostream>,
            Ptr<Graph>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), *p3)
    }

    #[inline]
    pub unsafe fn construct_from_analyze_closure(
        &self,
        __f: Ptr<AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_analyze_closure_2);
        self.m().__policy = __policy::__create::<
            AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                >())
                .cast::<AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_analyze_closure_2(
        &self,
        __f: Ptr<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_analyze_closure);
        self.m().__policy = __policy::__create::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>())
                    .cast::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_5(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_14(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_6 {
    pub unsafe fn __call_func_plain_declares_locals_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object, Handle<Object>>,
        p3: u32,
    ) -> bool {
        Self::__call_func_with_3_args::<DeclaresLocalsClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    pub unsafe fn __call_func_plain_get_variable_info_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object, Handle<Object>>,
        p3: u32,
    ) -> bool {
        Self::__call_func_with_3_args::<GetVariableInfoClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    pub unsafe fn __call_func_plain_scope_object_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object, Handle<Object>>,
        p3: u32,
    ) -> bool {
        Self::__call_func_with_3_args::<ScopeObjectClosure, _, _, _>(
            Ptr::new(p0),
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    #[inline]
    pub unsafe fn construct_from_declares_locals_closure(&self, __f: Ptr<DeclaresLocalsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_declares_locals_closure);
        self.m().__policy = __policy::__create::<DeclaresLocalsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<DeclaresLocalsClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<DeclaresLocalsClosure>()).cast::<DeclaresLocalsClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_variable_info_closure(&self, __f: Ptr<GetVariableInfoClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_variable_info_closure);
        self.m().__policy = __policy::__create::<GetVariableInfoClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetVariableInfoClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetVariableInfoClosure>()).cast::<GetVariableInfoClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_scope_object_closure(&self, __f: Ptr<ScopeObjectClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_scope_object_closure);
        self.m().__policy = __policy::__create::<ScopeObjectClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ScopeObjectClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ScopeObjectClosure>()).cast::<ScopeObjectClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_18(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_string(
        &self,
        __args: Ptr<DirectHandle<String>>,
        __args_2: Ptr<DirectHandle<Object, Handle<Object>>>,
        __args_3: ScopeIteratorScopeType,
    ) -> bool {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3 as u32)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool> {
    pub unsafe fn __call_func_plain_fn_instance_type(p0: *const __policy_storage, p1: InstanceType) -> bool {
        Self::__call_func_with_arg_fn(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn construct_from_fn_3(&self, __f: Option<unsafe fn(InstanceType) -> bool>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn::<InstanceType>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_instance_type);
        self.m().__policy = __policy::__create::<Option<unsafe fn(InstanceType) -> bool>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(InstanceType) -> bool>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(InstanceType) -> bool>>())
                    .cast::<Option<unsafe fn(InstanceType) -> bool>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_8(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_19(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8) -> bool> {
    pub unsafe fn __call_func_plain_fn_variable_mode(p0: *const __policy_storage, p1: u8) -> bool {
        Self::__call_func_with_arg_fn(Ptr::new(p0), VariableMode::from_raw(p1))
    }

    #[inline]
    pub unsafe fn construct_from_fn_4(&self, __f: Option<unsafe fn(u8) -> bool>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn::<u8>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_variable_mode);
        self.m().__policy = __policy::__create::<Option<unsafe fn(u8) -> bool>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(u8) -> bool>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(u8) -> bool>>()).cast::<Option<unsafe fn(u8) -> bool>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_20(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn destroy_22(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_is_static_flag(&self, __args: IsStaticFlag) -> bool {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8)
    }

    #[inline]
    pub unsafe fn call_variable_mode(&self, __args: VariableMode) -> bool {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> {
    pub unsafe fn __call_func_plain_add_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<AddClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_subtract_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<SubtractClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_multiply_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<MultiplyClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_divide_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<DivideClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_min_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<MinClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_max_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<MaxClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_power_closure_f64(p0: *const __policy_storage, p1: f64, p2: f64) -> f64 {
        Self::__call_func_with_2_args::<PowerClosure<64>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_add_closure(&self, __f: Ptr<AddClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_add_closure_f64);
        self.m().__policy = __policy::__create::<AddClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<AddClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<AddClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_subtract_closure(&self, __f: Ptr<SubtractClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_subtract_closure_f64);
        self.m().__policy = __policy::__create::<SubtractClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SubtractClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<SubtractClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_multiply_closure(&self, __f: Ptr<MultiplyClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_multiply_closure_f64);
        self.m().__policy = __policy::__create::<MultiplyClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MultiplyClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MultiplyClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_divide_closure(&self, __f: Ptr<DivideClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_divide_closure_f64);
        self.m().__policy = __policy::__create::<DivideClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<DivideClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<DivideClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_min_closure(&self, __f: Ptr<MinClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_min_closure_f64);
        self.m().__policy = __policy::__create::<MinClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MinClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MinClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_max_closure(&self, __f: Ptr<MaxClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_max_closure_f64);
        self.m().__policy = __policy::__create::<MaxClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MaxClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MaxClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_power_closure(&self, __f: Ptr<PowerClosure<64>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_power_closure_f64);
        self.m().__policy = __policy::__create::<PowerClosure<64>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<PowerClosure<64>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<PowerClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_28(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> {
    pub unsafe fn __call_func_plain_add_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<AddClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_subtract_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<SubtractClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_multiply_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<MultiplyClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_divide_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<DivideClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_min_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<MinClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_max_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<MaxClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    pub unsafe fn __call_func_plain_power_closure_f32(p0: *const __policy_storage, p1: f32, p2: f32) -> f32 {
        Self::__call_func_with_2_args::<PowerClosure<32>, _, _, _, _>(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_add_closure_2(&self, __f: Ptr<AddClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_add_closure_f32);
        self.m().__policy = __policy::__create::<AddClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<AddClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<AddClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_subtract_closure_2(&self, __f: Ptr<SubtractClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_subtract_closure_f32);
        self.m().__policy = __policy::__create::<SubtractClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SubtractClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<SubtractClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_multiply_closure_2(&self, __f: Ptr<MultiplyClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_multiply_closure_f32);
        self.m().__policy = __policy::__create::<MultiplyClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MultiplyClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MultiplyClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_divide_closure_2(&self, __f: Ptr<DivideClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_divide_closure_f32);
        self.m().__policy = __policy::__create::<DivideClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<DivideClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<DivideClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_min_closure_2(&self, __f: Ptr<MinClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_min_closure_f32);
        self.m().__policy = __policy::__create::<MinClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MinClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MinClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_max_closure_2(&self, __f: Ptr<MaxClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_max_closure_f32);
        self.m().__policy = __policy::__create::<MaxClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<MaxClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<MaxClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_power_closure_2(&self, __f: Ptr<PowerClosure<32>>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_power_closure_f32);
        self.m().__policy = __policy::__create::<PowerClosure<32>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<PowerClosure<32>>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<PowerClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_33(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_81 {
    pub unsafe fn __call_func_plain_fn_isolate(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *const FormattedValue,
    ) -> MaybeDirectHandle<JSArray> {
        Self::__call_func_fn_formatted_value(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn construct_from_fn_8(
        &self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_isolate);
        self.m().__policy = __policy::__create::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>>(),
                __f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                >())
                .cast::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_167(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_82 {
    pub unsafe fn __call_func_plain_fn_isolate_2(
        p0: *const __policy_storage,
        p1: *mut Isolate,
        p2: *const FormattedValue,
    ) -> MaybeDirectHandle<String> {
        Self::__call_func_fn_formatted_value(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn construct_from_fn_9(
        &self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String>>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_isolate_2);
        self.m().__policy =
            __policy::__create::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>(),
                __f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
                >())
                .cast::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_168(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    pub unsafe fn __call_func_plain_new_cs_linkage_code_stub_builtin_compilation_job_closure(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<NewCSLinkageCodeStubBuiltinCompilationJobClosure, Ptr<Zone>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
        .raw()
    }

    pub unsafe fn __call_func_plain_new_js_linkage_code_stub_builtin_compilation_job_closure(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<NewJSLinkageCodeStubBuiltinCompilationJobClosure, Ptr<Zone>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
        .raw()
    }

    pub unsafe fn __call_func_plain_new_bytecode_handler_compilation_job_closure(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<NewBytecodeHandlerCompilationJobClosure, Ptr<Zone>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
        .raw()
    }

    pub unsafe fn __call_func_plain_new_bytecode_handler_compilation_job_tsa_closure(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<NewBytecodeHandlerCompilationJobTSAClosure, Ptr<Zone>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
        .raw()
    }

    #[inline]
    pub unsafe fn construct_from_new_cs_linkage_code_stub_builtin_compilation_job_closure(
        &self,
        __f: Ptr<NewCSLinkageCodeStubBuiltinCompilationJobClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_new_cs_linkage_code_stub_builtin_compilation_job_closure);
        self.m().__policy = __policy::__create::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>())
                    .cast::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_js_linkage_code_stub_builtin_compilation_job_closure(
        &self,
        __f: Ptr<NewJSLinkageCodeStubBuiltinCompilationJobClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_new_js_linkage_code_stub_builtin_compilation_job_closure);
        self.m().__policy = __policy::__create::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>())
                    .cast::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_bytecode_handler_compilation_job_closure(
        &self,
        __f: Ptr<NewBytecodeHandlerCompilationJobClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_new_bytecode_handler_compilation_job_closure);
        self.m().__policy = __policy::__create::<NewBytecodeHandlerCompilationJobClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<NewBytecodeHandlerCompilationJobClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<NewBytecodeHandlerCompilationJobClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_bytecode_handler_compilation_job_tsa_closure(
        &self,
        __f: Ptr<NewBytecodeHandlerCompilationJobTSAClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_new_bytecode_handler_compilation_job_tsa_closure);
        self.m().__policy = __policy::__create::<NewBytecodeHandlerCompilationJobTSAClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<NewBytecodeHandlerCompilationJobTSAClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<NewBytecodeHandlerCompilationJobTSAClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_130(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_208(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_zone(&self, __args: Ptr<Zone>) -> Ptr<CallDescriptor> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args.raw()))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> {
    pub unsafe fn __call_func_plain_refine_types_after_branch_closure(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__call_func_with_arg_3::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
            _,
            _,
            _,
            _,
        >(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_2(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__call_func_with_arg_3::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
            _,
            _,
            _,
            _,
        >(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_2(
        &self,
        __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_refine_types_after_branch_closure);
        self.m().__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
                >())
                .cast::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure(
        &self,
        __f: Ptr<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_2);
        self.m().__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                >())
                .cast::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_135(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_213(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    pub unsafe fn __call_func_plain_reduce_new_array_closure_2(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_double_array_min_max_closure_2(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_create_substring_closure(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_create_substring_closure_4(p0: *const __policy_storage) -> V<Word32> {
        Self::__call_func_4::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_reduce_string_locale_compare_intl_closure(
        p0: *const __policy_storage,
    ) -> V<Word32> {
        Self::__call_func_4::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_reduce_new_array_closure_2(
        &self,
        __f: Ptr<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_new_array_closure_2);
        self.m().__policy = __policy::__create::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceNewArrayClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceNewArrayClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                .cast::<ReduceNewArrayClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_double_array_min_max_closure_2(
        &self,
        __f: Ptr<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_double_array_min_max_closure_2);
        self.m().__policy = __policy::__create::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceDoubleArrayMinMaxClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceDoubleArrayMinMaxClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                .cast::<ReduceDoubleArrayMinMaxClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_2(
        &self,
        __f: Ptr<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_create_substring_closure);
        self.m().__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<MachineLoweringReducerCreateSubstringClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                .cast::<MachineLoweringReducerCreateSubstringClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_4(
        &self,
        __f: Ptr<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_create_substring_closure_4);
        self.m().__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<MachineLoweringReducerCreateSubstringClosure_2<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure_2<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                .cast::<MachineLoweringReducerCreateSubstringClosure_2<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_locale_compare_intl_closure_2(
        &self,
        __f: Ptr<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_string_locale_compare_intl_closure);
        self.m().__policy = __policy::__create::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ReduceStringLocaleCompareIntlClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceStringLocaleCompareIntlClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                .cast::<ReduceStringLocaleCompareIntlClosure<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_214(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<DebugInfo>)> {
    pub unsafe fn __call_func_plain_remove_all_coverage_infos_closure(
        p0: *const __policy_storage,
        p1: *mut Handle_2<DebugInfo>,
    ) {
        Self::__call_func_with_arg::<RemoveAllCoverageInfosClosure, _, _>(Ptr::new(p0), *p1)
    }

    pub unsafe fn __call_func_plain_clear_all_debugger_hints_closure(
        p0: *const __policy_storage,
        p1: *mut Handle_2<DebugInfo>,
    ) {
        Self::__call_func_with_arg::<ClearAllDebuggerHintsClosure, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_remove_all_coverage_infos_closure(&self, __f: Ptr<RemoveAllCoverageInfosClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_remove_all_coverage_infos_closure);
        self.m().__policy = __policy::__create::<RemoveAllCoverageInfosClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RemoveAllCoverageInfosClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<RemoveAllCoverageInfosClosure>()).cast::<RemoveAllCoverageInfosClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_all_debugger_hints_closure(&self, __f: Ptr<ClearAllDebuggerHintsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_clear_all_debugger_hints_closure);
        self.m().__policy = __policy::__create::<ClearAllDebuggerHintsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<ClearAllDebuggerHintsClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<ClearAllDebuggerHintsClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_255(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<NativeContext>)> {
    pub unsafe fn __call_func_plain_collect_temporary_native_context_tags_closure(
        p0: *const __policy_storage,
        p1: *mut Handle_2<NativeContext>,
    ) {
        Self::__call_func_with_arg_2::<CollectTemporaryNativeContextTagsClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_collect_temporary_native_context_tags_closure(
        &self,
        __f: Ptr<CollectTemporaryNativeContextTagsClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_collect_temporary_native_context_tags_closure);
        self.m().__policy = __policy::__create::<CollectTemporaryNativeContextTagsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CollectTemporaryNativeContextTagsClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CollectTemporaryNativeContextTagsClosure>())
                    .cast::<CollectTemporaryNativeContextTagsClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_155(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_256(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_106 {
    #[inline]
    pub unsafe fn __call_func_fn_heap(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<Heap>,
        __args_2: usize,
        __args_3: usize,
        __args_4: bool,
    ) {
        let func = __buf.__small.p().cast::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>();
        __invoke_r_void_2::<_, _, _, _, Option<unsafe fn(*mut Heap, usize, usize, bool)>, _>(
            *func, __args, __args_2, __args_3, __args_4,
        );
    }

    pub unsafe fn __call_func_plain_fn_heap(
        p0: *const __policy_storage,
        p1: *mut Heap,
        p2: usize,
        p3: usize,
        p4: bool,
    ) {
        Self::__call_func_fn_heap(Ptr::new(p0), Ptr::new(p1), p2, p3, p4)
    }

    #[inline]
    pub unsafe fn construct_from_fn_10(&self, __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_heap);
        self.m().__policy = __policy::__create::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>())
                    .cast::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_257(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_heap(&self, __args: Ptr<Heap>, __args_2: usize, __args_3: usize, __args_4: bool) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2, __args_3, __args_4);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> {
    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_6(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_2::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_2(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_3::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
            LabelDistance,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_2::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_4(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_2::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_5(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_2::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_3(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_with_2_args_3::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
            Ptr<Label>,
            _,
            LabelDistance,
        >(Ptr::new(p0), Ptr::new(p1), LabelDistance::from_raw(p2))
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_2(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_3);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure_2<
                    { Operation::StrictEqual as u8 },
                    { builtin::StrictEqual_SignedSmall_Baseline },
                    { builtin::StrictEqual_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure_2<
                        { Operation::StrictEqual as u8 },
                        { builtin::StrictEqual_SignedSmall_Baseline },
                        { builtin::StrictEqual_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure_2<
                    { Operation::StrictEqual as u8 },
                    { builtin::StrictEqual_SignedSmall_Baseline },
                    { builtin::StrictEqual_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_5(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::GreaterThan as u8 },
                    { builtin::GreaterThan_SignedSmall_Baseline },
                    { builtin::GreaterThan_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThan as u8 },
                        { builtin::GreaterThan_SignedSmall_Baseline },
                        { builtin::GreaterThan_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::GreaterThan as u8 },
                    { builtin::GreaterThan_SignedSmall_Baseline },
                    { builtin::GreaterThan_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_4(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_6);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::LessThanOrEqual as u8 },
                    { builtin::LessThanOrEqual_SignedSmall_Baseline },
                    { builtin::LessThanOrEqual_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::LessThanOrEqual as u8 },
                        { builtin::LessThanOrEqual_SignedSmall_Baseline },
                        { builtin::LessThanOrEqual_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::LessThanOrEqual as u8 },
                    { builtin::LessThanOrEqual_SignedSmall_Baseline },
                    { builtin::LessThanOrEqual_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_6(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_5);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::GreaterThanOrEqual as u8 },
                    { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                    { builtin::GreaterThanOrEqual_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThanOrEqual as u8 },
                        { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                        { builtin::GreaterThanOrEqual_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::GreaterThanOrEqual as u8 },
                    { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                    { builtin::GreaterThanOrEqual_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_3(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_4);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::LessThan as u8 },
                    { builtin::LessThan_SignedSmall_Baseline },
                    { builtin::LessThan_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::LessThan as u8 },
                        { builtin::LessThan_SignedSmall_Baseline },
                        { builtin::LessThan_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure<
                    { Operation::LessThan as u8 },
                    { builtin::LessThan_SignedSmall_Baseline },
                    { builtin::LessThan_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure(
        &self,
        __f: Ptr<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_2);
        self.m().__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TryEmitInlineSmiCompareClosure_2<
                    { Operation::Equal as u8 },
                    { builtin::Equal_SignedSmall_Baseline },
                    { builtin::Equal_Generic_Baseline },
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure_2<
                        { Operation::Equal as u8 },
                        { builtin::Equal_SignedSmall_Baseline },
                        { builtin::Equal_Generic_Baseline },
                    >,
                >())
                .cast::<TryEmitInlineSmiCompareClosure_2<
                    { Operation::Equal as u8 },
                    { builtin::Equal_SignedSmall_Baseline },
                    { builtin::Equal_Generic_Baseline },
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_260(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_label(&self, __args: Ptr<Label>, __args_2: LabelDistance) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2 as u32);
    }
}

impl
    __policy_func<
        unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject),
    >
{
    pub unsafe fn __call_func_plain_run_internal_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_heap_object(Ptr::new(p0), *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_clear_flushed_js_functions_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_with_3_args_2::<ClearFlushedJsFunctionsClosure, _, _, _>(Ptr::new(p0), *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_process_js_weak_refs_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_with_3_args_2::<ProcessJSWeakRefsClosure, _, _, _>(Ptr::new(p0), *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_process_weak_cells_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_with_3_args_2::<ProcessWeakCellsClosure, _, _, _>(Ptr::new(p0), *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_shared_function_info_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_heap_object(Ptr::new(p0), *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn construct_from_run_internal_closure(&self, __f: Ptr<RunInternalClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_internal_closure);
        self.m().__policy = __policy::__create::<RunInternalClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<RunInternalClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<RunInternalClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_flushed_js_functions_closure(&self, __f: Ptr<ClearFlushedJsFunctionsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_clear_flushed_js_functions_closure);
        self.m().__policy = __policy::__create::<ClearFlushedJsFunctionsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<ClearFlushedJsFunctionsClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<ClearFlushedJsFunctionsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_js_weak_refs_closure(&self, __f: Ptr<ProcessJSWeakRefsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_process_js_weak_refs_closure);
        self.m().__policy = __policy::__create::<ProcessJSWeakRefsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<ProcessJSWeakRefsClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<ProcessJSWeakRefsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_weak_cells_closure(&self, __f: Ptr<ProcessWeakCellsClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_process_weak_cells_closure);
        self.m().__policy = __policy::__create::<ProcessWeakCellsClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ProcessWeakCellsClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ProcessWeakCellsClosure>()).cast::<ProcessWeakCellsClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_shared_function_info_closure(&self, __f: Ptr<SharedFunctionInfoClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_shared_function_info_closure);
        self.m().__policy = __policy::__create::<SharedFunctionInfoClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<SharedFunctionInfoClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<SharedFunctionInfoClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_159(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_283(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_118 {
    pub unsafe fn __call_func_plain_get_private_members_closure(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut Handle_2<String>,
        p3: *mut Handle<Object>,
    ) {
        Self::__call_func_with_3_args_2::<GetPrivateMembersClosure, _, _, _>(
            Ptr::new(p0),
            VariableMode::from_raw(p1),
            *p2,
            *p3,
        )
    }

    pub unsafe fn __call_func_plain_get_private_members_closure_2(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut Handle_2<String>,
        p3: *mut Handle<Object>,
    ) {
        Self::__call_func_with_3_args_2::<GetPrivateMembersClosure_2, _, _, _>(
            Ptr::new(p0),
            VariableMode::from_raw(p1),
            *p2,
            *p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure(&self, __f: Ptr<GetPrivateMembersClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_private_members_closure);
        self.m().__policy = __policy::__create::<GetPrivateMembersClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetPrivateMembersClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembersClosure>()).cast::<GetPrivateMembersClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure_2(&self, __f: Ptr<GetPrivateMembersClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_get_private_members_closure_2);
        self.m().__policy = __policy::__create::<GetPrivateMembersClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<GetPrivateMembersClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembersClosure_2>()).cast::<GetPrivateMembersClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_285(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_variable_mode_string(
        &self,
        __args: VariableMode,
        __args_2: Ptr<Handle_2<String>>,
        __args_3: Ptr<Handle<Object>>,
    ) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8, __args_2.raw(), __args_3.raw());
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    pub unsafe fn __call_func_plain_js_call_reducer_assembler_closure(p0: *const __policy_storage, p1: *mut Node) {
        Self::__call_func_with_arg::<JSCallReducerAssemblerClosure, Ptr<Node>, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
        p0: *const __policy_storage,
        p1: *mut Node,
    ) {
        Self::__call_func_with_arg::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
            Ptr<Node>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
        p0: *const __policy_storage,
        p1: *mut Node,
    ) {
        Self::__call_func_with_arg::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
            Ptr<Node>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3(
        p0: *const __policy_storage,
        p1: *mut Node,
    ) {
        Self::__call_func_with_arg::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
            Ptr<Node>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4(
        p0: *const __policy_storage,
        p1: *mut Node,
    ) {
        Self::__call_func_with_arg::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
            Ptr<Node>,
            _,
        >(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_js_call_reducer_assembler_closure(&self, __f: Ptr<JSCallReducerAssemblerClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_js_call_reducer_assembler_closure);
        self.m().__policy = __policy::__create::<JSCallReducerAssemblerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<JSCallReducerAssemblerClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerClosure>()).cast::<JSCallReducerAssemblerClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
        &self,
        __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure);
        self.m().__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                >())
                .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
        &self,
        __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2);
        self.m().__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                >())
                .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3(
        &self,
        __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3);
        self.m().__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                >())
                .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4(
        &self,
        __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func =
            Some(Self::__call_func_plain_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4);
        self.m().__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
                >())
                .cast::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_161(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_288(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)> {
    pub unsafe fn __call_func_plain_escape_analysis_closure(
        p0: *const __policy_storage,
        p1: *mut Node,
        p2: *mut EffectGraphReducerReduction,
    ) {
        Self::__call_func_with_2_args_2::<EscapeAnalysisClosure, Ptr<Node>, Ptr<EffectGraphReducerReduction>>(
            Ptr::new(p0),
            Ptr::new(p1),
            Ptr::new(p2),
        )
    }

    #[inline]
    pub unsafe fn construct_from_escape_analysis_closure(&self, __f: Ptr<EscapeAnalysisClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_escape_analysis_closure);
        self.m().__policy = __policy::__create::<EscapeAnalysisClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<EscapeAnalysisClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<EscapeAnalysisClosure>()).cast::<EscapeAnalysisClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn new_move_113(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_289(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> {
    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_type(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_with_2_args_3::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
            _,
            Ptr<Type>,
            _,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_type_2(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_with_2_args_3::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
            _,
            Ptr<Type>,
            _,
        >(Ptr::new(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_4(
        &self,
        __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_type);
        self.m().__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf
                    .__small
                    .p()
                    .cast::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(
                    ),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
                >())
                .cast::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_3(
        &self,
        __f: Ptr<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_type_2);
        self.m().__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<TypeInferenceReducerRefineTypesAfterBranchClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                >>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                >())
                .cast::<TypeInferenceReducerRefineTypesAfterBranchClosure<
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                >>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_165(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_293(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn new_copy_150(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_110(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_244(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)> {
    #[inline]
    pub unsafe fn new_copy_153(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_111(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_249(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> {
    #[inline]
    pub unsafe fn new_copy_154(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_251(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_builtin(&self, __args: Builtin, __args_2: Ptr<Handle_2<Code>>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2.raw());
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn new_copy_160(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_287(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_120 {
    #[inline]
    pub unsafe fn new_copy_166(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_294(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    #[inline]
    pub unsafe fn new_move_107(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_232(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject) -> bool> {
    #[inline]
    pub unsafe fn destroy_21(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TopLevelLiveRange) -> bool> {
    #[inline]
    pub unsafe fn destroy_23(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_136(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_137(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_138(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_139(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_140(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_141(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_142(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_143(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_144(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_145(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut string_view)> {
    #[inline]
    pub unsafe fn destroy_146(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut u16string_view)> {
    #[inline]
    pub unsafe fn destroy_147(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_72 {
    #[inline]
    pub unsafe fn destroy_148(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_73 {
    #[inline]
    pub unsafe fn destroy_149(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> {
    #[inline]
    pub unsafe fn destroy_163(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> TaggedSmi> {
    #[inline]
    pub unsafe fn destroy_207(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> {
    #[inline]
    pub unsafe fn destroy_215(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut PromiseHandler)> {
    #[inline]
    pub unsafe fn destroy_259(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> {
    #[inline]
    pub unsafe fn destroy_269(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)> {
    #[inline]
    pub unsafe fn destroy_280(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, u8)> {
    #[inline]
    pub unsafe fn destroy_295(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_bytecode(&self, __args: Bytecode, __args_2: OperandScale) {
        rt::known(self.__func)(self.__buf.p().raw(), __args as u8, __args_2);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)> {
    #[inline]
    pub unsafe fn destroy_301(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)> {
    #[inline]
    pub unsafe fn destroy_302(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn destroy_306(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_usize(&self, __args: usize) -> Ptr<rt::c_void> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const CFunctionInfo, *mut Node) -> *mut Node> {
    #[inline]
    pub unsafe fn call_c_function_info(&self, __args: Ptr<CFunctionInfo>, __args_2: Ptr<Node>) -> Ptr<Node> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw()))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32, *mut GraphAssemblerLabel0) -> *mut Node> {
    #[inline]
    pub unsafe fn call_i32_graph_assembler_label(&self, __args: i32, __args_2: Ptr<GraphAssemblerLabel0>) -> Ptr<Node> {
        Ptr::new(rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2.raw()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, u8) -> bool>,
}

rt::keeps!(function = unsafe fn(*const __policy_storage, u8) -> bool, __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_2 {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, u8, u8)>,
}

rt::keeps!(function_2 = unsafe fn(*const __policy_storage, u8, OperandScale), __f.__buf, __func, __policy);

impl function_6 {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_117() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_copy_137(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_move_104(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self> {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.__f.assign_90(Ptr::null());
        self.p()
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl functional::function_2<*const i8> {
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *const i8) -> bool>::new_2() }
    }
}

impl function_8<*mut ostream, *const Graph, *mut OpIndex> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { __f: __policy_func_4::new_copy_5(other.__f.p()) } }
}

impl function_28 {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { __f: __policy_func_101::new_move_108(other.__f.p()) } }

    #[inline]
    pub unsafe fn assign(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        self.__f.assign_93(Ptr::null());
        self.p()
    }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    /// function invocation:
    #[inline]
    pub unsafe fn call(&self, __args: i32, mut __args_2: span<u8>, mut __args_3: span<u8>, mut __args_4: string_view) {
        self.__f.call_i32_u8(__args, __args_2.p(), __args_3.p(), __args_4.p());
    }
}

impl function {
    #[inline]
    pub unsafe fn construct(&self, __f: Option<unsafe fn(u8) -> bool>) { self.__f.construct_from_fn_4(__f); }

    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_22(); }

    #[inline]
    pub unsafe fn call(&self, __args: VariableMode) -> bool { self.__f.call_variable_mode(__args) }
}

impl function_9<*mut Heap, usize, usize, bool> {
    #[inline]
    pub unsafe fn construct(&self, __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>) {
        self.__f.construct_from_fn_10(__f);
    }
}

impl function_2 {
    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_295(); }

    #[inline]
    pub unsafe fn call(&self, __args: Bytecode, __args_2: OperandScale) { self.__f.call_bytecode(__args, __args_2); }
}

impl function_5<*mut string, *const __policy_storage, *const i8> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, __args: Ptr<i8>) { self.__f.call_str(ret, __args); }
}

impl functional::function_2<*mut Zone, *mut CallDescriptor> {
    #[inline]
    pub unsafe fn call_fn(&self, __args: Ptr<Zone>) -> Ptr<CallDescriptor> { self.__f.call_zone(__args) }
}

impl function_4<*const CFunctionInfo, *mut Node, *mut Node> {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<CFunctionInfo>, __args_2: Ptr<Node>) -> Ptr<Node> {
        self.__f.call_c_function_info(__args, __args_2)
    }
}

impl function_4<i32, *mut GraphAssemblerLabel0, *mut Node> {
    #[inline]
    pub unsafe fn call(&self, __args: i32, __args_2: Ptr<GraphAssemblerLabel0>) -> Ptr<Node> {
        self.__f.call_i32_graph_assembler_label(__args, __args_2)
    }
}

impl function_41 {
    #[inline]
    pub unsafe fn call_variable_mode(
        &self,
        __args: VariableMode,
        mut __args_2: Handle_2<String>,
        mut __args_3: Handle<Object>,
    ) {
        self.__f.call_variable_mode_string(__args, __args_2.p(), __args_3.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl function_4<*const i8, i32, *mut rt::c_void> {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<i8>, __args_2: CrashKeySize) -> Ptr<rt::c_void> {
        self.__f.call_str_crash_key_size(__args, __args_2)
    }
}

impl rt::Destroy for function {
    #[inline(always)]
    unsafe fn destroy(this: *mut function) { function::destroy(&*this) }
}

impl rt::Destroy for functional::function<*const __policy_storage, *const shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *const shared_ptr<NativeModule>>) {
        functional::function::<*const __policy_storage, *const shared_ptr<NativeModule>>::destroy(&*this)
    }
}

rt::derives!(functional::function<*const __policy_storage, *const shared_ptr<NativeModule>> as __maybe_derive_from_unary_function);

impl rt::Destroy for functional::function<*const __policy_storage, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, f64>) {
        functional::function::<*const __policy_storage, f64>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut VariantWasmModuleObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut VariantWasmModuleObject>) {
        functional::function::<*const __policy_storage, *mut VariantWasmModuleObject>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut CompiledWasmModule>) {
        functional::function::<*const __policy_storage, *mut CompiledWasmModule>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut ModuleCachingInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut ModuleCachingInterface>) {
        functional::function::<*const __policy_storage, *mut ModuleCachingInterface>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Handle_2<DebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Handle_2<DebugInfo>>) {
        functional::function::<*const __policy_storage, *mut Handle_2<DebugInfo>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Handle_2<NativeContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Handle_2<NativeContext>>) {
        functional::function::<*const __policy_storage, *mut Handle_2<NativeContext>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut PromiseHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut PromiseHandler>) {
        functional::function::<*const __policy_storage, *mut PromiseHandler>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut TNode<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut TNode<Object>>) {
        functional::function::<*const __policy_storage, *mut TNode<Object>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut TNode<Number>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut TNode<Number>>) {
        functional::function::<*const __policy_storage, *mut TNode<Number>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Tagged<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Tagged<Map>>) {
        functional::function::<*const __policy_storage, *mut Tagged<Map>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut CodeAssemblerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut CodeAssemblerState>) {
        functional::function::<*const __policy_storage, *mut CodeAssemblerState>::destroy(&*this)
    }
}

impl rt::Destroy for function_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_2) { function_2::destroy(&*this) }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut InspectedContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut InspectedContext>) {
        functional::function::<*const __policy_storage, *mut InspectedContext>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut V8InspectorSessionImpl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut V8InspectorSessionImpl>) {
        functional::function::<*const __policy_storage, *mut V8InspectorSessionImpl>::destroy(&*this)
    }
}

#[inline]
pub unsafe fn swap_i32(__x: Ptr<function_28>, __y: Ptr<function_28>) { __x.swap(__y); }

#[inline]
pub unsafe fn swap_fn(__x: Ptr<function_6>, __y: Ptr<function_6>) { __x.swap(__y); }

impl HashPtr<Ptr<TraceStateObserver>> {
    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl HashPtr<Ptr<NativeModule>> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl __hash_impl_2<Builtin> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl __hash_impl_2<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn call_bytecode(self, __v: regexp_bytecodes::Bytecode) -> usize {
        __hash_impl::<u8> { _empty: 0, _of: PhantomData }.call(__v as u8)
    }
}

impl __hash_impl<bool> {
    #[inline]
    pub unsafe fn call(self, __v: bool) -> usize { __v as usize }
}

impl __hash_impl<i32> {
    #[inline]
    pub unsafe fn call(self, __v: i32) -> usize { __v as usize }
}

impl __hash_impl<u8> {
    #[inline]
    pub unsafe fn call(self, __v: u8) -> usize { __v as usize }
}

impl __hash_impl<u32> {
    #[inline]
    pub unsafe fn call(self, __v: u32) -> usize { __v as usize }
}

impl __hash_impl<u16> {
    #[inline]
    pub unsafe fn call(self, __v: u16) -> usize { __v as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashBuiltin {
    pub _empty: u8,
}

impl HashBuiltin {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> {
        __hash_impl_2::<Builtin>::assign_move(self, __hash_impl_2::<Builtin> { _empty: 0, _of: PhantomData });
        self.p()
    }
}

rt::derives!(hash<i32> as __hash_impl<i32>);

rt::derives!(hash<u32> as __hash_impl<u32>);

rt::derives!(HashBuiltin as __hash_impl_2<Builtin>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_or {
    pub _empty: u8,
}

impl bit_or {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> usize { __x | __y }
}

impl equal_to<bool> {
    #[inline]
    pub unsafe fn call_bool(self, __x: bool, __y: bool) -> bool { __x == __y }
}

impl equal_to<isize> {
    #[inline]
    pub unsafe fn call_isize(self, __x: isize, __y: isize) -> bool { __x == __y }
}

impl equal_to<ThreadId> {
    #[inline]
    pub unsafe fn call_thread_id(self, __x: ThreadId, __y: ThreadId) -> bool { __x.eq(__y) }
}

impl equal_to<BranchHint> {
    #[inline]
    pub unsafe fn call_branch_hint(self, __x: BranchHint, __y: BranchHint) -> bool { __x == __y }
}

impl equal_to<ConvertReceiverMode> {
    #[inline]
    pub unsafe fn call_convert_receiver_mode(self, __x: ConvertReceiverMode, __y: ConvertReceiverMode) -> bool {
        __x == __y
    }
}

impl equal_to<CreateArgumentsType> {
    #[inline]
    pub unsafe fn call_create_arguments_type(self, __x: CreateArgumentsType, __y: CreateArgumentsType) -> bool {
        __x == __y
    }
}

impl equal_to<ElementsKind> {
    #[inline]
    pub unsafe fn call_elements_kind(self, __x: ElementsKind, __y: ElementsKind) -> bool { __x == __y }
}

impl equal_to<Float64> {
    #[inline]
    pub unsafe fn call_float64(self, __x: Float64, __y: Float64) -> bool { __x.eq(__y) }
}

impl equal_to<MachineRepresentation> {
    #[inline]
    pub unsafe fn call_machine_representation(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool {
        __x == __y
    }
}

impl equal_to<MachineType> {
    #[inline]
    pub unsafe fn call_machine_type(self, __x: MachineType, __y: MachineType) -> bool { __x.eq(__y) }
}

impl equal_to<FunctionSig> {
    #[inline]
    pub unsafe fn call_function_sig(self, __x: Ptr<FunctionSig>, __y: Ptr<FunctionSig>) -> bool { (*__x).eq(__y) }
}

impl equal_to<SilenceNanMode> {
    #[inline]
    pub unsafe fn call_silence_nan_mode(self, __x: SilenceNanMode, __y: SilenceNanMode) -> bool { __x == __y }
}

impl equal_to<TaggedHeapObject> {
    #[inline]
    pub unsafe fn call_heap_object(self, __x: TaggedHeapObject, __y: TaggedHeapObject) -> bool { __x.base.eq(__y.base) }
}

impl equal_to<TaggedObject> {
    #[inline]
    pub unsafe fn call_object(self, __x: TaggedObject, __y: TaggedObject) -> bool { __x.eq(__y.base) }
}

impl equal_to<WasmCodePointer> {
    #[inline]
    pub unsafe fn call_wasm_code_pointer(self, __x: WasmCodePointer, __y: WasmCodePointer) -> bool { __x.eq(__y) }
}

impl equal_to<MoveKey> {
    #[inline]
    pub unsafe fn call_move_key(self, __x: Ptr<MoveKey>, __y: Ptr<MoveKey>) -> bool { (*__x).eq(__y) }
}

impl equal_to<BigIntOperationHint> {
    #[inline]
    pub unsafe fn call_bigint_operation_hint(self, __x: BigIntOperationHint, __y: BigIntOperationHint) -> bool {
        __x == __y
    }
}

impl equal_to<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call_call_forward_varargs_parameters(
        self,
        __x: CallForwardVarargsParameters,
        __y: CallForwardVarargsParameters,
    ) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<CallParameters> {
    #[inline]
    pub unsafe fn call_call_parameters(self, __x: Ptr<CallParameters>, __y: Ptr<CallParameters>) -> bool {
        (*__x).eq(__y)
    }
}

impl equal_to<CheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn call_check_for_minus_zero_mode(self, __x: CheckForMinusZeroMode, __y: CheckForMinusZeroMode) -> bool {
        __x == __y
    }
}

impl equal_to<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call_construct_forward_varargs_parameters(
        self,
        __x: ConstructForwardVarargsParameters,
        __y: ConstructForwardVarargsParameters,
    ) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn call_deoptimize_parameters(
        self,
        __x: Ptr<DeoptimizeParameters>,
        __y: Ptr<DeoptimizeParameters>,
    ) -> bool {
        eq_deoptimize_parameters(*__x, *__y)
    }
}

impl equal_to<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn call_load_trusted_pointer_parameters(
        self,
        __x: LoadTrustedPointerParameters,
        __y: LoadTrustedPointerParameters,
    ) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<NumberOperationHint> {
    #[inline]
    pub unsafe fn call_number_operation_hint(self, __x: NumberOperationHint, __y: NumberOperationHint) -> bool {
        __x == __y
    }
}

impl equal_to<ObjectStateInfo> {
    #[inline]
    pub unsafe fn call_object_state_info(self, __x: ObjectStateInfo, __y: ObjectStateInfo) -> bool {
        eq_u32_i32(__x.base, __y.base)
    }
}

impl equal_to<RegionObservability> {
    #[inline]
    pub unsafe fn call_region_observability(self, __x: RegionObservability, __y: RegionObservability) -> bool {
        __x == __y
    }
}

impl equal_to<RpoNumber> {
    #[inline]
    pub unsafe fn call_rpo_number(self, __x: RpoNumber, __y: RpoNumber) -> bool { __x.eq(__y) }
}

impl equal_to<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn call_shared_function_info_ref(self, __x: SharedFunctionInfoRef, __y: SharedFunctionInfoRef) -> bool {
        eq_object_ref(__x.base.base, __y.base.base)
    }
}

impl equal_to<ShiftKind> {
    #[inline]
    pub unsafe fn call_shift_kind(self, __x: ShiftKind, __y: ShiftKind) -> bool { __x == __y }
}

impl equal_to<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn call_s128_immediate_parameter(
        self,
        __x: Ptr<S128ImmediateParameter>,
        __y: Ptr<S128ImmediateParameter>,
    ) -> bool {
        eq(__x, __y)
    }
}

impl equal_to<StackCheckKind> {
    #[inline]
    pub unsafe fn call_stack_check_kind(self, __x: StackCheckKind, __y: StackCheckKind) -> bool { __x == __y }
}

impl equal_to<StorePairRepresentation> {
    #[inline]
    pub unsafe fn call_store_pair_representation(
        self,
        __x: Ptr<StorePairRepresentation>,
        __y: Ptr<StorePairRepresentation>,
    ) -> bool {
        eq_store_representation(__x.cast(), __y.cast())
    }
}

impl equal_to<ToObjectMode> {
    #[inline]
    pub unsafe fn call_to_object_mode(self, __x: ToObjectMode, __y: ToObjectMode) -> bool { __x == __y }
}

impl equal_to<TruncateKind> {
    #[inline]
    pub unsafe fn call_truncate_kind(self, __x: TruncateKind, __y: TruncateKind) -> bool { __x == __y }
}

impl equal_to<turbofan_types::Type> {
    #[inline]
    pub unsafe fn call_type(self, __x: turbofan_types::Type, __y: turbofan_types::Type) -> bool { __x.eq(__y) }
}

impl equal_to<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn call_typed_object_state_info(self, __x: TypedObjectStateInfo, __y: TypedObjectStateInfo) -> bool {
        eq_u32_machine_type(__x.base, __y.base)
    }
}

impl equal_to<BlockIndex> {
    #[inline]
    pub unsafe fn call_block_index(self, __x: BlockIndex, __y: BlockIndex) -> bool { __x.eq(__y) }
}

impl equal_to<MemoryAddress> {
    #[inline]
    pub unsafe fn call_memory_address(self, __x: MemoryAddress, __y: MemoryAddress) -> bool { __x.eq(__y) }
}

impl equal_to<OpIndex> {
    #[inline]
    pub unsafe fn call_op_index(self, __x: OpIndex, __y: OpIndex) -> bool { __x.eq(__y) }
}

impl equal_to<WasmMemoryAddress> {
    #[inline]
    pub unsafe fn call_wasm_memory_address(self, __x: WasmMemoryAddress, __y: WasmMemoryAddress) -> bool { __x.eq(__y) }
}

impl equal_to<ObjectField> {
    #[inline]
    pub unsafe fn call_object_field(self, __x: ObjectField, __y: ObjectField) -> bool { __x.eq(__y) }
}

impl equal_to<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn call_bytecode(self, __x: regexp_bytecodes::Bytecode, __y: regexp_bytecodes::Bytecode) -> bool {
        __x == __y
    }
}

impl equal_to<ImportWrapperCacheKey> {
    #[inline]
    pub unsafe fn call_import_wrapper_cache_key(
        self,
        __x: Ptr<ImportWrapperCacheKey>,
        __y: Ptr<ImportWrapperCacheKey>,
    ) -> bool {
        (*__x).eq(__y)
    }
}

impl equal_to<StackEntryWrapperCacheKey> {
    #[inline]
    pub unsafe fn call_stack_entry_wrapper_cache_key(
        self,
        __x: StackEntryWrapperCacheKey,
        __y: StackEntryWrapperCacheKey,
    ) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<CanonicalGroup> {
    #[inline]
    pub unsafe fn call_canonical_group(self, __x: Ptr<CanonicalGroup>, __y: Ptr<CanonicalGroup>) -> bool {
        (*__x).eq(__y)
    }
}

impl equal_to<CanonicalSingletonGroup> {
    #[inline]
    pub unsafe fn call_canonical_singleton_group(
        self,
        __x: Ptr<CanonicalSingletonGroup>,
        __y: Ptr<CanonicalSingletonGroup>,
    ) -> bool {
        (*__x).eq(__y)
    }
}

impl equal_to<ValueType> {
    #[inline]
    pub unsafe fn call_value_type(self, __x: ValueType, __y: ValueType) -> bool { __x.eq(__y) }
}

impl equal_to<String16> {
    #[inline]
    pub unsafe fn call_string16(self, __x: Ptr<String16>, __y: Ptr<String16>) -> bool { (*__x).eq(__y) }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call_binary_operation_hint(self, __t: BinaryOperationHint, __u: BinaryOperationHint) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_compare_operation_hint(self, __t: CompareOperationHint, __u: CompareOperationHint) -> bool {
        __t == __u
    }
}

impl less<u16> {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> bool { __x < __y }
}

impl less<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x < __y }
}

impl less<string> {
    #[inline]
    pub unsafe fn call_string(self, __x: Ptr<string>, __y: Ptr<string>) -> bool {
        lt_strong_ordering_2(cmp(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<string_view> {
    #[inline]
    pub unsafe fn call(self, __x: string_view, __y: string_view) -> bool {
        lt_strong_ordering_2(crate::lib::string_view::cmp(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<tuple_3<Ptr<ValueNode>>> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<tuple_3<Ptr<ValueNode>>>, __y: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool {
        lt_strong_ordering_2(cmp_value_node(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<u32> {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> bool { __x < __y }
}

impl less<usize> {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> bool { __x < __y }
}

impl less<i32> {
    #[inline]
    pub unsafe fn call_builtin(self, __x: Builtin, __y: Builtin) -> bool { lt(__x, __y) }
}

impl less<ElementsKind> {
    #[inline]
    pub unsafe fn call(self, __x: ElementsKind, __y: ElementsKind) -> bool { (__x as i32) < __y as i32 }
}

impl less<OpIndex> {
    #[inline]
    pub unsafe fn call(self, __x: OpIndex, __y: OpIndex) -> bool { __x.lt(__y) }
}

impl less<PropertyKey> {
    #[inline]
    pub unsafe fn call(self, __x: PropertyKey, __y: PropertyKey) -> bool { __x.lt(__y) }
}

impl less<BigUnit> {
    #[inline]
    pub unsafe fn call(self, __x: BigUnit, __y: BigUnit) -> bool { __x.lt(__y) }
}

impl less<NonblockingPriorityUnit> {
    #[inline]
    pub unsafe fn call(self, __x: NonblockingPriorityUnit, __y: NonblockingPriorityUnit) -> bool { __x.lt(__y) }
}

impl less<NativeModuleCacheKey> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<NativeModuleCacheKey>, __y: Ptr<NativeModuleCacheKey>) -> bool { (*__x).lt(__y) }
}

impl less<String16> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<String16>, __y: Ptr<String16>) -> bool { (*__x).lt(__y) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_elements_kind(self, __t: ElementsKind, __u: ElementsKind) -> bool { (__t as i32) < __u as i32 }

    #[inline]
    pub unsafe fn call_accessor_pair(self, __t: Tagged<AccessorPair>, __u: Tagged<AccessorPair>) -> bool {
        __t.base.base.lt(__u.base.base)
    }

    #[inline]
    pub unsafe fn call_smi(self, __t: TaggedSmi, __u: TaggedSmi) -> bool { __t.lt(__u.base) }

    #[inline]
    pub unsafe fn call_move_key(self, __t: Ptr<MoveKey>, __u: Ptr<MoveKey>) -> bool { (*__t).lt(__u) }

    #[inline]
    pub unsafe fn call_heap_object_ref(self, __t: HeapObjectRef, __u: HeapObjectRef) -> bool {
        heap_refs::lt(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_map_ref(self, __t: MapRef, __u: MapRef) -> bool { heap_refs::lt(__t.base.base, __u.base.base) }

    #[inline]
    pub unsafe fn call_rpo_number(self, __t: RpoNumber, __u: RpoNumber) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_variable(self, __t: Variable, __u: Variable) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_op_index(self, __t: OpIndex, __u: OpIndex) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_property_key(self, __t: PropertyKey, __u: PropertyKey) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_native_module_cache_key(
        self,
        __t: Ptr<NativeModuleCacheKey>,
        __u: Ptr<NativeModuleCacheKey>,
    ) -> bool {
        (*__t).lt(__u)
    }

    #[inline]
    pub unsafe fn call_string16(self, __t: Ptr<String16>, __u: Ptr<String16>) -> bool { (*__t).lt(__u) }

    #[inline]
    pub unsafe fn call_u32(self, __t: u32, __u: u32) -> bool { __t < __u }
}

impl greater<i32> {
    #[inline]
    pub unsafe fn call(self, __x: i32, __y: i32) -> bool { __x > __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logical_not {
    pub _empty: u8,
}

impl logical_not {
    #[inline]
    pub unsafe fn call(self, __x: usize) -> bool { __x == 0 }
}

impl RangesLess {
    #[inline]
    pub unsafe fn call_isize(self, __t: isize, __u: isize) -> bool { __t < __u }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reference_wrapper {
    pub __f: Ptr<Provider>,
}

impl reference_wrapper {
    #[inline]
    pub unsafe fn new(__u: Ptr<Provider>) -> Self {
        let f = __u;
        Self { __f: f }
    }

    /// access
    #[inline]
    pub unsafe fn to_type_ref(self) -> Ptr<Provider> { self.__f }
}

#[inline]
pub unsafe fn ref_(__t: Ptr<Provider>) -> reference_wrapper { reference_wrapper::new(__t) }

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/functional.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
