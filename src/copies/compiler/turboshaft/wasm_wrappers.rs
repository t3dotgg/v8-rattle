// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{TagRange, is64};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStorageBaseWasmInlinedFunctionData, optional};
use crate::lib::tuple::{TupleHeapObjectV, TupleObjectV, tuple, tuple_5};
use crate::lib::utility::{PairWord32ExposedTrustedObject, PairWord64Word64, pair};
use crate::opaque::{CanThrowTag, JSDispatchHandleAliasTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::bit_field::{
    BitFieldBool1U32, BitFieldBool2U32, BitFieldBool3U32, BitFieldBool5U32, BitFieldBool6U32,
};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::functional::function_ref::FunctionRef_10;
use crate::src::base::logging::{check_3, check_eq_4, cmp_ge_impl_i32_usize, unimplemented, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of, vector_of_2, vector_of_array_ref};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CallTrampolineDescriptor, FirstInvalidRegisterHelper, FirstInvalidRegisterHelper_2,
    IterableToFixedArrayForWasmDescriptor, StaticCallInterfaceDescriptor, WasmFXReturnDescriptor,
    WasmFloat32ToNumberDescriptor, WasmFloat64ToTaggedDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0MachineType, FixedSizeSignature1MachineType,
    FixedSizeSignature2MachineType1, Signature,
};
use crate::src::common::globals::{
    BranchHint, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, DOUBLE_ALIGNMENT, PLACEHOLDER_DISPATCH_HANDLE_STATIC,
    STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES, SYSTEM_POINTER_SIZE, StubCallMode, TAGGED_SIZE,
    WEAK_HEAP_OBJECT_MASK, js_parameter_count,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface, AssemblerWasmInJSInliningReducer,
    CatchScopeImpl, ConditionWithHint, ControlFlowHelperIfState,
    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer, GraphEmitterWasmInJSInliningReducer, Label,
    LabelBase, LabelBaseLikelyness, LabelBase_2, Label_2, ReducerBase, ScopedVar,
    ScopedVarDataViewLoweringReducerFloat32, ScopedVarDataViewLoweringReducerFloat64,
    ScopedVarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
    ScopedVarDataViewLoweringReducerWord64FastApiCallLoweringReducer, ScopedVarGraphVisitor,
    ScopedVarSelectLoweringReducer, ScopedVarWasmInJSInliningReducerFloat32, ScopedVarWasmInJSInliningReducerFloat64,
    ScopedVarWasmInJSInliningReducerWord32, Var, VarDataViewLoweringReducerFloat32, VarDataViewLoweringReducerFloat64,
    VarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
    VarDataViewLoweringReducerWord64FastApiCallLoweringReducer, VarGraphVisitor, VarSelectLoweringReducer,
    VarWasmInJSInliningReducerFloat32, VarWasmInJSInliningReducerFloat64, VarWasmInJSInliningReducerWord32,
};
use crate::src::compiler::turboshaft::define_assembler_macros::{goto_if_not, goto_if_not_4};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, EagerFrameState, FloatWithBits,
    LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, TupleWord32Any, TupleWord32Word32, UntaggedUnion,
    UntaggedUnionWord64, V, VNumber, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects,
    SupportedOperations, TSCallDescriptor,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmBodyInliningResult, WasmInlinedFunctionData, WasmWrapperTSGraphBuilder, get_builtin_call_descriptor,
};
use crate::src::compiler::wasm_compiler_definitions::{WasmCallKind, get_wasm_call_descriptor};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u16;
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_8};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmInt32ToHeapNumberDescriptor, WasmInternalFunctionCreateExternalDescriptor,
    WasmRethrowExplicitContextDescriptor, WasmTaggedNonSmiToInt32Descriptor, WasmTaggedToFloat64Descriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_js_bound_function_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{UnionHeapNumberBigInt_2, UnionHeapObject, UnionJSFunctionJSBoundFunction};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::{
    TRUSTED_POINTER_NULL_TAG, WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG,
    WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG, WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::stacks::{
    StackMemory, get_buffer_size_and_alignment_for, iterate_wasm_fx_arg_buffer_canonical_value_type,
};
use crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, RefTypeKind, WASM_EXTERN_REF, WASM_SHARED_EXTERN_REF, generic_kind, numeric_kind,
};
use crate::src::wasm::wasm_constants::{
    CWasmEntryParameters, INT31_MAX_VALUE, INT31_MIN_VALUE, MINIMUM_SUPERTYPE_ARRAY_SIZE,
};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmFunctionData, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmNull, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_subtyping::is_subtype_of;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer> {
    #[inline]
    pub unsafe fn call_builtin_graph_visitor(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<WordWithBits<32>>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::call::<UntaggedUnion<Any, None_>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> { __begin: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn heap_number_to_float64(this: *mut Self, input: V<HeapNumber>) -> V<FloatWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_field::<FloatWithBits<64>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<Object>::from_v_heap_number(input),
            &AccessBuilder::for_heap_number_value(),
        )
    }

    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn canonicalize_heap_number(this: *mut Self, input: V<HeapNumber>, done: *mut Label<Object>) {
        rt::object!(
            not_i31 = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_heap_number_value(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                input,
            );
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::truncate_float64_to_int32_overflow_undefined_2(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVFloat64::from_v(float_value));
        let is_integral = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::float64_equal(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConstOrVFloat64::from_v(float_value),
            ConstOrVFloat64::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::change_int32_to_float64(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord32::from_v(int_value),
                ),
            ),
        );
        goto_if_not!(this, ConditionWithHint::new(is_integral, BranchHint::None), not_i31);
        // Check if value is -0.
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord32::from_v(int_value), ConstOrVWord32::new(0)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::int32_less_than(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                            >::float64_extract_high_word32(
                                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                ConstOrVFloat64::from_v(float_value),
                            )),
                            ConstOrVWord32::new(0),
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, rt::zeroed!(tuple_5));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                        Label<Object>,
                        *const tuple<V<Object>>,
                        tuple<V<Object>>,
                        tuple<V<Object>>,
                        LabelBase<false, Object>,
                    >(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        done,
                        &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::tag_smi(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(int_value),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // Check i31 range.
        goto_if_not!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::int32_less_than_or_equal(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord32::new(INT31_MIN_VALUE as u32),
                    ConstOrVWord32::from_v(int_value)
                ),
                BranchHint::None
            ),
            not_i31
        );
        goto_if_not!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::int32_less_than_or_equal(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord32::from_v(int_value),
                    ConstOrVWord32::new(INT31_MAX_VALUE as u32)
                ),
                BranchHint::None
            ),
            not_i31
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            done,
            &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::tag_smi(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConstOrVWord32::from_v(int_value),
            )),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            not_i31,
            SourceLocation::current_if_debug(),
        )
        .parts();
    }

    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn ensure_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut Label<Object>,
        fallback: *mut Label_2,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::truncate_word_ptr_to_word32(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<Object>::from_v_heap_object(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::uint32_less_than(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord32::from_v(lower32),
                    ConstOrVWord32::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_constant(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32,
                        ),
                    ),
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_page_flags(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            input,
        );
        let page_flags = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_bitwise_and(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConstOrVWord64::from_v(flags),
            ConstOrVWord64::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
        );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_equal(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord64::from_v(page_flags),
                    ConstOrVWord64::new(0),
                ),
                BranchHint::False,
            ),
            fallback,
            rt::zeroed!(tuple_5),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            done,
            &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(input),
        );
    }

    /// Checks that the object is shared or not according to `type`. If not, jumps
    /// to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn check_wasm_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut Label_2,
    ) {
        if (*V8_FLAGS.p()).wasm_shared.to_bool() {
            let flags = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_page_flags(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                input,
            );
            let page_flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_bitwise_and(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord64::from_v(flags),
                    ConstOrVWord64::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
                );
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord64::from_v(page_flags),
                            ConstOrVWord64::new(0),
                        ),
                        BranchHint::None,
                    ),
                    type_error,
                    rt::zeroed!(tuple_5),
                );
            } else {
                goto_if_not!(
                    this,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord64::from_v(page_flags),
                            ConstOrVWord64::new(0)
                        ),
                        BranchHint::None
                    ),
                    type_error
                );
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(AssemblerWasmInJSInliningReducer::data(WasmGraphBuilderBase::<
                AssemblerWasmInJSInliningReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )))
            .is_null()
            {}
        }
    }

    #[inline]
    pub unsafe fn unwrap_custom_map(this: *mut Self, wrapper: V<Object>) -> V<WasmCustomMap> {
        let custom_map = V::<WasmCustomMap>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            wrapper.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        custom_map
    }

    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array(
        this: *mut Self,
        mut input: V<Object>,
        type_: CanonicalValueType,
        done: *mut Label<Object>,
        type_error: *mut Label_2,
    ) {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor = (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::has_instance_type(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        input,
                        instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false)
                    ),
                    BranchHint::None
                ),
                type_error
            );
            input = V::<Object>::from_v_wasm_custom_map(Self::unwrap_custom_map(this, input));
        }
        let object_map = Self::load_map(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root::<
            WeakFixedArray,
            { RootIndex::WasmCanonicalRtts as u16 },
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
        );
        let cached_map = V::<Object>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
        >::load_field::<Any>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<Object>::from_v_weak_fixed_array(canonical_rtts),
            &AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::bitcast_word_ptr_to_tagged_map(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_ptr_bitwise_and(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, cached_map)), ConstOrVWord64::new(!WEAK_HEAP_OBJECT_MASK))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    V::<UnionHeapObject>::from_v_map(object_map),
                    V::<UnionHeapObject>::from_v_map(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u_2(input),
        );
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                type_error,
                rt::zeroed!(tuple_5),
            );
            return;
        }
        if !is_descriptor {
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_instance_type_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    object_map,
                );
            let expected_instance_type: InstanceType = match type_.base.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        ConstOrVWord32::from_v(instance_type),
                        ConstOrVWord32::new(expected_instance_type as u32)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let rtt_depth = TypeCanonicalizer::get_subtyping_depth_slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_wasm_type_info(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            object_map,
        );
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::untag_smi(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                V::<Smi>::from_op_index(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        type_info.base,
                        LoadOpKind::tagged_base().immutable(),
                        MemoryRepresentation::tagged_signed(),
                        offset_of!(WasmTypeInfo, supertypes_length) as i32,
                    ),
                ),
            );
            goto_if_not!(
                this,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::uint32_less_than(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        ConstOrVWord32::new(rtt_depth as u32),
                        ConstOrVWord32::from_v(supertypes_length)
                    ),
                    BranchHint::None
                ),
                type_error
            );
        }
        let maybe_match =
            V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                type_info.base,
                LoadOpKind::tagged_base().immutable(),
                MemoryRepresentation::tagged_pointer(),
                WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
            ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    V::<UnionHeapObject>::from_v_object(maybe_match),
                    V::<UnionHeapObject>::from_v_map(supertype_rtt),
                ),
                BranchHint::None,
            ),
            done,
            &tuple::<V<Object>>::from_u_2(input),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
            Label_2,
            tuple_5,
            tuple_5,
            tuple_5,
            LabelBase_2<false>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            type_error,
            rt::zeroed!(tuple_5),
        );
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<32>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(
            ScopedVarWasmInJSInliningReducerFloat32,
            result = ScopedVarWasmInJSInliningReducerFloat32::construct::<
                WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>,
                ConstOrVFloat32,
            >(this, ConstOrVFloat32::from_v(V::<FloatWithBits<32>>::invalid()))
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    VarWasmInJSInliningReducerFloat32::assign::<ConstOrVFloat32>(result as *mut VarWasmInJSInliningReducerFloat32, ConstOrVFloat32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::change_int32_to_float32(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::untag_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<Smi>::cast::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_heap_number_map_2(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            V::<Object>::from_v_map(map),
                        );
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        VarWasmInJSInliningReducerFloat32::assign::<ConstOrVFloat32>(
                            result as *mut VarWasmInJSInliningReducerFloat32,
                            ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                            >::truncate_float64_to_float32(
                                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                    this,
                                    V::<HeapNumber>::cast::<Object>(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(is_heap_number, BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    VarWasmInJSInliningReducerFloat32::assign::<ConstOrVFloat32>(
                                        result as *mut VarWasmInJSInliningReducerFloat32,
                                        ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                        >::truncate_float64_to_float32(
                                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                                >,
                                            ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                                this,
                                                V::<HeapNumber>::cast::<Object>(value),
                                            )),
                                        )),
                                    );
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    VarWasmInJSInliningReducerFloat32::assign::<ConstOrVFloat32>(
                                        result as *mut VarWasmInJSInliningReducerFloat32,
                                        ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                        >::truncate_float64_to_float32(
                                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                                >,
                                            ConstOrVFloat64::from_op_index(Self::call_builtin::<
                                                Object,
                                                Context,
                                                WasmTaggedToFloat64Descriptor,
                                            >(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                    OperatorProperty::NoProperties,
                                                ),
                                                value,
                                                context,
                                            )),
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarWasmInJSInliningReducerFloat32::to_float32_v(result as *const VarWasmInJSInliningReducerFloat32)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<64>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(
            ScopedVarWasmInJSInliningReducerFloat64,
            result = ScopedVarWasmInJSInliningReducerFloat64::construct::<
                WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>,
                ConstOrVFloat64,
            >(this, ConstOrVFloat64::from_v(V::<FloatWithBits<64>>::invalid()))
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, value), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VarWasmInJSInliningReducerFloat64::assign::<ConstOrVFloat64>(result as *mut VarWasmInJSInliningReducerFloat64, ConstOrVFloat64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::change_int32_to_float64(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::untag_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<Smi>::cast::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_heap_number_map_2(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            V::<Object>::from_v_map(map),
                        );
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        VarWasmInJSInliningReducerFloat64::assign::<ConstOrVFloat64>(
                            result as *mut VarWasmInJSInliningReducerFloat64,
                            ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                this,
                                V::<HeapNumber>::cast::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state =
                                rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(is_heap_number, BranchHint::True), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    VarWasmInJSInliningReducerFloat64::assign::<ConstOrVFloat64>(
                                        result as *mut VarWasmInJSInliningReducerFloat64,
                                        ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                            this,
                                            V::<HeapNumber>::cast::<Object>(value),
                                        )),
                                    );
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    VarWasmInJSInliningReducerFloat64::assign::<ConstOrVFloat64>(
                                        result as *mut VarWasmInJSInliningReducerFloat64,
                                        ConstOrVFloat64::from_op_index(Self::call_builtin::<
                                            Object,
                                            Context,
                                            WasmTaggedToFloat64Descriptor,
                                        >(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoProperties,
                                            ),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarWasmInJSInliningReducerFloat64::to_float64_v(result as *const VarWasmInJSInliningReducerFloat64)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<WordWithBits<32>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        if (*this).is_inlining_into_js {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::truncate_js_primitive_to_word32_or_deopt(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<UnionHeapNumberBigInt_2>::cast::<Object>(value), caller_frame_state.value(), ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(
            ScopedVarWasmInJSInliningReducerWord32,
            result = ScopedVarWasmInJSInliningReducerWord32::construct::<
                WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>,
                ConstOrVWord32,
            >(this, ConstOrVWord32::from_v(V::<WordWithBits<32>>::invalid()))
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, value), BranchHint::True), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VarWasmInJSInliningReducerWord32::assign::<ConstOrVWord32>(
                        result as *mut VarWasmInJSInliningReducerWord32,
                        ConstOrVWord32::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::untag_smi(
                                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                V::<Smi>::cast::<Object>(value),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    VarWasmInJSInliningReducerWord32::assign::<ConstOrVWord32>(
                        result as *mut VarWasmInJSInliningReducerWord32,
                        ConstOrVWord32::from_op_index(Self::call_builtin::<
                            Object,
                            Context,
                            WasmTaggedNonSmiToInt32Descriptor,
                        >(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarWasmInJSInliningReducerWord32::to_word32_v(result as *const VarWasmInJSInliningReducerWord32)
    }

    #[inline]
    pub unsafe fn build_change_bigint_to_int64(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OpIndex {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.base.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::object_is_bigint(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, input), caller_frame_state.value(), DeoptimizeReason::NotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if is64() {
            Self::get_target_for_builtin_call(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::get_target_for_builtin_call(this, builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::get_bigint_to_i64_call_descriptor(this, /* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            if caller_frame_state.base.base.valid() {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            },
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::call_lazy_frame_state::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<UntaggedUnionWord64>::from_op_index(target),
            OptionalV::<LazyFrameState>::new(),
            vector_of_array_ref::<OpIndex, 2>(&raw mut call_args).to_op_index_vector(),
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    /// Converts a JS value to the appropriate Wasm value.
    /// If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    /// - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    ///   HeapNumber, making the conversion trivially inlineable without calling
    ///   any builtin. (crbug.com/493307329)
    /// - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    ///   preventing ToBigInt from running user JS (valueOf). Once the guard
    ///   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    ///   for BigInt inputs, and the conversion is modular truncation).
    ///   (crbug.com/498709150)
    #[inline]
    pub unsafe fn from_js(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if WASM_EXTERN_REF.base.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((!matches!(type_.base.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.base.ref_type_kind(), RefTypeKind::Array))
                    || TypeCanonicalizer::has_descriptor(get_type_canonicalizer(), type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *(&raw mut t as *mut OpIndex) = input.base;
            *(&raw mut t as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::smi_constant(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex> { __begin: &raw mut t as *const OpIndex, __size: 2 };
            return OptionalOpIndex::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::wasm_call_runtime(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmJSToWasmObject,
                inputs,
                context,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
            ));
        }
        rt::object!(
            done = Label::<Object>::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            type_error = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_smi = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_heap_number = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            unwrap_custom_map = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            check_sharedness = Label::<HeapObject>::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, input), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, done, &tuple::<V<Object>>::from_u_2(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, done, &tuple::<V<Object>>::from_u_2(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, type_error, rt::zeroed!(tuple_5));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        V::<UnionHeapObject>::from_v_object(input),
                        V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        )),
                    ),
                    BranchHint::None,
                ),
                done,
                &tuple::<V<Object>>::from_u_2(if type_.base.use_wasm_null() {
                    V::<Object>::from_v_wasm_null(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                    >::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ))
                } else {
                    input
                }),
            );
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        V::<UnionHeapObject>::from_v_object(input),
                        V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        )),
                    ),
                    BranchHint::False,
                ),
                type_error,
                rt::zeroed!(tuple_5),
            );
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                type_error,
                rt::zeroed!(tuple_5),
            );
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label<HeapObject>,
                *const tuple<V<HeapObject>>,
                tuple<V<HeapObject>>,
                tuple<V<HeapObject>>,
                LabelBase<false, HeapObject>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                check_sharedness,
                &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)),
            );
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map(this, input);
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_instance_type_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    map,
                );
            if want_string {
                let is_str = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::uint32_less_than(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label<Object>,
                    *const tuple<V<Object>>,
                    tuple<V<Object>>,
                    tuple<V<Object>>,
                    LabelBase<false, Object>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(is_str, BranchHint::True),
                    done,
                    &tuple::<V<Object>>::from_u_2(input),
                );
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label<HeapObject>,
                    *const tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    LabelBase<false, HeapObject>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(instance_type),
                            ConstOrVWord32::new(instance_types::WASM_STRUCT_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    check_sharedness,
                    &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)),
                );
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label<HeapObject>,
                    *const tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    LabelBase<false, HeapObject>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(instance_type),
                            ConstOrVWord32::new(instance_types::WASM_ARRAY_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    check_sharedness,
                    &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)),
                );
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(instance_type),
                            ConstOrVWord32::new(instance_types::HEAP_NUMBER_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    process_heap_number,
                    rt::zeroed!(tuple_5),
                );
            }
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    ConditionWithHint::new(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            ConstOrVWord32::from_v(instance_type),
                            ConstOrVWord32::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32),
                        ),
                        BranchHint::None,
                    ),
                    unwrap_custom_map,
                    rt::zeroed!(tuple_5),
                );
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                    Label<HeapObject>,
                    *const tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    LabelBase<false, HeapObject>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    check_sharedness,
                    &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)),
                );
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    type_error,
                    rt::zeroed!(tuple_5),
                );
            }
        }
        let is_bound_698 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label_2,
                tuple<bool>,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                process_heap_number,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_698 {
            Self::canonicalize_heap_number(this, V::<HeapNumber>::cast::<Object>(input), done);
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                    Label<HeapObject>,
                    *const tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    tuple<V<HeapObject>>,
                    LabelBase<false, HeapObject>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    check_sharedness,
                    &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)),
                );
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                    Label_2,
                    tuple_5,
                    tuple_5,
                    tuple_5,
                    LabelBase_2<false>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    type_error,
                    rt::zeroed!(tuple_5),
                );
            }
        }
        let is_bound_707 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label_2,
                tuple<bool>,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                unwrap_custom_map,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label<HeapObject>,
                *const tuple<V<HeapObject>>,
                tuple<V<HeapObject>>,
                tuple<V<HeapObject>>,
                LabelBase<false, HeapObject>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                check_sharedness,
                &tuple::<V<HeapObject>>::from_u::<V<WasmCustomMap>, WasmCustomMap>(Self::unwrap_custom_map(
                    this, input,
                )),
            );
        }
        let (is_bound_711, heap_obj) =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label<HeapObject>,
                TupleHeapObjectV,
                LabelBase<false, HeapObject>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                check_sharedness,
                SourceLocation::current_if_debug(),
            )
            .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if (*V8_FLAGS.p()).wasm_shared.to_bool()
                    && *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                {
                    Self::ensure_object_sharedness(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                        Label<Object>,
                        *const tuple<V<Object>>,
                        tuple<V<Object>>,
                        tuple<V<Object>>,
                        LabelBase<false, Object>,
                    >(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        done,
                        &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(heap_obj),
                    );
                }
            } else {
                Self::check_wasm_object_sharedness(this, heap_obj, type_, type_error);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                    Label<Object>,
                    *const tuple<V<Object>>,
                    tuple<V<Object>>,
                    tuple<V<Object>>,
                    LabelBase<false, Object>,
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    done,
                    &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(heap_obj),
                );
            }
        }
        let is_bound_724 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label_2,
                tuple<bool>,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                runtime,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::smi_constant(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    Smi::from_int(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex> { __begin: &raw mut t_2 as *const OpIndex, __size: 2 };
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                done,
                &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                >::wasm_call_runtime(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    AssemblerWasmInJSInliningReducer::phase_zone(WasmGraphBuilderBase::<
                        AssemblerWasmInJSInliningReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    )),
                    FunctionId::WasmJSToWasmObject,
                    inputs,
                    context,
                    StrongAlias::<CanThrowTag, bool>::from_move(true),
                )),
            );
        }
        let is_bound_733 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label_2,
                tuple<bool>,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                type_error,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::wasm_call_runtime(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                context,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::unreachable(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            );
        }
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label<Object>,
                TupleObjectV,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        OptionalOpIndex::from_op_index(result.base)
    }

    #[inline]
    pub unsafe fn load_map(this: *mut Self, object: V<Object>) -> V<Map> {
        // TODO(thibaudm): Handle map packing.
        let map_word = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_map_field(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            object,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        map_word
    }

    #[inline]
    pub unsafe fn load_shared_function_info(this: *mut Self, js_function: V<Object>) -> V<SharedFunctionInfo> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_field::<SharedFunctionInfo>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            js_function,
            &AccessBuilder::for_js_function_shared_function_info(),
        )
    }

    pub unsafe fn build_change_int32_to_number(this: *mut Self, value: V<WordWithBits<32>>) -> VNumber {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::convert_int32_to_number(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                value,
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::int32_add_check_overflow(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            ConstOrVWord32::from_v(value),
            ConstOrVWord32::from_v(value),
        );
        let ovf = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::projection::<
            TupleWord32Word32,
            1,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            add,
        );
        rt::object!(
            ScopedVarGraphVisitor,
            result = ScopedVarGraphVisitor::construct::<
                WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>,
                VNumber,
            >(this, VNumber::from_op_index(OpIndex::invalid()))
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if_not(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(ovf, BranchHint::False), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    VarGraphVisitor::assign::<VNumber>(result as *mut VarGraphVisitor, VNumber::from_v_smi(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::bitcast_word32_to_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::projection::<TupleWord32Word32, 0>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, add))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    VarGraphVisitor::assign::<VNumber>(
                        result as *mut VarGraphVisitor,
                        VNumber::from_op_index(Self::call_builtin_graph_visitor(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarGraphVisitor::to_number_v(result as *const VarGraphVisitor)
    }

    pub unsafe fn build_to_js_function_ref(this: *mut Self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::load_internal_function_from_func_ref(
            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ret_,
            LoadOpKind::tagged_base().immutable(),
        );
        let maybe_external =
            V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                internal.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmInternalFunction, external) as i32,
            ));
        rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>, V<Object>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<UnionHeapObject>::from_v_object(maybe_external), V::<UnionHeapObject>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>))), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerWasmInJSInliningReducer>::assign::<V<Object>>(
                        result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                        V::<Object>::from_op_index(Self::call_builtin::<
                            WasmInternalFunction,
                            Context,
                            WasmInternalFunctionCreateExternalDescriptor,
                        >(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerWasmInJSInliningReducer>::assign::<V<Object>>(
                        result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, AssemblerWasmInJSInliningReducer>::to_object_v_2(
            result as *const Var<Object, AssemblerWasmInJSInliningReducer>,
        )
    }

    pub unsafe fn to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return V::<Object>::from_v_number(Self::build_change_int32_to_number(
                        this,
                        V::<WordWithBits<32>>::from_op_index(ret_),
                    ));
                }
                numeric_kind::I64 => {
                    return V::<Object>::from_v_bigint(
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_change_int64_to_bigint(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            V::<WordWithBits<64>>::from_op_index(ret_),
                            StubCallMode::CallBuiltinPointer,
                        ),
                    );
                }
                numeric_kind::F32 => {
                    return V::<Object>::from_op_index(Self::call_builtin_op_index::<WasmFloat32ToNumberDescriptor>(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::<Object>::from_op_index(Self::call_builtin_op_index::<WasmFloat64ToTaggedDescriptor>(
                        this,
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.base.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                rt::object!(ScopedVar<Object, AssemblerWasmInJSInliningReducer>, result = ScopedVar::<Object, AssemblerWasmInJSInliningReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerWasmInJSInliningReducer>, V<Object>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterWasmInJSInliningReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_end_if_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_if(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, V::<UnionHeapObject>::from_op_index(ret_), V::<UnionHeapObject>::from_v_wasm_null(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>))), BranchHint::None), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, AssemblerWasmInJSInliningReducer>::assign::<V<Object>>(
                                result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                                V::<Object>::from_v_null(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                                    ))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                )),
                            );
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind_else(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, AssemblerWasmInJSInliningReducer>::assign::<V<Object>>(
                                result as *mut Var<Object, AssemblerWasmInJSInliningReducer>,
                                Self::build_to_js_function_ref(this, V::<WasmFuncRef>::cast_op_index(ret_), context),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_finish_if_block_wasm_in_js_inlining_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return Var::<Object, AssemblerWasmInJSInliningReducer>::to_object_v_2(
                    result as *const Var<Object, AssemblerWasmInJSInliningReducer>,
                );
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref(this, V::<WasmFuncRef>::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::from_v_null(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root::<
                    Null,
                    { RootIndex::NullValue as u16 },
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ),
            );
        }
        rt::object!(
            done = Label::<Object>::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label_2::construct_assembler(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.base.to_canonical_value_type())
            || (*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::is_smi(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        V::<Object>::from_op_index(ret_),
                    ),
                    BranchHint::None,
                ),
                done,
                &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_),
            );
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        V::<UnionHeapObject>::from_op_index(ret_),
                        V::<UnionHeapObject>::from_v_wasm_null(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(
                            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            ))
                            .base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        )),
                    ),
                    BranchHint::None,
                ),
                done,
                &tuple::<V<Object>>::from_u::<V<Null>, Null>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                )),
            );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_instance_type_field(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_map_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    V::<Object>::from_op_index(ret_),
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::uint32_less_than(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_constant_i32(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        instance_types::FIRST_NONSTRING_TYPE as i32,
                    ),
                ),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(is_string, BranchHint::None),
                runtime,
                rt::zeroed!(tuple_5),
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), BranchHint::None), done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ret_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::tagged_equal(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                V::<UnionHeapObject>::from_v_heap_object(maybe_wrapper),
                V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto_if::<
                Label_2,
                tuple_5,
                tuple_5,
                tuple_5,
                LabelBase_2<false>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ConditionWithHint::new(no_wrapper, BranchHint::False),
                runtime,
                rt::zeroed!(tuple_5),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                done,
                &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
                Label<Object>,
                *const tuple<V<Object>>,
                tuple<V<Object>>,
                tuple<V<Object>>,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                done,
                &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
            Label_2,
            tuple<bool>,
            LabelBase_2<false>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            done,
            &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::wasm_call_runtime(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmWasmToJSObject,
                initializer_list::<OpIndex> { __begin: &[ret_] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::no_context_constant(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ),
                StrongAlias::<CanThrowTag, bool>::from_move(true),
            )),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::control_flow_helper_bind::<
                Label<Object>,
                TupleObjectV,
                LabelBase<false, Object>,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }

    pub unsafe fn build_call_wasm_from_wrapper(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V<WordWithBits<32>>,
        args: Vector<OpIndex>,
        returns: Vector<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        let needs_frame_state = frame_state.base.base.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from assemble_output_graph_check_exception, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                AssemblerWasmInJSInliningReducer::graph_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            StrongAlias::<CanThrowTag, bool>::from_move(true),
            lazy_deopt_on_throw,
            AssemblerWasmInJSInliningReducer::graph_zone(
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ),
            ),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::call_lazy_frame_state::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            V::<UntaggedUnionWord64>::from_v_word32_word_with_bits(callee),
            frame_state,
            vector_of_2::<Vector<OpIndex>, Vector<OpIndex>, *mut OpIndex, Vector<OpIndex>>(args).to_op_index_vector(),
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.index(0) = call;
        } else if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>)
            {
                let type_ = Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    i as usize,
                );
                *returns.index(i as usize) =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::projection_any(
                        &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                        ))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        V::<Any>::from_op_index(call),
                        i as u16,
                        WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::representation_for(
                            this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                            type_.base,
                        ),
                    )
                    .base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn convert_wasm_results_to_js(
        this: *mut Self,
        returns: Vector<OpIndex>,
        js_context: V<Context>,
    ) -> V<Object> {
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            V::<Object>::from_v_undefined(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_root::<
                    Undefined,
                    { RootIndex::UndefinedValue as u16 },
                >(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                ),
            )
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::to_js(
                this,
                *returns.index(0),
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
                    as i32;
            let size = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::smi_constant(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                Smi::from_int(return_count),
            );
            let jsval = V::<Object>::from_v_js_array(Self::build_call_allocate_js_array(
                this,
                VNumber::from_v_smi(size),
                V::<Object>::from_v_context(js_context),
            ));
            let fixed_array = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                jsval.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(JSObject, elements) as i32,
            ));
            for i in 0..return_count {
                let value = Self::to_js(
                    this,
                    *returns.index(i as usize),
                    Signature::<CanonicalValueType>::get_return(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::store_fixed_array_element_i32(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    fixed_array,
                    i,
                    value,
                    WriteBarrierKind::FullWriteBarrier,
                    false,
                );
            }
            jsval
        }
    }

    /// Overload for the inlined JS-to-Wasm wrapper.
    /// Returns the result of the Wasm function converted to a JS value.
    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerWasmInJSInliningReducer::bind(
            WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            ),
            AssemblerWasmInJSInliningReducer::new_block(WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            let _cmp = cmp_ge_impl_i32_usize(arguments.size(), wasm_param_count.wrapping_add(param_offset));
            rt::check!(_cmp, v8_fatal, c"arguments.size() >= wasm_param_count + param_offset");
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index(params, i as usize) = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::parameter_register_representation(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ));
            js_context = V::<Context>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::parameter_register_representation(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index(params, i as usize) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                >::parameter_register_representation(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    i + param_offset,
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                );
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::wasm_call_runtime(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                FunctionId::WasmThrowJSTypeError,
                initializer_list::<OpIndex>::new(),
                js_context,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::unreachable(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
            );
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info(this, V::<Object>::from_v_js_function(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >::load_trusted_pointer(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                V::<HeapObject>::from_v_shared_function_info(sfi),
                LoadOpKind::tagged_base().immutable(),
                TagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            ));
            internal = OptionalV::<WasmInternalFunction>::from_v(V::<WasmInternalFunction>::cast::<Object>(
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::load_protected_pointer_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                    V::<Object>::from_v_wasm_function_data(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let mut inlining_result = WasmBodyInliningResult::new();
        if OptionalStorageBaseWasmInlinedFunctionData::has_value_3(
            &raw const (*this).inlined_function_data.base.base.base.base.base,
        ) {
            check_3!((*V8_FLAGS.p()).wasm_in_js_inlining_body, c"v8_flags.wasm_in_js_inlining_body");
            *<SmallVector<OpIndex, 16>>::index(args, 0) =
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::wasm_instance_data(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                )
                .base;
            inlining_result = WasmInJSInliningReducer::try_inline_wasm_body(
                &raw mut (*WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                ))
                .base_reducer_stack as *mut WasmInJSInliningReducer,
                optional::<WasmInlinedFunctionData>::value_mut_2(&raw mut (*this).inlined_function_data),
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
                lazy_deopt_on_throw,
            );
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if AssemblerWasmInJSInliningReducer::generating_unreachable_operations(WasmGraphBuilderBase::<
                AssemblerWasmInJSInliningReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
            )) {
                return V::from_op_index(OpIndex::invalid());
            } else if inlining_result.result.base.base.valid() {
                *<SmallVector<OpIndex, 1>>::index(returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let PairWord32ExposedTrustedObject { first: target, second: implicit_arg } = if (*this).is_inlining_into_js
            {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg_direct_handle(this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::build_function_target_and_implicit_arg(
                    this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    internal.value(),
                )
            };
            *<SmallVector<OpIndex, 16>>::index(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerWasmInJSInliningReducer::phase_zone(
                    WasmGraphBuilderBase::<AssemblerWasmInJSInliningReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerWasmInJSInliningReducer>,
                    ),
                ),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v_object(Self::convert_wasm_results_to_js(
            this,
            vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
            js_context,
        ))
    }
}

impl WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
    #[inline]
    pub unsafe fn call_builtin_assembler(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: OpIndex,
        args_4: V<Smi>,
        args_5: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &IterableToFixedArrayForWasmDescriptor::new() as *const IterableToFixedArrayForWasmDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> {
                __begin: &[args, args_4.base, args_5.base] as *const [OpIndex; 3] as *const OpIndex,
                __size: 3,
            },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn call_builtin_select_lowering_reducer(
        this: *mut Self,
        name: Builtin,
        properties: Flags<OperatorProperty, u8>,
        args: V<WordWithBits<32>>,
    ) -> OpIndex {
        let call_descriptor = Linkage::get_stub_call_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            properties,
            StubCallMode::CallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if bitand_4::<OperatorProperty, u8>(properties, OperatorProperty::NoThrow).to_u8() != 0 {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            };
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::get_target_for_builtin_call(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
            UntaggedUnion<Any, None_>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<UntaggedUnionWord64>::from_v_word64_word_with_bits(call_target),
            initializer_list::<OpIndex> { __begin: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 },
            ts_call_descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn heap_number_to_float64(this: *mut Self, input: V<HeapNumber>) -> V<FloatWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<
            FloatWithBits<64>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_heap_number(input),
            &AccessBuilder::for_heap_number_value(),
        )
    }

    #[inline]
    pub unsafe fn canonicalize_heap_number(this: *mut Self, input: V<HeapNumber>, done: *mut Label<Object>) {
        rt::object!(
            not_i31 = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_heap_number_value(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            input,
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::truncate_float64_to_int32_overflow_undefined_2(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVFloat64::from_v(float_value),
        );
        let is_integral = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::float64_equal(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVFloat64::from_v(float_value),
            ConstOrVFloat64::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::change_int32_to_float64(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVWord32::from_v(int_value),
            )),
        );
        goto_if_not_4!(this, ConditionWithHint::new(is_integral, BranchHint::None), not_i31);
        // Check if value is -0.
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::word32_equal(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        ConstOrVWord32::from_v(int_value),
                                        ConstOrVWord32::new(0),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int32_less_than(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_extract_high_word32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVFloat64::from_v(float_value))), ConstOrVWord32::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(is_minus_zero, BranchHint::None), not_i31, rt::zeroed!(tuple_5));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tag_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(int_value))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // Check i31 range.
        goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int32_less_than_or_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::new(INT31_MIN_VALUE as u32), ConstOrVWord32::from_v(int_value)), BranchHint::None), not_i31);
        goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int32_less_than_or_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(int_value), ConstOrVWord32::new(INT31_MAX_VALUE as u32)), BranchHint::None), not_i31);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<Smi>, Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tag_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(int_value))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, not_i31, SourceLocation::current_if_debug()).parts();
    }

    #[inline]
    pub unsafe fn ensure_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut Label<Object>,
        fallback: *mut Label_2,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::truncate_word_ptr_to_word32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_heap_object(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::uint32_less_than(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(lower32), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, CONTIGUOUS_READ_ONLY_RESERVATION_SIZE as u32))), BranchHint::None), done, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(input));
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_page_flags(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, input);
        let page_flags = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::word_ptr_bitwise_and(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVWord64::from_v(flags),
            ConstOrVWord64::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
        );
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word_ptr_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord64::from_v(page_flags), ConstOrVWord64::new(0)), BranchHint::False), fallback, rt::zeroed!(tuple_5));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(input));
    }

    #[inline]
    pub unsafe fn check_wasm_object_sharedness(
        this: *mut Self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut Label_2,
    ) {
        if (*V8_FLAGS.p()).wasm_shared.to_bool() {
            let flags = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_page_flags(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                input,
            );
            let page_flags = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::word_ptr_bitwise_and(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVWord64::from_v(flags),
                ConstOrVWord64::new(MemoryChunk::IN_SHARED_HEAP.to_usize()),
            );
            if *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word_ptr_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord64::from_v(page_flags), ConstOrVWord64::new(0)), BranchHint::None), type_error, rt::zeroed!(tuple_5));
            } else {
                goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word_ptr_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord64::from_v(page_flags), ConstOrVWord64::new(0)), BranchHint::None), type_error);
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::data(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ),
            ))
            .is_null()
            {}
        }
    }

    #[inline]
    pub unsafe fn unwrap_custom_map(this: *mut Self, wrapper: V<Object>) -> V<WasmCustomMap> {
        let custom_map = V::<WasmCustomMap>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            wrapper.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmCustomMapWrapper, wrapped) as i32,
        ));
        custom_map
    }

    #[inline]
    pub unsafe fn build_check_indexed_struct_or_array(
        this: *mut Self,
        mut input: V<Object>,
        type_: CanonicalValueType,
        done: *mut Label<Object>,
        type_error: *mut Label_2,
    ) {
        let type_canonicalizer = get_type_canonicalizer();
        let is_descriptor = (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::has_instance_type(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, input, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), BranchHint::None), type_error);
            input = V::<Object>::from_v_wasm_custom_map(Self::unwrap_custom_map(this, input));
        }
        let object_map = Self::load_map(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_root::<WeakFixedArray, { RootIndex::WasmCanonicalRtts as u16 }>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
        );
        let cached_map = V::<Object>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_field::<Any>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_weak_fixed_array(canonical_rtts),
            &AccessBuilder::for_weak_fixed_array_slot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::bitcast_word_ptr_to_tagged_map(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVWord64::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::word_ptr_bitwise_and(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::bitcast_tagged_to_word_ptr(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    cached_map,
                )),
                ConstOrVWord64::new(!WEAK_HEAP_OBJECT_MASK),
            )),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_map(object_map), V::<UnionHeapObject>::from_v_map(supertype_rtt)), BranchHint::None), done, &tuple::<V<Object>>::from_u_2(input));
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
            return;
        }
        if !is_descriptor {
            let instance_type = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_instance_type_field(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                object_map,
            );
            let expected_instance_type: InstanceType = match type_.base.ref_type_kind() {
                RefTypeKind::Struct => instance_types::WASM_STRUCT_TYPE,
                RefTypeKind::Array => instance_types::WASM_ARRAY_TYPE,
                RefTypeKind::Cont | RefTypeKind::Function | RefTypeKind::Other => unreachable!(),
            };
            goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(expected_instance_type as u32)), BranchHint::None), type_error);
        }
        let rtt_depth = TypeCanonicalizer::get_subtyping_depth_slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_wasm_type_info(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            object_map,
        );
        if rtt_depth as u32 >= MINIMUM_SUPERTYPE_ARRAY_SIZE {
            let supertypes_length = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::untag_smi(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<Smi>::from_op_index(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    type_info.base,
                    LoadOpKind::tagged_base().immutable(),
                    MemoryRepresentation::tagged_signed(),
                    offset_of!(WasmTypeInfo, supertypes_length) as i32,
                )),
            );
            goto_if_not_4!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::uint32_less_than(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::new(rtt_depth as u32), ConstOrVWord32::from_v(supertypes_length)), BranchHint::None), type_error);
        }
        let maybe_match = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            type_info.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::tagged_pointer(),
            WasmTypeInfo::SUPERTYPES_OFFSET + TAGGED_SIZE * rtt_depth as i32,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_object(maybe_match), V::<UnionHeapObject>::from_v_map(supertype_rtt)), BranchHint::None), done, &tuple::<V<Object>>::from_u_2(input));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<32>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(
            ScopedVarDataViewLoweringReducerFloat32,
            result = ScopedVarDataViewLoweringReducerFloat32::construct::<
                WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ConstOrVFloat32,
            >(this, ConstOrVFloat32::from_v(V::<FloatWithBits<32>>::invalid()))
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::is_smi(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        value,
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `change_int32_to_float32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(build_change_tagged_to_float64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    VarDataViewLoweringReducerFloat32::assign::<ConstOrVFloat32>(
                        result as *mut VarDataViewLoweringReducerFloat32,
                        ConstOrVFloat32::from_v(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::change_int32_to_float32(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConstOrVWord32::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::untag_smi(
                                    &raw mut (*WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    ))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    V::<Smi>::cast::<Object>(value),
                                )),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::is_heap_number_map_2(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_map(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        VarDataViewLoweringReducerFloat32::assign::<ConstOrVFloat32>(
                            result as *mut VarDataViewLoweringReducerFloat32,
                            ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::truncate_float64_to_float32(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                    this,
                                    V::<HeapNumber>::cast::<Object>(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(
                                ControlFlowHelperIfState<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_end_if_data_view_lowering_reducer(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_bind_if(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    VarDataViewLoweringReducerFloat32::assign::<ConstOrVFloat32>(
                                        result as *mut VarDataViewLoweringReducerFloat32,
                                        ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >::truncate_float64_to_float32(
                                            &raw mut (*WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                    >,
                                                >,
                                            ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                                this,
                                                V::<HeapNumber>::cast::<Object>(value),
                                            )),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_bind_else(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    VarDataViewLoweringReducerFloat32::assign::<ConstOrVFloat32>(
                                        result as *mut VarDataViewLoweringReducerFloat32,
                                        ConstOrVFloat32::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >::truncate_float64_to_float32(
                                            &raw mut (*WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                    >,
                                                >,
                                            ConstOrVFloat64::from_op_index(Self::call_builtin_operator_property::<
                                                Object,
                                                Context,
                                                WasmTaggedToFloat64Descriptor,
                                            >(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                    OperatorProperty::NoProperties,
                                                ),
                                                value,
                                                context,
                                            )),
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_finish_if_block_data_view_lowering_reducer(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarDataViewLoweringReducerFloat32::to_float32_v(result as *const VarDataViewLoweringReducerFloat32)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_float64(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<64>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        rt::object!(
            ScopedVarDataViewLoweringReducerFloat64,
            result = ScopedVarDataViewLoweringReducerFloat64::construct::<
                WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ConstOrVFloat64,
            >(this, ConstOrVFloat64::from_v(V::<FloatWithBits<64>>::invalid()))
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::is_smi(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        value,
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    VarDataViewLoweringReducerFloat64::assign::<ConstOrVFloat64>(
                        result as *mut VarDataViewLoweringReducerFloat64,
                        ConstOrVFloat64::from_v(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::change_int32_to_float64(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConstOrVWord32::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::untag_smi(
                                    &raw mut (*WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    ))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    V::<Smi>::cast::<Object>(value),
                                )),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::load_map(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::is_heap_number_map_2(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_map(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, is_heap_number, caller_frame_state.value(), DeoptimizeReason::NotANumber, &FeedbackSource::new());
                        VarDataViewLoweringReducerFloat64::assign::<ConstOrVFloat64>(
                            result as *mut VarDataViewLoweringReducerFloat64,
                            ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                this,
                                V::<HeapNumber>::cast::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(
                                ControlFlowHelperIfState<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_end_if_data_view_lowering_reducer(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_bind_if(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        ConditionWithHint::new(is_heap_number, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    VarDataViewLoweringReducerFloat64::assign::<ConstOrVFloat64>(
                                        result as *mut VarDataViewLoweringReducerFloat64,
                                        ConstOrVFloat64::from_v(Self::heap_number_to_float64(
                                            this,
                                            V::<HeapNumber>::cast::<Object>(value),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_bind_else(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    VarDataViewLoweringReducerFloat64::assign::<ConstOrVFloat64>(
                                        result as *mut VarDataViewLoweringReducerFloat64,
                                        ConstOrVFloat64::from_op_index(Self::call_builtin_operator_property::<
                                            Object,
                                            Context,
                                            WasmTaggedToFloat64Descriptor,
                                        >(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                                                OperatorProperty::NoProperties,
                                            ),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::control_flow_helper_finish_if_block_data_view_lowering_reducer(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration += 1;
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarDataViewLoweringReducerFloat64::to_float64_v(result as *const VarDataViewLoweringReducerFloat64)
    }

    #[inline]
    pub unsafe fn build_change_tagged_to_int32(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<WordWithBits<32>> {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        if (*this).is_inlining_into_js {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::truncate_js_primitive_to_word32_or_deopt(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapNumberBigInt_2>::cast::<Object>(value), caller_frame_state.value(), ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::object!(
            ScopedVarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
            result = ScopedVarDataViewLoweringReducerWord32FastApiCallLoweringReducer::construct::<
                WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ConstOrVWord32,
            >(this, ConstOrVWord32::from_v(V::<WordWithBits<32>>::invalid()))
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::is_smi(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        value,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    VarDataViewLoweringReducerWord32FastApiCallLoweringReducer::assign::<ConstOrVWord32>(
                        result as *mut VarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
                        ConstOrVWord32::from_v(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::untag_smi(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                V::<Smi>::cast::<Object>(value),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    VarDataViewLoweringReducerWord32FastApiCallLoweringReducer::assign::<ConstOrVWord32>(
                        result as *mut VarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
                        ConstOrVWord32::from_op_index(Self::call_builtin_operator_property::<
                            Object,
                            Context,
                            WasmTaggedNonSmiToInt32Descriptor,
                        >(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarDataViewLoweringReducerWord32FastApiCallLoweringReducer::to_word32_v(
            result as *const VarDataViewLoweringReducerWord32FastApiCallLoweringReducer,
        )
    }

    #[inline]
    pub unsafe fn build_change_bigint_to_int64(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OpIndex {
        check_eq_4!(
            (*this).is_inlining_into_js,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ == caller_frame_state.valid()"
        );
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.base.base.valid() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::object_is_bigint(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, input), caller_frame_state.value(), DeoptimizeReason::NotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if is64() {
            Self::get_target_for_builtin_call(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::get_target_for_builtin_call(this, builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::get_bigint_to_i64_call_descriptor(this, /* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            if caller_frame_state.base.base.valid() {
                StrongAlias::<CanThrowTag, bool>::from_move(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::from_move(true)
            },
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(target), OptionalV::<LazyFrameState>::new(), vector_of_array_ref::<OpIndex, 2>(&raw mut call_args).to_op_index_vector(), ts_call_descriptor, OpEffects::new().can_call_anything()).base
    }

    #[inline]
    pub unsafe fn from_js(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_int32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::I64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::from_op_index(Self::build_change_bigint_to_int64(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::F32 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::F64 => {
                    return OptionalOpIndex::from_op_index(
                        Self::build_change_tagged_to_float64(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, can_inline_js_to_wasm_call() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If can_inline_js_to_wasm_call() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if WASM_EXTERN_REF.base.eq_canonical_value_type(type_) {
            return OptionalOpIndex::from_op_index(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::EXTERN => {
                    want_extern = true;
                }
                generic_kind::STRING => {
                    want_string = true;
                }
                generic_kind::STRUCT => {
                    want_struct = true;
                }
                generic_kind::ARRAY => {
                    want_array = true;
                }
                generic_kind::I31 => {
                    want_i31 = true;
                }
                generic_kind::EQ => {
                    want_eq = true;
                }
                generic_kind::ANY => {
                    want_any = true;
                }
                generic_kind::NO_EXTERN | generic_kind::NO_FUNC | generic_kind::NONE => {
                    want_none = true;
                }
                generic_kind::FUNC => {
                    want_func = true;
                }
                generic_kind::VOID
                | generic_kind::TOP
                | generic_kind::BOTTOM
                | generic_kind::EXTERN_STRING
                | generic_kind::EXN
                | generic_kind::NO_EXN
                | generic_kind::NO_CONT
                | generic_kind::CONT
                | generic_kind::WAITQUEUE
                | generic_kind::NO_WAITQUEUE
                | generic_kind::STRING_VIEW_WTF8
                | generic_kind::STRING_VIEW_WTF16
                | generic_kind::STRING_VIEW_ITER => {
                    // If this is reached, then is_js_compatible_signature() is too
                    // permissive.
                    unreachable!();
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::WasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((!matches!(type_.base.ref_type_kind(), RefTypeKind::Struct)
                    && !matches!(type_.base.ref_type_kind(), RefTypeKind::Array))
                    || TypeCanonicalizer::has_descriptor(get_type_canonicalizer(), type_.ref_index())))
        {
            let mut t = rt::room!([OpIndex; 2]);
            *(&raw mut t as *mut OpIndex) = input.base;
            *(&raw mut t as *mut OpIndex).add(1) = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::smi_constant(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex> { __begin: &raw mut t as *const OpIndex, __size: 2 };
            return OptionalOpIndex::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::wasm_call_runtime(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                FunctionId::WasmJSToWasmObject,
                inputs,
                context,
                StrongAlias::<CanThrowTag, bool>::from_move(true),
            ));
        }
        rt::object!(
            done = Label::<Object>::construct_assembler_2(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            type_error = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_smi = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            process_heap_number = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            unwrap_custom_map = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            check_sharedness = Label::<HeapObject>::construct_assembler_2(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::is_smi(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        input,
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u_2(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u_2(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_object(input), V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))), BranchHint::None), done, &tuple::<V<Object>>::from_u_2(if type_.base.use_wasm_null() { V::<Object>::from_v_wasm_null(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>)) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_object(input), V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))), BranchHint::False), type_error, rt::zeroed!(tuple_5));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, check_sharedness, &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)));
        } else if type_.base.has_index() {
            Self::build_check_indexed_struct_or_array(this, input, type_, done, type_error);
        } else {
            let map = Self::load_map(this, input);
            let instance_type = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_instance_type_field(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                map,
            );
            if want_string {
                let is_str = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::uint32_less_than(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    ConstOrVWord32::from_v(instance_type),
                    ConstOrVWord32::new(instance_types::FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(is_str, BranchHint::True), done, &tuple::<V<Object>>::from_u_2(input));
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::WASM_STRUCT_TYPE as u32)), BranchHint::None), check_sharedness, &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::WASM_ARRAY_TYPE as u32)), BranchHint::None), check_sharedness, &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::HEAP_NUMBER_TYPE as u32)), BranchHint::None), process_heap_number, rt::zeroed!(tuple_5));
            }
            if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), BranchHint::None), unwrap_custom_map, rt::zeroed!(tuple_5));
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, check_sharedness, &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
            }
        }
        let is_bound_698 = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            process_heap_number,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_698 {
            Self::canonicalize_heap_number(this, V::<HeapNumber>::cast::<Object>(input), done);
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, check_sharedness, &tuple::<V<HeapObject>>::from_u_2(V::<HeapObject>::cast::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, type_error, rt::zeroed!(tuple_5));
            }
        }
        let is_bound_707 = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            unwrap_custom_map,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, check_sharedness, &tuple::<V<HeapObject>>::from_u::<V<WasmCustomMap>, WasmCustomMap>(Self::unwrap_custom_map(this, input)));
        }
        let (is_bound_711, heap_obj) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<
            Label<HeapObject>,
            TupleHeapObjectV,
            LabelBase<false, HeapObject>,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            check_sharedness,
            SourceLocation::current_if_debug(),
        )
        .parts();
        if is_bound_711 {
            if want_any || want_extern {
                if (*V8_FLAGS.p()).wasm_shared.to_bool()
                    && *StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared())
                {
                    Self::ensure_object_sharedness(this, heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(heap_obj));
                }
            } else {
                Self::check_wasm_object_sharedness(this, heap_obj, type_, type_error);
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(heap_obj));
            }
        }
        let is_bound_724 = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            runtime,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_724 {
            let mut t_2 = rt::room!([OpIndex; 2]);
            *(&raw mut t_2 as *mut OpIndex) = input.base;
            *(&raw mut t_2 as *mut OpIndex).add(1) = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::smi_constant(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                Smi::from_int(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list::<OpIndex> { __begin: &raw mut t_2 as *const OpIndex, __size: 2 };
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmJSToWasmObject, inputs, context, StrongAlias::<CanThrowTag, bool>::from_move(true))));
        }
        let is_bound_733 = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            type_error,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmThrowJSTypeError, initializer_list::<OpIndex>::new(), context, StrongAlias::<CanThrowTag, bool>::from_move(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        OptionalOpIndex::from_op_index(result.base)
    }

    #[inline]
    pub unsafe fn load_map(this: *mut Self, object: V<Object>) -> V<Map> {
        // TODO(thibaudm): Handle map packing.
        let map_word = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_map_field(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, object, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        map_word
    }

    #[inline]
    pub unsafe fn add_argument_nodes(
        this: *mut Self,
        args: Vector<OpIndex>,
        mut pos: i32,
        wasm_params: *mut SmallVector<OpIndex, 16>,
        sig: *const CanonicalSig,
        context: V<Context>,
    ) -> i32 {
        // Convert wasm numbers to JS values.
        let mut i: usize = 0;
        while i < <SmallVector<OpIndex, 16>>::size(wasm_params) {
            *args.index(pos as usize) = Self::to_js(
                this,
                *<SmallVector<OpIndex, 16>>::index(wasm_params, i),
                Signature::<CanonicalValueType>::get_param(sig as *const Signature<CanonicalValueType>, i),
                context,
            )
            .base;
            pos = pos.wrapping_add(1);
            i += 1;
        }
        pos
    }

    #[inline]
    pub unsafe fn load_shared_function_info(this: *mut Self, js_function: V<Object>) -> V<SharedFunctionInfo> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<
            SharedFunctionInfo,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            js_function,
            &AccessBuilder::for_js_function_shared_function_info(),
        )
    }

    #[inline]
    pub unsafe fn build_receiver_node(
        this: *mut Self,
        callable_node: V<JSFunction>,
        callee_context: V<Context>,
        undefined_node: V<Undefined>,
    ) -> V<Object> {
        // Check function strict bit.
        let shared_function_info =
            Self::load_shared_function_info(this, V::<Object>::from_v_js_function(callable_node));
        let flags =
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                shared_function_info.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::int32(),
                offset_of!(SharedFunctionInfo, flags) as i32,
            );
        let strict_check = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::word32_bitwise_and(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVWord32::from_op_index(flags),
            ConstOrVWord32::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::word32_constant(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                BitFieldBool5U32::MASK_BOOL | BitFieldBool6U32::MASK_BOOL,
            )),
        )
        .base;
        // Load global receiver if sloppy else use undefined.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, strict_d = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new_op_index(strict_check, BranchHint::None),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(
                        strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        V::<Object>::from_v_undefined(undefined_node),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    let context_map = Self::load_map(this, V::<Object>::from_v_context(callee_context));
                    let callee_native_context = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<NativeContext>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_map(context_map), &AccessBuilder::for_map_native_context());
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(strict_d as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<Object>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_native_context(callee_native_context), &AccessBuilder::for_context_slot_known_pointer(ContextField::GLOBAL_PROXY_INDEX as usize)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2(
            strict_d as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn load_context_from_js_function(this: *mut Self, js_function: V<JSFunction>) -> V<Context> {
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<
            Context,
        >(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_js_function(js_function),
            &AccessBuilder::for_js_function_context(),
        )
    }

    #[inline]
    pub unsafe fn build_suspend(
        this: *mut Self,
        value: V<Object>,
        import_data: V<Object>,
        suspender: V<Object>,
        old_sp: *mut V<WordWithBits<64>>,
        old_limit: V<WordWithBits<64>>,
    ) -> V<Object> {
        // If value is a promise, suspend to the js-to-wasm prompt, and resume later
        // with the promise's resolved value.
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>>(this, value));
        rt::object!(
            ScopedVarDataViewLoweringReducerWord64FastApiCallLoweringReducer,
            old_sp_var = ScopedVarDataViewLoweringReducerWord64FastApiCallLoweringReducer::construct::<
                WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ConstOrVWord64,
            >(this, ConstOrVWord64::from_v(*old_sp))
        );
        let native_context =
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                import_data.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmImportData, native_context) as i32,
            );
        let promise_ctor = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_fixed_array_element(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<FixedArray>::from_op_index(native_context),
            ContextField::PROMISE_FUNCTION_INDEX as i32,
        )
        .base;
        let promise_resolve = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::PromiseResolve);
        let resolve_call_desc = get_builtin_call_descriptor(
            builtin::PromiseResolve,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, resolve_args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::<OpIndex> { __begin: &[promise_ctor, value.base, native_context] as *const [OpIndex; 3] as *const OpIndex, __size: 3 }, rt::zeroed!(allocator<OpIndex>)));
        let promise = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(promise_resolve), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(resolve_args).to_op_index_vector(), resolve_call_desc, OpEffects::new().can_call_anything()).base;
        let on_fulfilled = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            suspender.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmSuspenderObject, resume) as i32,
        ));
        let on_rejected = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            suspender.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmSuspenderObject, reject) as i32,
        ));
        let promise_then = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::PerformPromiseThen);
        let then_call_desc = get_builtin_call_descriptor(
            builtin::PerformPromiseThen,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let isolate = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::isolate_field(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            IsolateFieldId::IsolateAddress,
        ));
        let promise_hook_flags = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            isolate.base,
            LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()),
            MemoryRepresentation::uint32(),
            Isolate::promise_hook_flags_offset(),
        ));
        // LINT.IfChange(PromiseHookFlags)
        let hook_mask = BitFieldBool1U32::MASK_BOOL | BitFieldBool2U32::MASK_BOOL | BitFieldBool3U32::MASK_BOOL;
        // LINT.ThenChange(../../codegen/code-stub-assembler.cc:PromiseHookFlags)
        let needs_hook = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::word32_bitwise_and(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVWord32::from_v(promise_hook_flags),
            ConstOrVWord32::new(hook_mask),
        );
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, var_throwaway = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>>(this, V::<Object>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::undefined_constant_2(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))));
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(needs_hook, BranchHint::False),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(var_throwaway as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmSuspended, initializer_list::<OpIndex> { __begin: &[promise, suspender.base] as *const [OpIndex; 2] as *const OpIndex, __size: 2 }, V::<Context>::from_op_index(native_context), StrongAlias::<CanThrowTag, bool>::from_move(true))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(initializer_list::<OpIndex> { __begin: &[promise, on_fulfilled.base, on_rejected.base, Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_op_index(var_throwaway as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>), native_context] as *const [OpIndex; 5] as *const OpIndex, __size: 5 }, rt::zeroed!(allocator<OpIndex>)));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(promise_then), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), then_call_desc, OpEffects::new().can_call_anything());
        let suspend = Self::get_target_for_builtin_call(this, builtin::WasmSuspend).base;
        let suspend_call_descriptor = get_builtin_call_descriptor(
            builtin::WasmSuspend,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, *old_sp, old_limit);
        let resolved =
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<UntaggedUnionWord64>::from_op_index(suspend),
                initializer_list::<OpIndex> {
                    __begin: &[suspender.base] as *const [OpIndex; 1] as *const OpIndex,
                    __size: 1,
                },
                suspend_call_descriptor,
                OpEffects::new().can_call_anything(),
            );
        VarDataViewLoweringReducerWord64FastApiCallLoweringReducer::assign::<ConstOrVWord64>(old_sp_var as *mut VarDataViewLoweringReducerWord64FastApiCallLoweringReducer, ConstOrVWord64::from_v(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_to_the_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_limit)));
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(
            result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            resolved,
        );
        *old_sp = VarDataViewLoweringReducerWord64FastApiCallLoweringReducer::to_word64_v(
            old_sp_var as *const VarDataViewLoweringReducerWord64FastApiCallLoweringReducer,
        );
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2(
            result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    #[inline]
    pub unsafe fn build_multi_return_fixed_array_from_iterable(
        this: *mut Self,
        iterable: OpIndex,
        context: V<Context>,
    ) -> V<FixedArray> {
        let length = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::smi_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, Smi::from_intptr(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) as isize));
        V::from_op_index(Self::call_builtin_assembler(
            this,
            builtin::IterableToFixedArrayForWasm,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            iterable,
            length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn safe_store(
        this: *mut Self,
        offset: i32,
        type_: CanonicalValueType,
        base: OpIndex,
        mut value: OpIndex,
    ) {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.base.machine_representation());
        if rep.is_compressible_tagged() {
            // We are storing tagged value to off-heap location, so we need to store
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
            value = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(value)).base;
        }
        let store_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_store_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            base,
            value,
            store_kind,
            rep,
            WriteBarrierKind::NoWriteBarrier,
            offset,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
    }

    #[inline]
    pub unsafe fn build_load_call_target_from_exported_function_data(
        this: *mut Self,
        function_data: V<WasmFunctionData>,
    ) -> V<WordWithBits<64>> {
        // TODO(sroettger): this code should do a signature check, but it's only
        // used for CAPI.
        let internal = V::<WasmInternalFunction>::cast::<Object>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_protected_pointer_field(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_wasm_function_data(function_data),
            LoadOpKind::tagged_base().immutable(),
            offset_of!(WasmFunctionData, protected_internal) as i32,
        ));
        let code_pointer = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            internal.base,
            LoadOpKind::tagged_base().immutable(),
            MemoryRepresentation::uint32(),
            offset_of!(WasmInternalFunction, call_target) as i32,
        ));
        let entry_size_log2: usize = 4;
        V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_optional_op_index(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::external_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ExternalReference::wasm_code_pointer_table()), OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::change_uint32_to_uint_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, code_pointer).base), LoadOpKind::raw_aligned(), MemoryRepresentation::uint_ptr(), 0, entry_size_log2 as u8))
    }

    #[inline]
    pub unsafe fn safe_load(this: *mut Self, base: OpIndex, offset: i32, type_: CanonicalValueType) -> OpIndex {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::from_machine_representation(type_.base.machine_representation());
        if rep.is_compressible_tagged() {
            // We are loading tagged value from off-heap location, so we need to load
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::uint_ptr();
        }
        let load_kind: LoadOpKind = if alignment == 0 || SupportedOperations::is_unaligned_load_supported(rep) {
            LoadOpKind::raw_aligned()
        } else {
            LoadOpKind::raw_unaligned()
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            base,
            load_kind,
            rep,
            offset,
        )
    }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn abort_if_not(this: *mut Self, condition: V<WordWithBits<32>>, abort_reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_bool() {
            return;
        }
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(condition, BranchHint::None),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    let message_id = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::number_constant_f64::<()>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, abort_reason as i32 as f64);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::Abort, initializer_list::<OpIndex> { __begin: &[message_id.base] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::no_context_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>), StrongAlias::<CanThrowTag, bool>::from_move(true));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
    }

    pub unsafe fn build_change_int32_to_number(this: *mut Self, value: V<WordWithBits<32>>) -> VNumber {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::convert_int32_to_number(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int32_add_check_overflow(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(value), ConstOrVWord32::from_v(value));
        let ovf = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::projection::<TupleWord32Word32, 1>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, add);
        rt::object!(
            ScopedVarSelectLoweringReducer,
            result = ScopedVarSelectLoweringReducer::construct::<
                WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                VNumber,
            >(this, VNumber::from_op_index(OpIndex::invalid()))
        );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(ovf, BranchHint::False),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    VarSelectLoweringReducer::assign::<VNumber>(
                        result as *mut VarSelectLoweringReducer,
                        VNumber::from_v_smi(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::bitcast_word32_to_smi(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::projection::<TupleWord32Word32, 0>(
                                    &raw mut (*WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    ))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    add,
                                ),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    VarSelectLoweringReducer::assign::<VNumber>(
                        result as *mut VarSelectLoweringReducer,
                        VNumber::from_op_index(Self::call_builtin_select_lowering_reducer(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        VarSelectLoweringReducer::to_number_v(result as *const VarSelectLoweringReducer)
    }

    pub unsafe fn build_to_js_function_ref(this: *mut Self, ret_: V<WasmFuncRef>, context: V<Context>) -> V<Object> {
        let internal = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, ret_, LoadOpKind::tagged_base().immutable());
        let maybe_external = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            internal.base,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmInternalFunction, external) as i32,
        ));
        rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::tagged_equal(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        V::<UnionHeapObject>::from_v_object(maybe_external),
                                        V::<UnionHeapObject>::from_v_undefined(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >::load_root::<
                                            Undefined,
                                            { RootIndex::UndefinedValue as u16 },
                                        >(
                                            &raw mut (*WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                    >,
                                                >,
                                        )),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(
                        result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        V::<Object>::from_op_index(Self::call_builtin_operator_property::<
                            WasmInternalFunction,
                            Context,
                            WasmInternalFunctionCreateExternalDescriptor,
                        >(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<V<Object>>(
                        result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2(
            result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        )
    }

    pub unsafe fn to_js(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V<Context>) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::I32 => {
                    return V::<Object>::from_v_number(Self::build_change_int32_to_number(
                        this,
                        V::<WordWithBits<32>>::from_op_index(ret_),
                    ));
                }
                numeric_kind::I64 => {
                    return V::<Object>::from_v_bigint(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::build_change_int64_to_bigint(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        V::<WordWithBits<64>>::from_op_index(ret_),
                        StubCallMode::CallBuiltinPointer,
                    ));
                }
                numeric_kind::F32 => {
                    return V::<Object>::from_op_index(Self::call_builtin_op_index::<WasmFloat32ToNumberDescriptor>(
                        this,
                        builtin::WasmFloat32ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::F64 => {
                    return V::<Object>::from_op_index(Self::call_builtin_op_index::<WasmFloat64ToTaggedDescriptor>(
                        this,
                        builtin::WasmFloat64ToNumber,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                        ret_,
                    ));
                }
                numeric_kind::S128 | numeric_kind::I8 | numeric_kind::I16 | numeric_kind::F16 => {
                    unreachable!();
                }
                _ => {}
            }
        }
        if matches!(type_.base.ref_type_kind(), RefTypeKind::Function) {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                rt::object!(ScopedVar<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, result = ScopedVar::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::construct::<WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, V<Object>>(this, V::<Object>::from_op_index(OpIndex::invalid())));
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_end_if_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::tagged_equal(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        V::<UnionHeapObject>::from_op_index(ret_),
                                        V::<UnionHeapObject>::from_v_wasm_null(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >::load_root::<
                                            WasmNull,
                                            { RootIndex::WasmNull as u16 },
                                        >(
                                            &raw mut (*WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                    >,
                                                >,
                                        )),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
                                V<Object>,
                            >(
                                result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                                V::<Object>::from_v_null(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                                    &raw mut (*WasmGraphBuilderBase::<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >::asm(
                                        this as *mut WasmGraphBuilderBase<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >,
                                    ))
                                    .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                )),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_else(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::assign::<
                                V<Object>,
                            >(
                                result as *mut Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                                Self::build_to_js_function_ref(this, V::<WasmFuncRef>::cast_op_index(ret_), context),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_finish_if_block_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return Var::<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::to_object_v_2(
                    result as *const Var<Object, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                );
            } else {
                // Non-nullable funcref.
                return Self::build_to_js_function_ref(this, V::<WasmFuncRef>::cast_op_index(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::from_v_null(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
            ));
        }
        rt::object!(
            done = Label::<Object>::construct_assembler_2(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            runtime = Label_2::construct_assembler_4(
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
                ),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::ANY;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::EQ;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::I31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::STRUCT;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::EXTERN;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = is_subtype_of(type_, WASM_SHARED_EXTERN_REF.base.to_canonical_value_type())
            || (*StrongAlias::<SharedFlagTag, bool>::to_bool(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(get_type_canonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::is_smi(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(ret_)), BranchHint::None), done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_));
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_op_index(ret_), V::<UnionHeapObject>::from_v_wasm_null(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<WasmNull, { RootIndex::WasmNull as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))), BranchHint::None), done, &tuple::<V<Object>>::from_u::<V<Null>, Null>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>)));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_instance_type_field(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_map_field(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(ret_), StrongAlias::<SharedFlagTag, bool>::from_move(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::uint32_less_than(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVWord32::from_v(instance_type),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_constant_i32(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    instance_types::FIRST_NONSTRING_TYPE as i32,
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(is_string, BranchHint::None), runtime, rt::zeroed!(tuple_5));
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*V8_FLAGS.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if_not::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), BranchHint::None), done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ret_,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(WasmCustomMap, js_wrapper) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::tagged_equal(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<UnionHeapObject>::from_v_heap_object(maybe_wrapper),
                V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_root::<Null, { RootIndex::NullValue as u16 }>(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                )),
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(no_wrapper, BranchHint::False), runtime, rt::zeroed!(tuple_5));
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<V<HeapObject>, HeapObject>(maybe_wrapper));
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(ret_));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, runtime, SourceLocation::current_if_debug()).parts();
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<Object>>::from_u::<OpIndex, OpIndex>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmWasmToJSObject, initializer_list::<OpIndex> { __begin: &[ret_] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::no_context_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>), StrongAlias::<CanThrowTag, bool>::from_move(true))));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    pub unsafe fn build_call_wasm_from_wrapper(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V<WordWithBits<32>>,
        args: Vector<OpIndex>,
        returns: Vector<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        let needs_frame_state = frame_state.base.base.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from assemble_output_graph_check_exception, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                needs_frame_state,
            ),
            StrongAlias::<CanThrowTag, bool>::from_move(true),
            lazy_deopt_on_throw,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_v_word32_word_with_bits(callee), frame_state, vector_of_2::<Vector<OpIndex>, Vector<OpIndex>, *mut OpIndex, Vector<OpIndex>>(args).to_op_index_vector(), descriptor, OpEffects::new().can_call_anything()).base;
        if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.index(0) = call;
        } else if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>)
            {
                let type_ = Signature::<CanonicalValueType>::get_return(
                    sig as *const Signature<CanonicalValueType>,
                    i as usize,
                );
                *returns.index(i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::projection_any(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Any>::from_op_index(call), i as u16, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, type_.base)).base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn convert_wasm_results_to_js(
        this: *mut Self,
        returns: Vector<OpIndex>,
        js_context: V<Context>,
    ) -> V<Object> {
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            V::<Object>::from_v_undefined(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
            ))
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::to_js(
                this,
                *returns.index(0),
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
                    as i32;
            let size = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::smi_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, Smi::from_int(return_count));
            let jsval = V::<Object>::from_v_js_array(Self::build_call_allocate_js_array(
                this,
                VNumber::from_v_smi(size),
                V::<Object>::from_v_context(js_context),
            ));
            let fixed_array = V::<FixedArray>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                jsval.base,
                LoadOpKind::tagged_base(),
                MemoryRepresentation::tagged_pointer(),
                offset_of!(JSObject, elements) as i32,
            ));
            for i in 0..return_count {
                let value = Self::to_js(
                    this,
                    *returns.index(i as usize),
                    Signature::<CanonicalValueType>::get_return(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_fixed_array_element_i32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, fixed_array, i, value, WriteBarrierKind::FullWriteBarrier, false);
            }
            jsval
        }
    }

    pub unsafe fn build_js_to_wasm_wrapper_with_inlined_internal_function(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: ConstVector<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        check_eq_4!(
            (*this).is_inlining_into_js && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
            c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()"
        );
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let mut js_closure = V::<JSFunction>::from_op_index(OpIndex::invalid());
        rt::object!(SmallVector<OpIndex, 16>, params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_param_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
            let _cmp = cmp_ge_impl_i32_usize(arguments.size(), wasm_param_count.wrapping_add(param_offset));
            rt::check!(_cmp, v8_fatal, c"arguments.size() >= wasm_param_count + param_offset");
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index(params, i as usize) = *arguments.index((i + param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V::<JSFunction>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::parameter_register_representation(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                Linkage::JS_CALL_CLOSURE_PARAM_INDEX,
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ));
            js_context = V::<Context>::from_op_index(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::parameter_register_representation(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                Linkage::get_js_call_context_param_index(wasm_param_count.wrapping_add(1)),
                RegisterRepresentation::tagged(),
                std::ptr::null::<i8>(),
            ));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *<SmallVector<OpIndex, 16>>::index(params, i as usize) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::parameter_register_representation(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    i + param_offset,
                    RegisterRepresentation::tagged(),
                    std::ptr::null::<i8>(),
                );
            }
        }
        if !is_js_compatible_signature((*this).sig) {
            // Throw a type_error. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::WasmThrowJSTypeError, initializer_list::<OpIndex>::new(), js_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
            return V::from_op_index(OpIndex::invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js {
            let sfi = Self::load_shared_function_info(this, V::<Object>::from_v_js_function(js_closure));
            let function_data = V::<WasmFunctionData>::cast::<Object>(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_trusted_pointer(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<HeapObject>::from_v_shared_function_info(sfi),
                LoadOpKind::tagged_base().immutable(),
                TagRange::new(WASM_EXPORTED_FUNCTION_DATA_TRUSTED_POINTER_TAG),
                offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
            ));
            internal = OptionalV::<WasmInternalFunction>::from_v(
                V::<WasmInternalFunction>::cast::<Object>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_protected_pointer_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    V::<Object>::from_v_wasm_function_data(function_data),
                    LoadOpKind::tagged_base().immutable(),
                    offset_of!(WasmFunctionData, protected_internal) as i32,
                )),
            );
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(args_count as usize, rt::zeroed!(allocator<OpIndex>)));
        for i in 0..wasm_param_count {
            let arg = Self::from_js(
                this,
                V::<Object>::from_op_index(*<SmallVector<OpIndex, 16>>::index(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::get_param(
                    (*this).sig as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::from_op_index(OpIndex::invalid());
            }
            *<SmallVector<OpIndex, 16>>::index(args, (i + 1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::object!(SmallVector<OpIndex, 1>, returns = <SmallVector<OpIndex, 1>>::construct_with_size::<{ INLINE_SIZE_1 }>(Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>), rt::zeroed!(allocator<OpIndex>)));
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let PairWord32ExposedTrustedObject { first: target, second: implicit_arg } = if (*this).is_inlining_into_js
            {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg_direct_handle(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, DirectHandle::<WasmInternalFunction>::from_handle(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, internal.value())
            };
            *<SmallVector<OpIndex, 16>>::index(args, 0) = implicit_arg.base;
            Self::build_call_wasm_from_wrapper(
                this,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig,
                target,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::from_v_object(Self::convert_wasm_results_to_js(
            this,
            vector_of::<SmallVector<OpIndex, 1>, OpIndex>(returns),
            js_context,
        ))
    }

    /// Overload for the "regular" non-inlined compiled JS-to-Wasm wrapper.
    pub unsafe fn build_js_to_wasm_wrapper(this: *mut Self) {
        let result = Self::build_js_to_wasm_wrapper_with_inlined_internal_function(
            this,
            Handle::<WasmInternalFunction>::new(),
            V::<Context>::from_op_index(OpIndex::invalid()),
            ConstVector::<OpIndex>::new(),
            OptionalV::<LazyFrameState>::new(),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            OptionalV::<EagerFrameState>::from_index_op_index(OpIndex::invalid()),
        );
        if result.base.valid() {
            // Invalid signature.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                result.base,
            );
        }
    }

    pub unsafe fn build_wasm_to_js_wrapper(
        this: *mut Self,
        kind: ImportCallKind,
        expected_arity: i32,
        suspend: Suspend,
    ) {
        // Wasm-to-JS wrappers need to be isolate-independent (as of now).
        let wasm_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
                as i32;
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_count as usize, rt::zeroed!(allocator<OpIndex>)));
        let ref_ = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::parameter_register_representation(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0, RegisterRepresentation::tagged(), std::ptr::null::<i8>());
        for i in 0..wasm_count {
            let rep =
                WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    Signature::<CanonicalValueType>::get_param(
                        (*this).sig as *const Signature<CanonicalValueType>,
                        i as usize,
                    )
                    .base,
                );
            *<SmallVector<OpIndex, 16>>::index(wasm_params, i as usize) = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::parameter_register_representation(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                1 + i,
                rep,
                std::ptr::null::<i8>(),
            );
        }
        let native_context = V::<Context>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ref_,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmImportData, native_context) as i32,
        ));
        if matches!(kind, ImportCallKind::RuntimeTypeError) {
            // =======================================================================
            // === Runtime type_error =================================================
            // =======================================================================
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, (*this).base.zone, FunctionId::WasmThrowJSTypeError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
            return;
        }
        let PairWord64Word64 { first: mut old_sp, second: old_limit } = WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::build_switch_to_the_central_stack_if_needed(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        );
        let mut suspender = OpIndex::invalid();
        if matches!(suspend, Suspend::Suspend) {
            {
                suspender = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::isolate_field(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, IsolateFieldId::ActiveSuspender), LoadOpKind::raw_aligned(), MemoryRepresentation::any_uncompressed_tagged(), 0);
            }
            if (*V8_FLAGS.p()).stress_wasm_stack_switching.to_bool() {
                let for_stress_testing = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_object(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_tagged_field::<Object>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(suspender), offset_of!(WasmSuspenderObject, resume) as i32)), V::<UnionHeapObject>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>)));
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_end_if_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(for_stress_testing, BranchHint::None),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::unreachable(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_finish_if_block_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
            // If {old_sp} is null, it must be that we were on the central stack
            // before entering the wasm-to-js wrapper, which means that there are JS
            // frames in the current suspender. JS frames cannot be suspended, so
            // trap.
            let active_stack_has_js_frames = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::word_ptr_equal(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::int_ptr_constant(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    0,
                )),
                ConstOrVWord64::from_v(old_sp),
            )
            .base;
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    } else if iteration == 0 && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new_op_index(active_stack_has_js_frames, BranchHint::None),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
            if (*V8_FLAGS.p()).wasm_wasmfx.to_bool() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::isolate_field(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    IsolateFieldId::IsolateAddress,
                );
                let mut sig = rt::room!(FixedSizeSignature1MachineType);
                {
                    let mut t_2 = rt::room!(FixedSizeSignature0MachineType);
                    FixedSizeSignature0::<MachineType>::returns(&raw mut t_2, MachineType::Int32());
                    FixedSizeSignature0MachineType::params(&raw mut sig, &raw mut t_2, MachineType::Pointer());
                }
                let has_js_frames = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_c_initializer_list(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, &raw mut sig as *const Signature<MachineType>, ExternalReference::wasm_suspender_has_js_frames(), initializer_list::<OpIndex> { __begin: &[isolate] as *const [OpIndex; 1] as *const OpIndex, __size: 1 });
                {
                    let mut state = rt::room!(
                        ControlFlowHelperIfState<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >
                    );
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_end_if_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new_op_index(has_js_frames, BranchHint::None),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::unreachable(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_finish_if_block_data_view_lowering_reducer(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
            }
        }
        let pushed_count = expected_arity.max(wasm_count);
        // Check that the central stack has enough space for the outgoing parameters
        // when they exceed the deoptimization stack limit slack (otherwise the JS
        // callee's entry stack check is sufficient).
        if pushed_count.wrapping_add(1) as isize * SYSTEM_POINTER_SIZE as isize
            > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES as isize
        {
            let stack_limit = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::isolate_field(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, IsolateFieldId::RealJsLimit), LoadOpKind::not_load_eliminable(&mut LoadOpKind::raw_aligned()), MemoryRepresentation::uint_ptr(), 0));
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    } else if iteration == 0 && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::stack_pointer_greater_than(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        stack_limit,
                                        StackCheckKind::Wasm,
                                    ),
                                    BranchHint::True,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::wasm_call_runtime(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), FunctionId::ThrowStackOverflow, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::from_move(true));
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        let undefined_node = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
        );
        // 5 extra arguments: receiver, new target, arg count, dispatch handle and
        // context.
        let has_dispatch_handle: bool = if matches!(kind, ImportCallKind::UseCallBuiltin) { false } else { true };
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize, rt::zeroed!(allocator<OpIndex>)));
        let _cmp = cmp_lt_impl_lhs_u16(<SmallVector<OpIndex, 16>>::size(args), u16::MAX);
        rt::check!(
            _cmp,
            v8_fatal,
            c"args.size() < std::numeric_limits< decltype(compiler::turboshaft::Operation::input_count)>::max()"
        );
        // Position of the first wasm argument in the JS arguments.
        let mut pos: i32 = if matches!(kind, ImportCallKind::UseCallBuiltin) { 3 } else { 1 };
        {
            rt::temp!(t_2, SmallVector<OpIndex, 16>);
            pos = Self::add_argument_nodes(
                this,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args),
                pos,
                {
                    <SmallVector<OpIndex, 16>>::construct_copy::<{ INLINE_SIZE_16 }>(t_2.p(), wasm_params);
                    t_2.live()
                },
                (*this).sig,
                native_context,
            );
        }
        for _ in wasm_count..expected_arity {
            *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = undefined_node.base;
            pos = pos.wrapping_add(1);
        }
        let callable_node = V::<JSFunction>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ref_,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            offset_of!(WasmImportData, callable) as i32,
        ));
        let mut call: OpIndex = match kind {
            ImportCallKind::JSFunction => {
                let call_descriptor = Linkage::get_js_call_descriptor_u16(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    false,
                    pushed_count.wrapping_add(1),
                    js_parameter_count(expected_arity) as u16,
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    StrongAlias::<CanThrowTag, bool>::from_move(true),
                    StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                let callee_context = Self::load_context_from_js_function(this, callable_node);
                // Determine receiver at runtime.
                *<SmallVector<OpIndex, 16>>::index(args, 0) =
                    Self::build_receiver_node(this, callable_node, callee_context, undefined_node).base;
                *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = undefined_node.base;
                pos = pos.wrapping_add(1); // new target
                *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_constant_i32(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    js_parameter_count(wasm_count),
                )
                .base;
                pos = pos.wrapping_add(1); // argument count
                *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_constant(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(PLACEHOLDER_DISPATCH_HANDLE_STATIC.p()),
                )
                .base;
                pos = pos.wrapping_add(1);
                *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = callee_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_v_js_function(callable_node), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), ts_call_descriptor, OpEffects::new().can_call_anything()).base
            }
            ImportCallKind::UseCallBuiltin => {
                let target = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::get_builtin_pointer_target(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, builtin::Call_ReceiverIsAny);
                *<SmallVector<OpIndex, 16>>::index(args, 0) = callable_node.base;
                *<SmallVector<OpIndex, 16>>::index(args, 1) = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_constant_i32(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    js_parameter_count(wasm_count),
                )
                .base;
                *<SmallVector<OpIndex, 16>>::index(args, 2) = undefined_node.base;
                let call_descriptor = Linkage::get_stub_call_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    &CallTrampolineDescriptor::new().base.base,
                    wasm_count.wrapping_add(1),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    StubCallMode::CallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    StrongAlias::<CanThrowTag, bool>::from_move(true),
                    StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // type_error, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *<SmallVector<OpIndex, 16>>::index(args, pos as usize) = native_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(target), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), ts_call_descriptor, OpEffects::new().can_call_anything()).base
            }
            _ => unimplemented!(),
        };
        if matches!(suspend, Suspend::Suspend) {
            call = Self::build_suspend(
                this,
                V::<Object>::from_op_index(call),
                V::<Object>::from_op_index(ref_),
                V::<Object>::from_op_index(suspender),
                &raw mut old_sp,
                old_limit,
            )
            .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::object!(SmallVector<OpIndex, 8>, wasm_values = <SmallVector<OpIndex, 8>>::construct_3());
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) == 0 {
            val = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_constant_i32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0).base;
        } else if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            == 1
        {
            let from_js_val = Self::from_js(
                this,
                V::<Object>::from_op_index(call),
                native_context,
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                OptionalV::<EagerFrameState>::new(),
            );
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = Self::build_multi_return_fixed_array_from_iterable(this, call, native_context);
            <SmallVector<OpIndex, 8>>::resize_2(
                wasm_values,
                Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>),
            );
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>)
            {
                let from_js_val = Self::from_js(this, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_fixed_array_element(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, fixed_array, i as i32), native_context, Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i as usize), OptionalV::<EagerFrameState>::new());
                if !from_js_val.has_value() {
                    return;
                }
                *<SmallVector<OpIndex, 8>>::index(wasm_values, i as usize) = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        if Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>) <= 1 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                val,
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_word32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_constant_i32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0), vector_of::<SmallVector<OpIndex, 8>, OpIndex>(wasm_values).to_op_index_vector());
        }
    }

    pub unsafe fn build_wasm_stack_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let stack_metadata = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            0,
            RegisterRepresentation::word_ptr(),
            std::ptr::null::<i8>(),
        ));
        let mut arg_buffer = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            1,
            RegisterRepresentation::word_ptr(),
            std::ptr::null::<i8>(),
        ));
        let func_ref = V::<WasmFuncRef>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            stack_metadata.base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uncompressed_tagged_pointer(),
            StackMemory::func_ref_offset(),
        ));
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        Self::abort_if_not(this, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::has_instance_type(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_wasm_func_ref(func_ref), instance_types::WASM_FUNC_REF_TYPE, StrongAlias::<SharedFlagTag, bool>::from_move(false)), AbortReason::UnexpectedInstanceType);
        let PairWord32ExposedTrustedObject { first: target, second: instance } = WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_function_target_and_implicit_arg(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::load_internal_function_from_func_ref(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, func_ref, LoadOpKind::tagged_base().immutable()));
        let mut args = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            1usize.wrapping_add(Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            )),
        );
        *args.index(0) = instance.base;
        // Unpack continuation params.
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef_10::new::<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure>(
                &WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
                    this_: this,
                    args: &raw mut args,
                    arg_buffer: &raw mut arg_buffer,
                },
            ),
        );
        let mut returns = Zone::allocate_vector::<OpIndex>(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>),
        );
        Self::build_call_wasm_from_wrapper(
            this,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::phase_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            (*this).sig,
            target,
            args,
            returns,
            OptionalV::<LazyFrameState>::new(),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
        );
        let pair { first: size, second: alignment } = get_buffer_size_and_alignment_for::<CanonicalValueType>(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
        );
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::stack_slot(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            size,
            (2 * SYSTEM_POINTER_SIZE).max(alignment),
            false,
        )
        .base;
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>),
            FunctionRef_10::new::<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2>(
                &WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
                    this_: this,
                    result_buffer: &raw mut result_buffer,
                    returns: &raw mut returns,
                },
            ),
        );
        Self::call_builtin_op_index::<WasmFXReturnDescriptor>(
            this,
            builtin::WasmFXReturn,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            result_buffer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
        );
    }

    pub unsafe fn build_capi_call_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        rt::object!(SmallVector<OpIndex, 8>, incoming_params = <SmallVector<OpIndex, 8>>::construct_3());
        // Instance.
        <SmallVector<OpIndex, 8>>::push_back(incoming_params, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::parameter_register_representation(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0, RegisterRepresentation::tagged(), std::ptr::null::<i8>()));
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>)
            as i32
        {
            <SmallVector<OpIndex, 8>>::push_back(incoming_params, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::parameter_register_representation(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, i + 1, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i as usize).base), std::ptr::null::<i8>()));
            i += 1;
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::returns((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 { AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int_ptr_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0) } else { AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::stack_slot(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, stack_slot_bytes, DOUBLE_ALIGNMENT as i32, false) }).base;
        let mut offset: i32 = 0;
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) {
                let type_ =
                    Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i);
                // Start from the parameter with index 1 to drop the instance_node.
                Self::safe_store(
                    this,
                    offset,
                    type_,
                    values,
                    *<SmallVector<OpIndex, 8>>::index(incoming_params, i + 1),
                );
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
                i += 1;
            }
        }
        let function_node = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<Object>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_op_index(*<SmallVector<OpIndex, 8>>::index(incoming_params, 0)),
            offset_of!(WasmImportData, callable) as i32,
        );
        let shared = V::<HeapObject>::from_v_shared_function_info(Self::load_shared_function_info(this, function_node));
        let function_data = V::<WasmFunctionData>::cast::<Object>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_trusted_pointer(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            shared,
            LoadOpKind::tagged_base(),
            TagRange::new(WASM_CAPI_FUNCTION_DATA_TRUSTED_POINTER_TAG),
            offset_of!(SharedFunctionInfo, trusted_function_data) as i32,
        ));
        let host_data_foreign = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<Object>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_wasm_function_data(function_data),
            offset_of!(WasmCapiFunctionData, embedder_data) as i32,
        );
        let c_entry_fp = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::isolate_field(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            IsolateFieldId::CEntryFP,
        ));
        let fp_value = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::frame_pointer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>).base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            c_entry_fp.base,
            fp_value,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let call_target = Self::build_load_call_target_from_exported_function_data(this, function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature2MachineType1);
        {
            let mut t = rt::room!(FixedSizeSignature0MachineType);
            FixedSizeSignature0::<MachineType>::returns(&raw mut t, MachineType::Pointer());
            FixedSizeSignature0MachineType::params_4(
                &raw mut host_sig,
                &raw mut t,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value =
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::call_c_op_index(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                &raw mut host_sig as *const Signature<MachineType>,
                call_target.base,
                initializer_list::<OpIndex> {
                    __begin: &[host_data_foreign.base, values] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
            );
        {
            let mut state = rt::room!(
                ControlFlowHelperIfState<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>
            );
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if_not(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::word_ptr_equal(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        ConstOrVWord64::from_op_index(return_value),
                                        ConstOrVWord64::from_v(AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >::int_ptr_constant(
                                            &raw mut (*WasmGraphBuilderBase::<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >::asm(
                                                this as *mut WasmGraphBuilderBase<
                                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            ))
                                            .base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                    >,
                                                >,
                                            0,
                                        )),
                                    ),
                                    BranchHint::None,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                {
                    let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                    let call_descriptor = Linkage::get_stub_call_descriptor(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)), &raw const interface_descriptor.base.base, StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::get_stack_parameter_count::<5, FirstInvalidRegisterHelper<5, 1>, FirstInvalidRegisterHelper<5, 2>, 2, FirstInvalidRegisterHelper<5, 3>, 3, FirstInvalidRegisterHelper<5, 4>, 4, FirstInvalidRegisterHelper_2<5>, 5, (), 0, StaticCallInterfaceDescriptor<WasmRethrowExplicitContextDescriptor>, { WasmRethrowExplicitContextDescriptor::MAX_REGISTER_PARAMS }>(), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties), StubCallMode::CallBuiltinPointer);
                    let ts_call_descriptor = TSCallDescriptor::create(
                        call_descriptor,
                        StrongAlias::<CanThrowTag, bool>::from_move(true),
                        StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >::asm(
                            this as *mut WasmGraphBuilderBase<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >,
                        )),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let rethrow_call_target =
                        Self::get_target_for_builtin_call(this, builtin::WasmRethrowExplicitContext).base;
                    let context =
                        V::<Context>::from_op_index(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::load(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                *<SmallVector<OpIndex, 8>>::index(incoming_params, 0),
                                LoadOpKind::tagged_base(),
                                MemoryRepresentation::tagged_pointer(),
                                offset_of!(WasmImportData, native_context) as i32,
                            ),
                        );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(rethrow_call_target), initializer_list::<OpIndex> { __begin: &[return_value, context.base] as *const [OpIndex; 2] as *const OpIndex, __size: 2 }, ts_call_descriptor, OpEffects::new().can_call_anything());
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_constant_i32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0).base);
        } else {
            rt::object!(SmallVector<OpIndex, 8>, returns = <SmallVector<OpIndex, 8>>::construct_with_size::<{ INLINE_SIZE_8 }>(return_count, rt::zeroed!(allocator<OpIndex>)));
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = Self::safe_load(this, values, offset, type_);
                *<SmallVector<OpIndex, 8>>::index(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_word32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_constant_i32(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0), vector_of::<SmallVector<OpIndex, 8>, OpIndex>(returns).to_op_index_vector());
        }
    }

    pub unsafe fn build_c_wasm_entry_wrapper(this: *mut Self) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let code_entry = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            CWasmEntryParameters::CodeEntry as i32,
            RegisterRepresentation::word32(),
            std::ptr::null::<i8>(),
        ));
        let object_ref = V::<Object>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            CWasmEntryParameters::ObjectRef as i32,
            RegisterRepresentation::tagged(),
            std::ptr::null::<i8>(),
        ));
        let arg_buffer = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            CWasmEntryParameters::ArgumentsBuffer as i32,
            RegisterRepresentation::word_ptr(),
            std::ptr::null::<i8>(),
        ));
        let c_entry_fp = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            CWasmEntryParameters::CEntryFp as i32,
            RegisterRepresentation::word_ptr(),
            std::ptr::null::<i8>(),
        ));
        let fp_value = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::frame_pointer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            fp_value.base,
            c_entry_fp.base,
            LoadOpKind::raw_aligned(),
            MemoryRepresentation::uint_ptr(),
            WriteBarrierKind::NoWriteBarrier,
            TypedFrameConstants::FIRST_PUSHED_FRAME_VALUE_OFFSET,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig as *const Signature<CanonicalValueType>);
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator<OpIndex>))); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::cast::<Object>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_trusted_pointer(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<HeapObject>::cast::<Object>(object_ref),
            LoadOpKind::tagged_base().immutable(),
            TagRange::new(WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG),
            offset_of!(WasmInstanceObject, trusted_data) as i32,
        ));
        *<SmallVector<OpIndex, 16>>::index(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range = Signature::<CanonicalValueType>::parameters((*this).sig as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range.begin(), range.end()) {
            *<SmallVector<OpIndex, 16>>::index(args, pos) = Self::safe_load(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::create(
            get_wasm_call_descriptor::<CanonicalValueType>(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                )),
                (*this).sig as *const Signature<CanonicalValueType>,
                WasmCallKind::WasmIndirectFunction,
                false,
            ),
            StrongAlias::<CanThrowTag, bool>::from_move(true),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let catch_block =
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ));
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::new_data_view_lowering_reducer(WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>), catch_block));
            let frame_state = OptionalV::<LazyFrameState>::nullopt();
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_v_word32_word_with_bits(code_entry), frame_state, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(), descriptor, OpEffects::new().can_call_anything()).base
        };
        // Handle success: store the return value(s).
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig as *const Signature<CanonicalValueType>);
        if return_count == 1 {
            Self::safe_store(
                this,
                0,
                Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::get_return((*this).sig as *const Signature<CanonicalValueType>, i);
                let val = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::projection_any(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Any>::from_op_index(call), i as u16, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, type_.base)).base;
                Self::safe_store(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int_ptr_constant(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0).base);
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            catch_block,
        );
        let exception = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::catch_block_begin(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            exception.base,
        );
    }

    pub unsafe fn build_js_fast_api_call_wrapper(this: *mut Self, callable: DirectHandle<JSReceiver>) {
        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::bind(
            WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ),
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::new_block(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        let import_data = V::<WasmImportData>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::parameter_register_representation(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            0,
            RegisterRepresentation::tagged(),
            std::ptr::null::<i8>(),
        ));
        rt::object!(SmallVector<OpIndex, 16>, wasm_params = <SmallVector<OpIndex, 16>>::construct());
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig as *const Signature<CanonicalValueType>,
            ) {
                <SmallVector<OpIndex, 16>>::push_back(wasm_params, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::parameter_register_representation(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, (i + 1) as i32, WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::representation_for(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, Signature::<CanonicalValueType>::get_param((*this).sig as *const Signature<CanonicalValueType>, i).base), std::ptr::null::<i8>()));
                i += 1;
            }
        }
        let native_context = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<NativeContext>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_wasm_import_data(import_data),
            offset_of!(WasmImportData, native_context) as i32,
        );
        let context_address = V::<WordWithBits<64>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::isolate_field(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            IsolateFieldId::Context,
        ));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, context_address.base, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<HeapObject>::from_v_native_context(native_context)).base, MemoryRepresentation::uint_ptr(), 0);
        let callable_node = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<JSReceiver>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_wasm_import_data(import_data),
            offset_of!(WasmImportData, callable) as i32,
        );
        let target: Tagged<JSFunction>;
        let target_node: V<JSFunction>;
        let receiver_node: V<Object>;
        if is_js_bound_function_heap_object(callable.deref().base) {
            {
                target = cast::<
                    TaggedUnion<UnionJSFunctionJSBoundFunction>,
                    Tagged<JSFunction>,
                    JSFunction,
                    UnionJSFunctionJSBoundFunction,
                >(JSBoundFunction::bound_target_function(
                    cast::<DirectHandle<JSReceiver>, DirectHandle<JSBoundFunction>, JSBoundFunction, JSReceiver>(
                        callable,
                    )
                    .arrow()
                    .arrow()
                    .arrow(),
                ));
            }
            {
                target_node = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_tagged_field::<JSFunction>(
                    &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                        this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    V::<Object>::from_v_js_receiver(callable_node),
                    offset_of!(JSBoundFunction, bound_target_function) as i32,
                );
            }
            receiver_node = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_tagged_field::<Object>(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<Object>::from_v_js_receiver(callable_node),
                offset_of!(JSBoundFunction, bound_this) as i32,
            );
        } else {
            target = cast::<Tagged<JSReceiver>, Tagged<JSFunction>, JSFunction, JSReceiver>(callable.deref());
            target_node = V::<JSFunction>::cast::<JSReceiver>(callable_node);
            receiver_node = V::<Object>::from_v_undefined(AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
            ));
        }
        let shared = JSFunction::shared(target.arrow());
        let api_func_data = SharedFunctionInfo::api_func_data(shared.arrow());
        // !!! Warning !!! This relies on the preceding logic to validate that this
        // overload matches the expected signature, which is generally unsafe in the
        // sandbox attacker model.
        {
            rt::check!(
                (*V8_FLAGS.p()).wasm_unsafe_fast_api_wrapper.to_bool(),
                v8_fatal,
                c"v8_flags.wasm_unsafe_fast_api_wrapper"
            );
        }
        let c_function = FunctionTemplateInfo::get_c_function(api_func_data.arrow(), 0);
        let shared_function_info = Self::load_shared_function_info(this, V::<Object>::from_v_js_function(target_node));
        let function_template_info = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<FunctionTemplateInfo>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_shared_function_info(shared_function_info),
            offset_of!(SharedFunctionInfo, untrusted_function_data) as i32,
        );
        let api_data_argument = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_tagged_field::<Object>(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<Object>::from_v_function_template_info(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data) as i32,
        );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let PairWord64Word64 { first: old_sp, second: old_limit } = WasmGraphBuilderBase::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >::build_switch_to_the_central_stack_if_needed(
            this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        let mut i: u32 = 0;
        while i < (*c_function.signature).argument_count() {
            if i == 0 {
                <SmallVector<OpIndex, 16>>::push_back(args, receiver_node.base);
            } else {
                <SmallVector<OpIndex, 16>>::push_back(
                    args,
                    *<SmallVector<OpIndex, 16>>::index(wasm_params, (i - 1) as usize),
                );
            }
            i += 1;
        }
        let params = FastApiCallParameters::create(
            call_function,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(WasmGraphBuilderBase::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            )),
        );
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        rt::object!(SmallVector<RegisterRepresentation, 2>, out_reps = <SmallVector<RegisterRepresentation, 2>>::construct_2());
        <SmallVector<RegisterRepresentation, 2>>::push_back_2(out_reps, RegisterRepresentation::word32());
        let return_type = *CFunctionInfo::return_info(c_function.signature);
        <SmallVector<RegisterRepresentation, 2>>::push_back_2(
            out_reps,
            RegisterRepresentation::from_c_type_info(
                return_type,
                (*(*params).c_signature()).get_int64_representation(),
            ),
        );
        let fast_call_result = V::<TupleWord32Any>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::fast_api_call(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            V::<LazyFrameState>::from_op_index(OpIndex::invalid()),
            api_data_argument,
            V::<Context>::from_v_native_context(native_context),
            vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
            params,
            vector_of::<SmallVector<RegisterRepresentation, 2>, RegisterRepresentation>(out_reps)
                .to_register_representation_vector(),
        ));
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::DEBUG_CODE.to_bool() {
            let success = AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::projection::<TupleWord32Any, 0>(
                &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                    this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
                ))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                fast_call_result,
            );
            let failure = FastApiCallOp::FAILURE_VALUE;
            {
                let mut state = rt::room!(
                    ControlFlowHelperIfState<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >
                );
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_end_if_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    } else if iteration == 0 && {
                        bound =
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::control_flow_helper_bind_if(
                                &raw mut (*WasmGraphBuilderBase::<
                                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                >::asm(
                                    this as *mut WasmGraphBuilderBase<
                                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                ))
                                .base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::word32_equal(
                                        &raw mut (*WasmGraphBuilderBase::<
                                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                        >::asm(
                                            this as *mut WasmGraphBuilderBase<
                                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                                            >,
                                        ))
                                        .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        ConstOrVWord32::from_v(success),
                                        ConstOrVWord32::new(failure),
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
                    }
                    if bound != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_finish_if_block_data_view_lowering_reducer(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut state);
                    }
                    bound = false as i32;
                    iteration += 1;
                }
            }
        }
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::projection_tuple::<WordWithBits<32>, Any, Any, 1>(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, fast_call_result, *<SmallVector<RegisterRepresentation, 2>>::back(out_reps)).base;
        WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::build_switch_back_from_central_stack(this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>, old_sp, old_limit);
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::return_(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                this as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    pub this_: *mut WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
    pub args: *mut Vector<OpIndex>,
    pub arg_buffer: *mut V<WordWithBits<64>>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::get_param(
            (*(*this).this_).sig as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        *(*(*this).args).index(index.wrapping_add(1)) = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_off_heap_i32(
            &raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm(
                (*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
            ))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            (*(*this).arg_buffer).base,
            offset,
            rep,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    pub this_: *mut WasmWrapperTSGraphBuilder<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>,
    pub result_buffer: *mut OpIndex,
    pub returns: *mut Vector<OpIndex>,
}

impl WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::get_return(
            (*(*this).this_).sig as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::any_uncompressed_tagged()
        } else {
            MemoryRepresentation::from_machine_type(type_.base.machine_type())
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*WasmGraphBuilderBase::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>::asm((*this).this_ as *mut WasmGraphBuilderBase<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, *(*this).result_buffer, *(*(*this).returns).index(index), rep, offset);
    }
}
