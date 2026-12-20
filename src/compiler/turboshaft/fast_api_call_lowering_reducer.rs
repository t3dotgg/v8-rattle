// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-api-call-lowering-reducer.h

use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, CTypeInfoFlags, CTypeInfoType, FastApiCallbackOptions, FastOneByteString,
    Int64Representation, c_type_info_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::tuple::{
    TupleFloat64, TupleFloat64V, TupleHeapObjectV, TupleWord32, TupleWord32VBool, TupleWord64, TupleWord64VBool, tuple,
    tuple_5,
};
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::builtins::number_builtins_reducer::Asm;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::SignatureBuilderMachineSignature;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, StubCallMode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Construct, Destroy,
    EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, InputGraph, Label, LabelBase, LabelBaseFloat64,
    LabelBaseLikelyness, LabelBaseWord32NoLoop, LabelBaseWord64NoLoop, LabelBase_2, Label_2, PhaseZone, Projection,
    ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{BuiltinCallDescriptorDescriptor, WasmPropagateException};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{goto_if_not_2, goto_if_not_3};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, FloatWithBits, LazyFrameState, New, None_, OpIndex,
    OptionalV, Tuple, UntaggedUnion, UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects, Operation, TSCallDescriptor, TryChangeOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation, eq};
use crate::src::compiler::turboshaft::runtime_call_descriptors::PropagateException;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{
    IS_NOT_STRING_MASK, SEQ_ONE_BYTE_STRING_TAG, STRING_REPRESENTATION_AND_ENCODING_MASK,
};
use crate::src::objects::js_objects::JSExternalObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::RootIndex;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer<Next> {
    pub base: Next,
}

impl<T: Copy> FastApiCallLoweringReducer<VariableReducer<T>> {
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self)
    where
        T: Construct<(), (), (), (), (), ()>,
        U: PhaseZone + InputGraph,
    {
        VariableReducer::<T>::construct::<U, (), (), (), (), ()>(this as *mut VariableReducer<T>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        VariableReducer::<T>::destroy(this as *mut VariableReducer<T>);
    }
}

impl<T: Copy, U: Copy> Construct<U, (), (), (), (), ()> for FastApiCallLoweringReducer<VariableReducer<T>>
where
    T: Construct<(), (), (), (), (), ()>,
    U: PhaseZone + InputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { FastApiCallLoweringReducer::<VariableReducer<T>>::construct::<U>(this) }
}

impl<T: Copy> Destroy for FastApiCallLoweringReducer<VariableReducer<T>>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FastApiCallLoweringReducer::<VariableReducer<T>>::destroy(this) }
}

impl
    FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>
{
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerDataViewLoweringReducerFastApiCallLoweringReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerDataViewLoweringReducerFastApiCallLoweringReducer
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(
        this: *mut Self,
        frame_state: V<LazyFrameState>,
        data_argument: V<Object>,
        context: V<Context>,
        arguments: ConstVector<OpIndex>,
        parameters: *const FastApiCallParameters,
        out_reps: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::data(Self::asm(this)),
        );
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).argument_count() as i32;
        rt::object!(
            Label_2,
            handle_error = Label_2::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<WordWithBits<32>>,
            done = Label::<WordWithBits<32>>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let result =
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::new_variable(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                RegisterRepresentation::from_c_type_info(
                    *CFunctionInfo::return_info(c_signature),
                    (*c_signature).get_int64_representation(),
                )
                .base,
            );
        let callee = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL));
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            <SmallVector<OpIndex, 16>>::push_back(
                args,
                Self::adapt_fast_call_argument(this, *arguments.index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::generating_unreachable_operations(Self::asm(
            this,
        )) {
            let mut builder = SignatureBuilderMachineSignature::new(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
            );
            SignatureBuilderMachineSignature::add_return(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilderMachineSignature::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::stack_slot(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    size,
                    align,
                    false,
                )
                .base;
                // isolate
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, stack_slot, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ExternalReference::isolate_address()), MemoryRepresentation::uint_ptr(), offset_of!(FastApiCallbackOptions, isolate) as i32);
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::adapt_local_argument(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    data_argument,
                )
                .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, stack_slot, data_argument_to_pass, MemoryRepresentation::uint_ptr(), data_offset as i32);
                <SmallVector<OpIndex, 16>>::push_back(args, stack_slot);
                SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                    SignatureBuilderMachineSignature::get(&raw const builder),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                StrongAlias::<CanThrowTag, bool>::from_move(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::wrap_fast_call(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
            );
            rt::object!(
                Label_2,
                trigger_exception =
                    Label_2::construct::<
                        FastApiCallLoweringReducer<
                            VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let exception = V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::isolate_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, IsolateFieldId::Exception), LoadOpKind::raw_aligned(), MemoryRepresentation::any_uncompressed_tagged(), 0));
            goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_v_object(exception), V::<UnionHeapObject>::from_v_the_hole(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<TheHole, { RootIndex::TheHoleValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))), BranchHint::True), trigger_exception);
            let fast_call_result = Self::convert_return_value(this, c_signature, c_call_result);
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::set_variable::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                result,
                fast_call_result.base,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<ConstOrVWord32>::from_u_3::<u32>(FastApiCallOp::SUCCESS_VALUE));
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, trigger_exception, SourceLocation::current_if_debug()).parts();
            if frame_state.base.valid() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_runtime_lazy_frame_state_no_arguments::<Object, { PropagateException::FUNCTION as i32 }, PropagateException, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), context, &NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false));
            } else {
                let propagate_exception_builtin = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::smi_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    Smi::from_int(WasmPropagateException::FUNCTION),
                )
                .base;
                AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(propagate_exception_builtin), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), ConstVector::<OpIndex>::new(), BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create(StubCallMode::CallBuiltinPointer, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), false), WasmPropagateException::EFFECTS);
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>);
        }
        let is_bound_147 = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            handle_error,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .0;
        if is_bound_147 {
            VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::set_variable::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                result,
                Self::default_return_value(this, c_signature).base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<ConstOrVWord32>::from_u_3::<u32>(FastApiCallOp::FAILURE_VALUE));
        }
        let state = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::make_tuple_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, state.base, VariableReducer::<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>, result)).base
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label_2,
    ) -> OpIndex {
        let flags = arg_type.get_flags() as u8;
        if (flags as i32 & CTypeInfoFlags::EnforceRangeBit as i32) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::try_truncate_float64_to_int32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<FloatWithBits<64>>::from_op_index(argument),
                    );
                    Self::checked::<32>(this, result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::try_truncate_float64_to_uint32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<FloatWithBits<64>>::from_op_index(argument),
                    );
                    Self::checked::<32>(this, result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::try_truncate_float64_to_int64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<FloatWithBits<64>>::from_op_index(argument),
                    );
                    Self::checked::<64>(this, result, handle_error).base
                }
                c_type_info_type::UINT64 => {
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::try_truncate_float64_to_uint64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<FloatWithBits<64>>::from_op_index(argument),
                    );
                    Self::checked::<64>(this, result, handle_error).base
                }
                _ => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, handle_error, rt::zeroed!(tuple_5));
                    argument
                }
            }
        } else if (flags as i32 & CTypeInfoFlags::ClampBit as i32) != 0 {
            Self::clamp_fast_call_argument(this, V::<FloatWithBits<64>>::from_op_index(argument), arg_type.get_type())
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::adapt_local_argument(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    V::<Object>::from_op_index(argument),
                )
                .base,
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq(
                        (*Operation::outputs_rep(AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::get(
                            Self::asm(this),
                            argument,
                        ))
                        .index(0))
                        .base,
                        RegisterRepresentation::float32().base,
                    ) {
                        if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                            goto_if_not_3!(
                                this,
                                ConditionWithHint::new(
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >::float32_is_finite(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer,
                                                >,
                                            >,
                                        V::<FloatWithBits<32>>::from_op_index(argument)
                                    ),
                                    BranchHint::None
                                ),
                                handle_error
                            );
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::truncate_float64_to_float32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        ConstOrVFloat64::from_op_index(argument),
                    );
                    if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                        goto_if_not_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::float32_is_finite(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    result
                                ),
                                BranchHint::None
                            ),
                            handle_error
                        );
                    }
                    result.base
                }
                c_type_info_type::FLOAT64 => {
                    if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                        goto_if_not_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::float64_is_finite(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    V::<FloatWithBits<64>>::from_op_index(argument)
                                ),
                                BranchHint::None
                            ),
                            handle_error
                        );
                    }
                    argument
                }
                c_type_info_type::POINTER => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_5));
                    rt::object!(
                        Label<WordWithBits<64>>,
                        done = Label::<WordWithBits<64>>::construct::<
                            FastApiCallLoweringReducer<
                                VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if the value is null.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<64>>, *const tuple<ConstOrVWord64>, TupleWord64, tuple<ConstOrVWord64>, LabelBaseWord64NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UnionHeapObject>::from_op_index(argument), V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>))), BranchHint::False), done, &tuple::<ConstOrVWord64>::from_u_i32(0));
                    // Check that the value is a JSExternalObject.
                    goto_if_not_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::tagged_equal(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                V::<UnionHeapObject>::from_v_map(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::load_map_field(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >,
                                    V::<Object>::from_op_index(argument),
                                    StrongAlias::<SharedFlagTag, bool>::from_move(false)
                                )),
                                V::<UnionHeapObject>::from_v_map(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >::load_root::<Map, { RootIndex::ExternalMap as u16 }>(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                        >
                                ))
                            ),
                            BranchHint::None
                        ),
                        handle_error
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<WordWithBits<64>>, *const tuple<ConstOrVWord64>, TupleWord64, tuple<ConstOrVWord64>, LabelBaseWord64NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<ConstOrVWord64>::from_u::<V<WordWithBits<64>>, WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_field::<WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast_op_index(argument)), &AccessBuilder::for_js_external_object_value())));
                    let result =
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >::control_flow_helper_bind::<Label<WordWithBits<64>>, TupleWord64VBool, LabelBaseWord64NoLoop>(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                >,
                            done,
                            SourceLocation::current_if_debug(),
                        )
                        .parts()
                        .1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<Object>::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_5));
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::load_map_field(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<Object>::from_v_heap_object(argument_obj),
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    );
                    let instance_type = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::load_instance_type_field(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        map,
                    );
                    let encoding = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::word32_bitwise_and(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        ConstOrVWord32::from_v(instance_type),
                        ConstOrVWord32::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK),
                    );
                    goto_if_not_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >::word32_equal(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                                    >,
                                ConstOrVWord32::from_v(encoding),
                                ConstOrVWord32::new(SEQ_ONE_BYTE_STRING_TAG)
                            ),
                            BranchHint::None
                        ),
                        handle_error
                    );
                    let length_in_bytes = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::load_field::<WordWithBits<64>>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        V::<Object>::from_v_heap_object(argument_obj),
                        &AccessBuilder::for_string_length(),
                    );
                    let data_ptr = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::get_element_start_pointer(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        argument_obj,
                        &AccessBuilder::for_seq_one_byte_string_character(),
                    );
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::stack_slot(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        size,
                        align,
                        false,
                    )
                    .base;
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, stack_slot, data_ptr.base, MemoryRepresentation::uint_ptr(), 0);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, stack_slot, length_in_bytes.base, MemoryRepresentation::uint32(), size_of::<usize>() as i32);
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn clamp_fast_call_argument(
        this: *mut Self,
        argument: V<FloatWithBits<64>>,
        scalar_type: CTypeInfoType,
    ) -> OpIndex {
        let min: f64;
        let max: f64;
        match scalar_type {
            c_type_info_type::INT32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::UINT32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::INT64 => {
                min = MIN_SAFE_INTEGER;
                max = MAX_SAFE_INTEGER;
            }
            c_type_info_type::UINT64 => {
                min = 0.0;
                max = MAX_SAFE_INTEGER;
            }
            _ => {
                unreachable!();
            }
        }
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::conditional_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVFloat64::new(min), ConstOrVFloat64::from_v(argument))), AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::conditional_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVFloat64::from_v(argument), ConstOrVFloat64::new(max))), argument, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, max), BranchHint::None), AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, min), BranchHint::None);
        rt::object!(
            Label<FloatWithBits<64>>,
            done = Label::<FloatWithBits<64>>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_round_ties_even(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVFloat64::from_v(clamped));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::float64_is_nan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, rounded), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u_3::<f64>(0.0));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(rounded));
        let rounded_result = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        match scalar_type {
            c_type_info_type::INT32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::reversible_float64_to_int32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVFloat64::from_v(rounded_result),
            )
            .base,
            c_type_info_type::UINT32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::reversible_float64_to_uint32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVFloat64::from_v(rounded_result),
            )
            .base,
            c_type_info_type::INT64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::reversible_float64_to_int64(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVFloat64::from_v(rounded_result),
            )
            .base,
            c_type_info_type::UINT64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::reversible_float64_to_uint64(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                ConstOrVFloat64::from_v(rounded_result),
            )
            .base,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn default_return_value(this: *mut Self, c_signature: *const CFunctionInfo) -> V<Any> {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => {
                return V::<Any>::from_v_undefined(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                ));
            }
            c_type_info_type::BOOL | c_type_info_type::INT32 | c_type_info_type::UINT32 => {
                return V::<Any>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    0,
                ));
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >::word64_constant_isize(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                            >,
                        0,
                    ));
                }
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    0.0,
                ));
            }
            c_type_info_type::FLOAT32 => {
                return V::<Any>::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    0.0,
                ));
            }
            c_type_info_type::FLOAT64 => {
                return V::<Any>::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    0.0,
                ));
            }
            c_type_info_type::POINTER => {
                return V::<Any>::from_v_undefined(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                ));
            }
            c_type_info_type::ANY
            | c_type_info_type::SEQ_ONE_BYTE_STRING
            | c_type_info_type::V8_VALUE
            | c_type_info_type::API_OBJECT
            | c_type_info_type::UINT8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn convert_return_value(this: *mut Self, c_signature: *const CFunctionInfo, result: OpIndex) -> V<Any> {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => {
                return V::<Any>::from_v_undefined(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                ));
            }
            c_type_info_type::BOOL => {
                return V::<Any>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::word32_bitwise_and(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    ConstOrVWord32::from_op_index(result),
                    ConstOrVWord32::new(0xFF),
                ));
            }
            c_type_info_type::INT32
            | c_type_info_type::UINT32
            | c_type_info_type::FLOAT32
            | c_type_info_type::FLOAT64 => return V::<Any>::from_op_index(result),
            c_type_info_type::INT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_op_index(result);
                }
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::change_int64_to_float64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    ConstOrVWord64::from_op_index(result),
                ));
            }
            c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_op_index(result);
                }
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >::change_uint64_to_float64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                        >,
                    ConstOrVWord64::from_op_index(result),
                ));
            }
            c_type_info_type::POINTER => {
                return V::<Any>::from_v_heap_object(Self::build_allocate_js_external_object(
                    this,
                    V::<WordWithBits<64>>::from_op_index(result),
                ));
            }
            c_type_info_type::ANY
            | c_type_info_type::SEQ_ONE_BYTE_STRING
            | c_type_info_type::V8_VALUE
            | c_type_info_type::API_OBJECT
            | c_type_info_type::UINT8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn build_allocate_js_external_object(this: *mut Self, pointer: V<WordWithBits<64>>) -> V<HeapObject> {
        rt::object!(
            Label<HeapObject>,
            done = Label::<HeapObject>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the pointer is a null pointer.
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto_if::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word_ptr_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord64::from_v(pointer), ConstOrVWord64::new(0)), BranchHint::None), done, &tuple::<V<HeapObject>>::from_u::<V<Null>, Null>(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>)));
        let mut external = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::allocate::<HeapObject>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ConstOrVWord64::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut external, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::from_move(false)), V::<Any>::from_v_map(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::load_root::<Map, { RootIndex::ExternalMap as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>)));
        let empty_fixed_array = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::load_root::<FixedArray, { RootIndex::EmptyFixedArray as u16 }>(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut external, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_fixed_array(empty_fixed_array));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut external, &AccessBuilder::for_js_object_elements(), V::<Any>::from_v_fixed_array(empty_fixed_array));
        let isolate_ptr = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::external_constant(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ExternalReference::isolate_address(),
        );
        let mut builder = SignatureBuilderMachineSignature::new(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
            1,
            2,
        );
        SignatureBuilderMachineSignature::add_return(&raw mut builder, MachineType::Uint32());
        SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
        SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::external_constant(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
        );
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
            SignatureBuilderMachineSignature::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle =
            AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call::<
                UntaggedUnion<Any, None_>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                V::<UntaggedUnionWord64>::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
                initializer_list::<OpIndex> {
                    __begin: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                },
                TSCallDescriptor::create(
                    call_descriptor,
                    StrongAlias::<CanThrowTag, bool>::from_move(false),
                    StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false),
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                    std::ptr::null::<JSWasmCallParameters>(),
                ),
                OpEffects::new().can_call_anything(),
            )
            .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut external, &AccessBuilder::for_js_external_object_pointer_handle(), V::<Any>::from_op_index(handle));
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, &tuple::<V<HeapObject>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::finish_initialization::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, &raw mut external)));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::control_flow_helper_bind::<Label<HeapObject>, TupleHeapObjectV, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn wrap_fast_call(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        arguments: ConstVector<OpIndex>,
    ) -> OpIndex {
        // CPU profiler support.
        let target_address = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            IsolateFieldId::FastApiCallTarget,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, target_address, callee, MemoryRepresentation::uint_ptr(), 0);
        let context_address = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::isolate_field(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            IsolateFieldId::Context,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, context_address, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<HeapObject>::from_v_context(context)).base, MemoryRepresentation::uint_ptr(), 0);
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, V::<UntaggedUnionWord64>::from_op_index(callee), OptionalV::<LazyFrameState>::from_v(frame_state), arguments, descriptor, OpEffects::new().can_call_anything()).base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, target_address, AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, 0).base, MemoryRepresentation::uint_ptr(), 0);
        result
    }
}

impl FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer { (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer }

    #[inline]
    pub unsafe fn reduce_fast_api_call(this: *mut Self, frame_state: V<LazyFrameState>, data_argument: V<Object>, context: V<Context>, arguments: ConstVector<OpIndex>, parameters: *const FastApiCallParameters, out_reps: ConstVector<RegisterRepresentation>) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this)));
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).argument_count() as i32;
        rt::object!(Label_2, handle_error = Label_2::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
        rt::object!(Label<WordWithBits<32>>, done = Label::<WordWithBits<32>>::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, RegisterRepresentation::from_c_type_info(*CFunctionInfo::return_info(c_signature), (*c_signature).get_int64_representation()).base);
        let callee = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL));
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            <SmallVector<OpIndex, 16>>::push_back(args, Self::adapt_fast_call_argument(this, *arguments.index(i as usize), type_, handle_error));
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::generating_unreachable_operations(Self::asm(this)) {
            let mut builder = SignatureBuilderMachineSignature::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), 1, c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize);
            SignatureBuilderMachineSignature::add_return(&raw mut builder, MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)));
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilderMachineSignature::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::stack_slot(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, size, align, false).base;
                // isolate
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, stack_slot, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ExternalReference::isolate_address()), MemoryRepresentation::uint_ptr(), offset_of!(FastApiCallbackOptions, isolate) as i32);
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::adapt_local_argument(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, data_argument).base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, stack_slot, data_argument_to_pass, MemoryRepresentation::uint_ptr(), data_offset as i32);
                <SmallVector<OpIndex, 16>>::push_back(args, stack_slot);
                SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(Linkage::get_simplified_c_descriptor(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), SignatureBuilderMachineSignature::get(&raw const builder), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() { CallDescriptorFlag::NeedsFrameState } else { CallDescriptorFlag::NoFlags }), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow)), StrongAlias::<CanThrowTag, bool>::from_move(true), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), std::ptr::null::<JSWasmCallParameters>());
            let c_call_result = Self::wrap_fast_call(this, call_descriptor, callee, frame_state, context, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector());
            rt::object!(Label_2, trigger_exception = Label_2::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
            let exception = V::<Object>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::isolate_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, IsolateFieldId::Exception), LoadOpKind::raw_aligned(), MemoryRepresentation::any_uncompressed_tagged(), 0));
            goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_object(exception), V::<UnionHeapObject>::from_v_the_hole(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<TheHole, { RootIndex::TheHoleValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>))), BranchHint::True), trigger_exception);
            let fast_call_result = Self::convert_return_value(this, c_signature, c_call_result);
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result, fast_call_result.base);
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<ConstOrVWord32>::from_u_3::<u32>(FastApiCallOp::SUCCESS_VALUE));
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, trigger_exception, SourceLocation::current_if_debug()).parts();
            if frame_state.base.valid() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_runtime_lazy_frame_state_no_arguments::<Object, { PropagateException::FUNCTION as i32 }, PropagateException, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), context, &NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false));
            } else {
                let propagate_exception_builtin = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::smi_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, Smi::from_int(WasmPropagateException::FUNCTION)).base;
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UntaggedUnionWord64>::from_op_index(propagate_exception_builtin), OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()), ConstVector::<OpIndex>::new(), BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create(StubCallMode::CallBuiltinPointer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), false), WasmPropagateException::EFFECTS);
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>);
        }
        let is_bound_147 = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label_2, tuple<bool>, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, handle_error, SourceLocation::current_if_debug()).parts().0;
        if is_bound_147 {
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result, Self::default_return_value(this, c_signature).base);
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<32>>, *const tuple<ConstOrVWord32>, TupleWord32, tuple<ConstOrVWord32>, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<ConstOrVWord32>::from_u_3::<u32>(FastApiCallOp::FAILURE_VALUE));
        }
        let state = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<WordWithBits<32>>, TupleWord32VBool, LabelBaseWord32NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::make_tuple_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, state.base, VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>, result)).base
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(this: *mut Self, argument: OpIndex, arg_type: CTypeInfo, handle_error: *mut Label_2) -> OpIndex {
        let flags = arg_type.get_flags() as u8;
        if (flags as i32 & CTypeInfoFlags::EnforceRangeBit as i32) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::try_truncate_float64_to_int32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<64>>::from_op_index(argument));
                    Self::checked::<32>(this, result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::try_truncate_float64_to_uint32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<64>>::from_op_index(argument));
                    Self::checked::<32>(this, result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::try_truncate_float64_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<64>>::from_op_index(argument));
                    Self::checked::<64>(this, result, handle_error).base
                }
                c_type_info_type::UINT64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::try_truncate_float64_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<64>>::from_op_index(argument));
                    Self::checked::<64>(this, result, handle_error).base
                }
                _ => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, handle_error, rt::zeroed!(tuple_5));
                    argument
                }
            }
        } else if (flags as i32 & CTypeInfoFlags::ClampBit as i32) != 0 { Self::clamp_fast_call_argument(this, V::<FloatWithBits<64>>::from_op_index(argument), arg_type.get_type()) } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::adapt_local_argument(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_op_index(argument)).base,
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq((*Operation::outputs_rep(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(Self::asm(this), argument)).index(0)).base, RegisterRepresentation::float32().base) {
                        if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                            goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float32_is_finite(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<32>>::from_op_index(argument)), BranchHint::None), handle_error);
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::truncate_float64_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_op_index(argument));
                    if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                        goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float32_is_finite(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, result), BranchHint::None), handle_error);
                    }
                    result.base
                }
                c_type_info_type::FLOAT64 => {
                    if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                        goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_is_finite(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<FloatWithBits<64>>::from_op_index(argument)), BranchHint::None), handle_error);
                    }
                    argument
                }
                c_type_info_type::POINTER => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_5));
                    rt::object!(Label<WordWithBits<64>>, done = Label::<WordWithBits<64>>::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
                    // Check if the value is null.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<WordWithBits<64>>, *const tuple<ConstOrVWord64>, TupleWord64, tuple<ConstOrVWord64>, LabelBaseWord64NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_op_index(argument), V::<UnionHeapObject>::from_v_null(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>))), BranchHint::False), done, &tuple::<ConstOrVWord64>::from_u_i32(0));
                    // Check that the value is a JSExternalObject.
                    goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UnionHeapObject>::from_v_map(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_op_index(argument), StrongAlias::<SharedFlagTag, bool>::from_move(false))), V::<UnionHeapObject>::from_v_map(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Map, { RootIndex::ExternalMap as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>))), BranchHint::None), handle_error);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<WordWithBits<64>>, *const tuple<ConstOrVWord64>, TupleWord64, tuple<ConstOrVWord64>, LabelBaseWord64NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<ConstOrVWord64>::from_u::<V<WordWithBits<64>>, WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_field::<WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_heap_object(V::<HeapObject>::cast_op_index(argument)), &AccessBuilder::for_js_external_object_value())));
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<WordWithBits<64>>, TupleWord64VBool, LabelBaseWord64NoLoop>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label_2, tuple_5, tuple_5, tuple_5, LabelBase_2<false>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_5));
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_heap_object(argument_obj), StrongAlias::<SharedFlagTag, bool>::from_move(false));
                    let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_instance_type_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, map);
                    let encoding = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(instance_type), ConstOrVWord32::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK));
                    goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(encoding), ConstOrVWord32::new(SEQ_ONE_BYTE_STRING_TAG)), BranchHint::None), handle_error);
                    let length_in_bytes = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_field::<WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<Object>::from_v_heap_object(argument_obj), &AccessBuilder::for_string_length());
                    let data_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::get_element_start_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, argument_obj, &AccessBuilder::for_seq_one_byte_string_character());
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::stack_slot(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, size, align, false).base;
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, stack_slot, data_ptr.base, MemoryRepresentation::uint_ptr(), 0);
                    AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, stack_slot, length_in_bytes.base, MemoryRepresentation::uint32(), size_of::<usize>() as i32);
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn clamp_fast_call_argument(this: *mut Self, argument: V<FloatWithBits<64>>, scalar_type: CTypeInfoType) -> OpIndex {
        let min: f64;
        let max: f64;
        match scalar_type {
            c_type_info_type::INT32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::UINT32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::INT64 => {
                min = MIN_SAFE_INTEGER;
                max = MAX_SAFE_INTEGER;
            }
            c_type_info_type::UINT64 => {
                min = 0.0;
                max = MAX_SAFE_INTEGER;
            }
            _ => {
                unreachable!();
            }
        }
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::conditional_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::new(min), ConstOrVFloat64::from_v(argument))), AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::conditional_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(argument), ConstOrVFloat64::new(max))), argument, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, max), BranchHint::None), AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, min), BranchHint::None);
        rt::object!(Label<FloatWithBits<64>>, done = Label::<FloatWithBits<64>>::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_round_ties_even(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(clamped));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_is_nan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, rounded), BranchHint::None), done, &tuple::<ConstOrVFloat64>::from_u_3::<f64>(0.0));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<FloatWithBits<64>>, *const tuple<ConstOrVFloat64>, TupleFloat64, tuple<ConstOrVFloat64>, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<ConstOrVFloat64>::from_u::<V<FloatWithBits<64>>, FloatWithBits<64>>(rounded));
        let rounded_result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<FloatWithBits<64>>, TupleFloat64V, LabelBaseFloat64>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        match scalar_type {
            c_type_info_type::INT32 => AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::reversible_float64_to_int32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(rounded_result)).base,
            c_type_info_type::UINT32 => AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::reversible_float64_to_uint32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(rounded_result)).base,
            c_type_info_type::INT64 => AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::reversible_float64_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(rounded_result)).base,
            c_type_info_type::UINT64 => AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::reversible_float64_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVFloat64::from_v(rounded_result)).base,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn default_return_value(this: *mut Self, c_signature: *const CFunctionInfo) -> V<Any> {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => return V::<Any>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>)),
            c_type_info_type::BOOL | c_type_info_type::INT32 | c_type_info_type::UINT32 => return V::<Any>::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0)),
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_v_word64_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word64_constant_isize(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0));
                }
                return V::from_v_float64(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0.0));
            }
            c_type_info_type::FLOAT32 => return V::<Any>::from_v_float32(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0.0)),
            c_type_info_type::FLOAT64 => return V::<Any>::from_v_float64(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0.0)),
            c_type_info_type::POINTER => return V::<Any>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>)),
            c_type_info_type::ANY | c_type_info_type::SEQ_ONE_BYTE_STRING | c_type_info_type::V8_VALUE | c_type_info_type::API_OBJECT | c_type_info_type::UINT8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn convert_return_value(this: *mut Self, c_signature: *const CFunctionInfo, result: OpIndex) -> V<Any> {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => return V::<Any>::from_v_undefined(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>)),
            c_type_info_type::BOOL => return V::<Any>::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_op_index(result), ConstOrVWord32::new(0xFF))),
            c_type_info_type::INT32 | c_type_info_type::UINT32 | c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => return V::<Any>::from_op_index(result),
            c_type_info_type::INT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_op_index(result);
                }
                return V::from_v_float64(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_int64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_op_index(result)));
            }
            c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return V::from_op_index(result);
                }
                return V::from_v_float64(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::change_uint64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_op_index(result)));
            }
            c_type_info_type::POINTER => return V::<Any>::from_v_heap_object(Self::build_allocate_js_external_object(this, V::<WordWithBits<64>>::from_op_index(result))),
            c_type_info_type::ANY | c_type_info_type::SEQ_ONE_BYTE_STRING | c_type_info_type::V8_VALUE | c_type_info_type::API_OBJECT | c_type_info_type::UINT8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn build_allocate_js_external_object(this: *mut Self, pointer: V<WordWithBits<64>>) -> V<HeapObject> {
        rt::object!(Label<HeapObject>, done = Label::<HeapObject>::construct::<FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()));
        // Check if the pointer is a null pointer.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word_ptr_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::from_v(pointer), ConstOrVWord64::new(0)), BranchHint::None), done, &tuple::<V<HeapObject>>::from_u::<V<Null>, Null>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Null, { RootIndex::NullValue as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>)));
        let mut external = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::allocate::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord64::new(size_of::<JSExternalObject>()), AllocationType::Young, AllocationAlignment::TaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut external, &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::from_move(false)), V::<Any>::from_v_map(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<Map, { RootIndex::ExternalMap as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>)));
        let empty_fixed_array = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::load_root::<FixedArray, { RootIndex::EmptyFixedArray as u16 }>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut external, &AccessBuilder::for_js_object_properties_or_hash(), V::<Any>::from_v_fixed_array(empty_fixed_array));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut external, &AccessBuilder::for_js_object_elements(), V::<Any>::from_v_fixed_array(empty_fixed_array));
        let isolate_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ExternalReference::isolate_address());
        let mut builder = SignatureBuilderMachineSignature::new(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), 1, 2);
        SignatureBuilderMachineSignature::add_return(&raw mut builder, MachineType::Uint32());
        SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
        SignatureBuilderMachineSignature::add_param(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ExternalReference::allocate_and_initialize_young_external_pointer_table_entry());
        let call_descriptor = Linkage::get_simplified_c_descriptor(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), SignatureBuilderMachineSignature::get(&raw const builder), <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags), <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow));
        let handle = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UntaggedUnionWord64>::from_op_index(allocate_and_initialize_young_external_pointer_table_entry), initializer_list::<OpIndex> { __begin: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex, __size: 2 }, TSCallDescriptor::create(call_descriptor, StrongAlias::<CanThrowTag, bool>::from_move(false), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().can_call_anything()).base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::initialize_field_field_access::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut external, &AccessBuilder::for_js_external_object_pointer_handle(), V::<Any>::from_op_index(handle));
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<HeapObject>, *const tuple<V<HeapObject>>, tuple<V<HeapObject>>, tuple<V<HeapObject>>, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<HeapObject>>::from_u_2(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::finish_initialization::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, &raw mut external)));
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<HeapObject>, TupleHeapObjectV, LabelBase<false, HeapObject>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result
    }

    #[inline]
    pub unsafe fn wrap_fast_call(this: *mut Self, descriptor: *const TSCallDescriptor, callee: OpIndex, frame_state: V<LazyFrameState>, context: V<Context>, arguments: ConstVector<OpIndex>) -> OpIndex {
        // CPU profiler support.
        let target_address = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::isolate_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, IsolateFieldId::FastApiCallTarget);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, target_address, callee, MemoryRepresentation::uint_ptr(), 0);
        let context_address = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::isolate_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, IsolateFieldId::Context);
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, context_address, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<HeapObject>::from_v_context(context)).base, MemoryRepresentation::uint_ptr(), 0);
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, V::<UntaggedUnionWord64>::from_op_index(callee), OptionalV::<LazyFrameState>::from_v(frame_state), arguments, descriptor, OpEffects::new().can_call_anything()).base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::store_off_heap(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, target_address, AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, 0).base, MemoryRepresentation::uint_ptr(), 0);
        result
    }
}

impl
    FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>
{
    #[inline]
    pub unsafe fn checked<const N: usize>(
        this: *mut Self,
        result: V<Tuple<WordWithBits<N>, WordWithBits<32>>>,
        otherwise: *mut Label_2,
    ) -> V<WordWithBits<N>>
    where
        V<Any>: New<Tuple<WordWithBits<N>, WordWithBits<32>>>,
        AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>:
            Projection<Tuple<WordWithBits<N>, WordWithBits<32>>, N, 0>,
    {
        let result_state = AssemblerOpInterface::<
            ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::projection::<Tuple<WordWithBits<N>, WordWithBits<32>>, 1>(
            &raw mut (*FastApiCallLoweringReducer::<
                VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::asm(this))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>,
                >,
            result,
        );
        goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>::word32_equal(&raw mut (*FastApiCallLoweringReducer::<VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, ConstOrVWord32::from_v(result_state), ConstOrVWord32::new(TryChangeOp::SUCCESS_VALUE)), BranchHint::None), otherwise);
        <AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>> as Projection<Tuple<WordWithBits<N>, WordWithBits<32>>, N, 0>>::projection(&raw mut (*FastApiCallLoweringReducer::<VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDataViewLoweringReducerFastApiCallLoweringReducer>>, result)
    }
}

impl FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>> {
    #[inline]
    pub unsafe fn checked<const N: usize>(this: *mut Self, result: V<Tuple<WordWithBits<N>, WordWithBits<32>>>, otherwise: *mut Label_2) -> V<WordWithBits<N>> where V<Any>: New<Tuple<WordWithBits<N>, WordWithBits<32>>>, AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>: Projection<Tuple<WordWithBits<N>, WordWithBits<32>>, N, 0> {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::projection::<Tuple<WordWithBits<N>, WordWithBits<32>>, 1>(&raw mut (*FastApiCallLoweringReducer::<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, result);
        goto_if_not_2!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::word32_equal(&raw mut (*FastApiCallLoweringReducer::<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConstOrVWord32::from_v(result_state), ConstOrVWord32::new(TryChangeOp::SUCCESS_VALUE)), BranchHint::None), otherwise);
        <AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>> as Projection<Tuple<WordWithBits<N>, WordWithBits<32>>, N, 0>>::projection(&raw mut (*FastApiCallLoweringReducer::<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, result)
    }
}

impl Asm<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>
    for FastApiCallLoweringReducer<
        VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
    >
{
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerDataViewLoweringReducerFastApiCallLoweringReducer {
        FastApiCallLoweringReducer::<
            VariableReducer<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::asm(this)
    }
}

impl Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> for FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>> {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer { FastApiCallLoweringReducer::<VariableReducer<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>::asm(this) }
}
