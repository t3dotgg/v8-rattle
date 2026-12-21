// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-api-call-lowering-reducer.h

use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, CTypeInfoType, FastApiCallbackOptions, FastOneByteString, Int64Representation,
    c_type_info_flags, c_type_info_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_2;
use crate::lib::tuple::{TupleConstOrV, TupleV, TupleWord64, tuple_0};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1AssemblerOpInterface, List1MachineLoweringReducer};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, StubCallMode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::{copying_phase, index};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, Bind, ConditionWithHint, EmitProjectionReducer, Goto,
    GotoIfNotWithAssembler, GotoIfWithAssembler, GraphEmitter, HasRep_2, Label, LabelBase, LabelBaseLikelyness,
    LabelBase_2, LoadRoot, NewWithIndex, ReduceIfReachableCall, ReduceIfReachableChange, ReduceIfReachableComparison,
    ReduceIfReachableConstant, ReduceIfReachableFloatIs, ReduceIfReachableFloatUnary, ReduceIfReachableProjection,
    ReduceIfReachableSelect, ReduceIfReachableStore, ReduceIfReachableTaggedBitcast, ReduceIfReachableWordBinop,
    ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{BuiltinCallDescriptorDescriptor, WasmPropagateException};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::define_assembler_macros::{goto, goto_2, goto_3, goto_if, goto_if_not};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, Float64, LazyFrameState, OpIndex, OptionalV, Tuple, V, Word32, Word64, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects, TSCallDescriptor, TryChangeOp,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::PropagateException;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    Destroy, VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
};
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
use crate::src::objects::union::MaybeObject;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float;
use crate::src::utils::boxed_float::Float32;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer<Next> {
    pub base: Next,
}

rt::derives!([Next: Copy] FastApiCallLoweringReducer<Next>, base: Next);

impl<T: Copy> FastApiCallLoweringReducer<VariableReducer<T>> {
    #[inline]
    pub unsafe fn construct(&self)
    where
        VariableReducer<T>: copying_phase::Construct,
    {
        <VariableReducer<T> as copying_phase::Construct>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        RequiredOptimizationReducer<T>: Destroy,
    {
        VariableReducer::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn checked<const N: usize, U: Copy, V: Copy>(
        &self,
        result: index::V<Tuple<WordWithBits<N>, Word32>>,
        otherwise: Ptr<Label<LabelBase_2<false>>>,
    ) -> index::V<WordWithBits<N>>
    where
        Self: Asm<U>,
        index::V<Any>: NewWithIndex<Tuple<WordWithBits<N>, Word32>>,
        LabelBase_2<false>: GotoIfNotWithAssembler<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableProjection,
        index::V<WordWithBits<N>>: HasRep_2,
    {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::projection::<
            1,
            Tuple<WordWithBits<N>, Word32>,
            32,
        >(
            &rt::base_after!(
                <Self as Asm<U>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            ),
            result,
        );
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .control_flow_helper_goto_if_not_label(
            ConditionWithHint::new(
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .word32_equal(ConstOrV::from_v(result_state), <ConstOrV<Word32, u32>>::new(TryChangeOp::SUCCESS_VALUE)),
                BranchHint::None,
            ),
            otherwise,
            rt::zeroed!(tuple_0),
        );
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .projection::<0, Tuple<WordWithBits<N>, Word32>, N>(result)
    }

    #[inline]
    pub unsafe fn clamp_fast_call_argument<U: Copy, V: Copy>(
        &self,
        argument: index::V<Float64>,
        scalar_type: CTypeInfoType,
    ) -> OpIndex
    where
        Self: Asm<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableSelect<Float64, Float64, index::V<Float64>, index::V<Float64>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableComparison<index::V<Float64>, FloatRepresentation>
            + ReduceIfReachableConstant<boxed_float::Float64>
            + ReduceIfReachableFloatUnary<64, index::V<Float64>>
            + ReduceIfReachableFloatIs
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>,
        Label<LabelBase<false, Float64>>: Construct<T, Self>,
        LabelBase<false, Float64>: GotoIfWithAssembler<U, Float64> + Goto<U, Float64> + Bind<U, Float64>,
    {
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
        let clamped = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .conditional_float64(
            ConstOrV::from_v(
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .float64_less_than(<ConstOrV<Float64, f64>>::new(min), ConstOrV::from_v(argument)),
            ),
            rt::base_after!(
                <Self as Asm<U>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .conditional_float64(
                ConstOrV::from_v(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_less_than(ConstOrV::from_v(argument), <ConstOrV<Float64, f64>>::new(max)),
                ),
                argument,
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .float64_constant_f64(max),
                BranchHint::None,
            ),
            rt::base_after!(
                <Self as Asm<U>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .float64_constant_f64(min),
            BranchHint::None,
        );
        rt::object!(
            Label<LabelBase<false, Float64>>,
            done = <Label<LabelBase<false, Float64>> as Construct<T, Self>>::construct(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let rounded = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .float64_round_ties_even(ConstOrV::from_v(clamped));
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .control_flow_helper_goto_if::<Float64, TupleConstOrV<ConstOrV<Float64, f64>>>(
            ConditionWithHint::new(
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .float64_is_nan(rounded),
                BranchHint::None,
            ),
            done,
            Ptr::to(&mut TupleConstOrV::<ConstOrV<Float64, f64>>::new_2(0.0)),
        );
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .control_flow_helper_goto::<Float64, TupleConstOrV<ConstOrV<Float64, f64>>>(
            done,
            Ptr::to(&mut TupleConstOrV::<ConstOrV<Float64, f64>>::new(rounded)),
        );
        let rounded_result = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .control_flow_helper_bind::<Float64>(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        match scalar_type {
            c_type_info_type::INT32 => {
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .reversible_float64_to_int32(ConstOrV::from_v(rounded_result))
                .base
            }
            c_type_info_type::UINT32 => {
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .reversible_float64_to_uint32(ConstOrV::from_v(rounded_result))
                .base
            }
            c_type_info_type::INT64 => {
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .reversible_float64_to_int64(ConstOrV::from_v(rounded_result))
                .base
            }
            c_type_info_type::UINT64 => {
                rt::base_after!(
                    <Self as Asm<U>>::asm(self),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .reversible_float64_to_uint64(ConstOrV::from_v(rounded_result))
                .base
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn default_return_value<U: Copy, V: Copy>(&self, c_signature: Ptr<CFunctionInfo>) -> index::V<Any>
    where
        Self: Asm<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: LoadRoot<Undefined, { RootIndex::UndefinedValue as u16 }>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableConstant<boxed_float::Float64>
            + ReduceIfReachableConstant<Float32>,
    {
        match c_signature.return_info().get_type() {
            c_type_info_type::VOID => {
                return index::V::from_v_undefined(
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadRoot<
                        Undefined,
                        { RootIndex::UndefinedValue as u16 },
                    >>::load_root(&rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )),
                );
            }
            c_type_info_type::BOOL | c_type_info_type::INT32 | c_type_info_type::UINT32 => {
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_constant_i32(0),
                );
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                let repr = c_signature.get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            <Self as Asm<U>>::asm(self),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant_isize(0),
                    );
                }
                // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v_float64(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(0.0),
                );
            }
            c_type_info_type::FLOAT32 => {
                return index::V::from_v_float32(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(0.0),
                );
            }
            c_type_info_type::FLOAT64 => {
                return index::V::from_v_float64(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(0.0),
                );
            }
            c_type_info_type::POINTER => {
                return index::V::from_v_undefined(
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadRoot<
                        Undefined,
                        { RootIndex::UndefinedValue as u16 },
                    >>::load_root(&rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )),
                );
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
    pub unsafe fn convert_return_value<U: Copy, V: Copy>(
        &self,
        c_signature: Ptr<CFunctionInfo>,
        result: OpIndex,
    ) -> index::V<Any>
    where
        Self: Asm<U> + BuildAllocateJsExternalObject,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: LoadRoot<Undefined, { RootIndex::UndefinedValue as u16 }>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableChange<Word64, WordRepresentation, FloatRepresentation, index::V<Word64>>,
    {
        match c_signature.return_info().get_type() {
            c_type_info_type::VOID => {
                return index::V::from_v_undefined(
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadRoot<
                        Undefined,
                        { RootIndex::UndefinedValue as u16 },
                    >>::load_root(&rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )),
                );
            }
            c_type_info_type::BOOL => {
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_bitwise_and(ConstOrV::from_op_index(result), <ConstOrV<Word32, u32>>::new(0xFF)),
                );
            }
            c_type_info_type::INT32
            | c_type_info_type::UINT32
            | c_type_info_type::FLOAT32
            | c_type_info_type::FLOAT64 => return index::V::from_op_index(result),
            c_type_info_type::INT64 => {
                let repr = c_signature.get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v_float64(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .change_int64_to_float64(ConstOrV::from_op_index(result)),
                );
            }
            c_type_info_type::UINT64 => {
                let repr = c_signature.get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v_float64(
                    rt::base_after!(
                        <Self as Asm<U>>::asm(self),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .change_uint64_to_float64(ConstOrV::from_op_index(result)),
                );
            }
            c_type_info_type::POINTER => {
                return index::V::from_v_heap_object(
                    <Self as BuildAllocateJsExternalObject>::build_allocate_js_external_object(
                        self,
                        index::V::<Word64>::from_op_index(result),
                    ),
                );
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
    pub unsafe fn wrap_fast_call<U: Copy, V: Copy>(
        &self,
        descriptor: Ptr<TSCallDescriptor>,
        callee: OpIndex,
        frame_state: index::V<LazyFrameState>,
        context: index::V<Context>,
        arguments: Vector<OpIndex>,
    ) -> OpIndex
    where
        Self: Asm<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<ExternalReference>
            + ReduceIfReachableTaggedBitcast
            + ReduceIfReachableCall
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableStore,
    {
        // CPU profiler support.
        let target_address = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .isolate_field(IsolateFieldId::FastApiCallTarget);
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .store_off_heap(target_address, callee, MemoryRepresentation::uint_ptr(), 0);
        let context_address = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .isolate_field(IsolateFieldId::Context);
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .store_off_heap(
            context_address,
            rt::base_after!(
                <Self as Asm<U>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .bitcast_heap_object_to_word_ptr(index::V::from_v_context(context))
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        // Create the fast call.
        let result = rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .call_lazy_frame_state::<AnyOrNone>(
            index::V::from_op_index(callee),
            OptionalV::from_v(frame_state),
            arguments,
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        // Reset the CPU profiler target address.
        rt::base_after!(
            <Self as Asm<U>>::asm(self),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
        )
        .store_off_heap(
            target_address,
            rt::base_after!(
                <Self as Asm<U>>::asm(self),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .int_ptr_constant(0)
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        result
    }
}

impl
    FastApiCallLoweringReducer<
        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>,
    >
{
    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(
        &self,
        frame_state: V<LazyFrameState>,
        data_argument: V<Object>,
        context: V<Context>,
        arguments: Vector<OpIndex>,
        parameters: Ptr<FastApiCallParameters>,
        out_reps: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        self.asm().data().set_graph_has_lowered_fast_api_calls();
        let c_function = parameters.c_function;
        let c_signature = parameters.c_signature();
        let c_arg_count = c_signature.argument_count() as i32;
        // DCHECK_EQ(c_arg_count, arguments.size());
        rt::object!(
            handle_error = Label::<LabelBase_2<false>>::construct_graph_emitter_fast_api_call_lowering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct_graph_emitter_fast_api_call_lowering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            VariableReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >
        )
        .new_variable(
            RegisterRepresentation::from_c_type_info(
                *c_signature.return_info(),
                c_signature.get_int64_representation(),
            )
            .base,
        );
        let callee = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .external_constant(ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL));
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        for i in 0..c_arg_count {
            let type_ = *c_signature.argument_info(i as u32);
            args.push_back(self.adapt_fast_call_argument(*arguments.index(i as usize), type_, handle_error));
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !self.asm().generating_unreachable_operations() {
            let builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                self.asm().graph_zone(),
                1,
                c_arg_count.wrapping_add(if c_signature.has_options() { 1 } else { 0 }) as usize,
            );
            builder.add_return(MachineType::TypeForCType(*c_signature.return_info()));
            for i in 0..c_arg_count {
                let type_ = *c_signature.argument_info(i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                builder.add_param(machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if c_signature.has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .stack_slot(size, align, false)
                .base;
                // isolate
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .store_off_heap(
                    stack_slot,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .external_constant(ExternalReference::isolate_address()),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .adapt_local_argument(data_argument)
                .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .store_off_heap(
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                args.push_back(stack_slot);
                builder.add_param(MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    self.asm().graph_zone(),
                    builder.get(),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                self.asm().graph_zone(),
                Ptr::null(),
            );
            let c_call_result = self.wrap_fast_call::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(call_descriptor, callee, frame_state, context, vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector());
            rt::object!(
                trigger_exception = Label::<LabelBase_2<false>>::construct_graph_emitter_fast_api_call_lowering_reducer(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let exception = V::<Object>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .isolate_field(IsolateFieldId::Exception),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ),
            );
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .tagged_equal(
                        V::<MaybeObject>::from_v_object(exception),
                        V::<MaybeObject>::from_v_the_hole(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .load_root::<{ RootIndex::TheHoleValue as u16 }, TheHole>()
                        )
                    ),
                    BranchHint::True
                ),
                trigger_exception,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            );
            let fast_call_result = self.convert_return_value::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(c_signature, c_call_result);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >
            )
            .set_variable_assembler(result, fast_call_result.base);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE)),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_bind_label(trigger_exception, SourceLocation::current_if_debug())
            .parts();
            if frame_state.valid() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .call_runtime_lazy_frame_state::<PropagateException, _, Object, 0, false, ()>(
                    OptionalV::from_v(frame_state),
                    context,
                    Ptr::to(&mut NoArguments { _empty: 0 }),
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .smi_constant(Smi::from_int(WasmPropagateException::FUNCTION))
                .base;
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .call_lazy_frame_state::<AnyOrNone>(
                    V::from_op_index(propagate_exception_builtin),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    Vector::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create::<
                        { WasmPropagateException::FUNCTION },
                        { WasmPropagateException::NEEDS_FRAME_STATE },
                    >(
                        StubCallMode::CallBuiltinPointer, self.asm().graph_zone(), LazyDeoptOnThrow::new(false), false
                    ),
                    WasmPropagateException::EFFECTS,
                );
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .unreachable();
        }
        let is_bound_147 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind_label(handle_error, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_147 {
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>).set_variable_assembler(result, self.default_return_value::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(c_signature).base);
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE)),
            );
        }
        let state = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .make_tuple_op_index(
            state.base,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >
            )
            .get_variable(result),
        )
        .base
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(
        &self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: Ptr<Label<LabelBase_2<false>>>,
    ) -> OpIndex {
        let flags = arg_type.get_flags();
        if (flags & c_type_info_flags::ENFORCE_RANGE_BIT) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .try_truncate_float64_to_int32(V::from_op_index(argument));
                    self.checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .try_truncate_float64_to_uint32(V::from_op_index(argument));
                    self.checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .try_truncate_float64_to_int64(V::from_op_index(argument));
                    self.checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(result, handle_error).base
                }
                c_type_info_type::UINT64 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .try_truncate_float64_to_uint64(V::from_op_index(argument));
                    self.checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(result, handle_error).base
                }
                _ => {
                    goto_3!(self, handle_error, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer);
                    argument
                }
            }
        } else if (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            self.clamp_fast_call_argument::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1AssemblerOpInterface>(V::from_op_index(argument), arg_type.get_type())
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .adapt_local_argument(V::from_op_index(argument))
                    .base
                }
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq(self.asm().get(argument).outputs_rep().index(0).base, RegisterRepresentation::float32().base)
                    {
                        if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                            goto_if_not!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                    )
                                    .float32_is_finite(V::from_op_index(argument)),
                                    BranchHint::None
                                ),
                                handle_error,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            );
                        }
                        return argument;
                    }
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .truncate_float64_to_float32(ConstOrV::from_op_index(argument));
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                )
                                .float32_is_finite(result),
                                BranchHint::None
                            ),
                            handle_error,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        );
                    }
                    result.base
                }
                c_type_info_type::FLOAT64 => {
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                )
                                .float64_is_finite(V::from_op_index(argument)),
                                BranchHint::None
                            ),
                            handle_error,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        );
                    }
                    argument
                }
                c_type_info_type::POINTER => {
                    // Check that the value is a HeapObject.
                    goto_if!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .object_is_smi(V::from_op_index(argument)),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    );
                    rt::object!(
                        done =
                            Label::<LabelBase<false, Word64>>::construct_graph_emitter_fast_api_call_lowering_reducer(
                                self.p(),
                                LabelBaseLikelyness::Unknown,
                                SourceLocation::current_if_debug()
                            )
                    );
                    // Check if the value is null.
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_goto_if(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .tagged_equal(
                                V::<MaybeObject>::from_op_index(argument),
                                V::<MaybeObject>::from_v_null(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                    )
                                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                                ),
                            ),
                            BranchHint::False,
                        ),
                        done,
                        Ptr::to(&mut TupleWord64::from_i32(0)),
                    );
                    // Check that the value is a JSExternalObject.
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .tagged_equal(
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                    )
                                    .load_map_field(V::from_op_index(argument), SharedFlag::new(false))
                                ),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                                    )
                                    .load_root::<{ RootIndex::ExternalMap as u16 }, Map>()
                                )
                            ),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    );
                    goto_2!(
                        self,
                        done,
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                        )
                        .load_field::<Word64>(
                            V::<Object>::from_v_heap_object(V::cast_op_index(argument)),
                            Ptr::to(&mut AccessBuilder::for_js_external_object_value())
                        ),
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    );
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    goto_if!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .object_is_smi(V::from_op_index(argument)),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    );
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_map_field(V::from_v_heap_object(argument_obj), SharedFlag::new(false));
                    let instance_type = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_instance_type_field(map);
                    let encoding = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .word32_bitwise_and(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK),
                    );
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(encoding),
                                <ConstOrV<Word32, u32>>::new(SEQ_ONE_BYTE_STRING_TAG)
                            ),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    );
                    let length_in_bytes = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .load_field::<Word64>(
                        V::from_v_heap_object(argument_obj),
                        Ptr::to(&mut AccessBuilder::for_string_length()),
                    );
                    let data_ptr = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .get_element_start_pointer(
                        argument_obj,
                        Ptr::to(&mut AccessBuilder::for_seq_one_byte_string_character()),
                    );
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .stack_slot(size, align, false)
                    .base;
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .store_off_heap(stack_slot, data_ptr.base, MemoryRepresentation::uint_ptr(), 0);
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                    )
                    .store_off_heap(
                        stack_slot,
                        length_in_bytes.base,
                        MemoryRepresentation::uint32(),
                        size_of::<usize>() as i32,
                    );
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn build_allocate_js_external_object(&self, pointer: V<Word64>) -> V<HeapObject> {
        rt::object!(
            done = Label::<LabelBase<false, HeapObject>>::construct_graph_emitter_fast_api_call_lowering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if the pointer is a null pointer.
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_goto_if(
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .word_ptr_equal(ConstOrV::from_v(pointer), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)),
                BranchHint::None,
            ),
            done,
            Ptr::to(&mut TupleV::<V<HeapObject>>::from_value_2::<_, Null>(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
            )),
        );
        let mut external = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .allocate::<HeapObject>(
            ConstOrV::<Word64, usize, optional_2<usize>>::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .initialize_field_field_access(
            external.p(),
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            V::from_v_map(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
                )
                .load_root::<{ RootIndex::ExternalMap as u16 }, Map>(),
            ),
        );
        let empty_fixed_array = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .load_root::<{ RootIndex::EmptyFixedArray as u16 }, FixedArray>();
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .initialize_field_field_access(
            external.p(),
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
            V::from_v_fixed_array(empty_fixed_array),
        );
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .initialize_field_field_access(
            external.p(),
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            V::from_v_fixed_array(empty_fixed_array),
        );
        let isolate_ptr = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .external_constant(ExternalReference::isolate_address());
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(self.asm().graph_zone(), 1, 2);
        builder.add_return(MachineType::Uint32());
        builder.add_param(MachineType::Pointer());
        builder.add_param(MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .external_constant(ExternalReference::allocate_and_initialize_young_external_pointer_table_entry());
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            self.asm().graph_zone(),
            builder.get(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .call(
            V::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list::of(&[isolate_ptr, pointer.base]),
            TSCallDescriptor::create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                self.asm().graph_zone(),
                Ptr::null(),
            ),
            OpEffects::new().can_call_anything(),
        )
        .base;
        rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .initialize_field_field_access(
            external.p(),
            Ptr::to(&mut AccessBuilder::for_js_external_object_pointer_handle()),
            V::from_op_index(handle),
        );
        goto!(
            self,
            done,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
            )
            .finish_initialization::<HeapObject>(external.p()),
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }
}

impl FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> {
    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_fast_api_call(
        &self,
        frame_state: V<LazyFrameState>,
        data_argument: V<Object>,
        context: V<Context>,
        arguments: Vector<OpIndex>,
        parameters: Ptr<FastApiCallParameters>,
        out_reps: Vector<RegisterRepresentation>,
    ) -> OpIndex {
        self.asm().data().set_graph_has_lowered_fast_api_calls();
        let c_function = parameters.c_function;
        let c_signature = parameters.c_signature();
        let c_arg_count = c_signature.argument_count() as i32;
        // DCHECK_EQ(c_arg_count, arguments.size());
        rt::object!(
            handle_error = Label::<LabelBase_2<false>>::construct_value_numbering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            done = Label::<LabelBase<false, Word32>>::construct_value_numbering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
        )
        .new_variable(
            RegisterRepresentation::from_c_type_info(
                *c_signature.return_info(),
                c_signature.get_int64_representation(),
            )
            .base,
        );
        let callee = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .external_constant(ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL));
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct());
        for i in 0..c_arg_count {
            let type_ = *c_signature.argument_info(i as u32);
            args.push_back(self.adapt_fast_call_argument(*arguments.index(i as usize), type_, handle_error));
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !self.asm().generating_unreachable_operations() {
            let builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                self.asm().graph_zone(),
                1,
                c_arg_count.wrapping_add(if c_signature.has_options() { 1 } else { 0 }) as usize,
            );
            builder.add_return(MachineType::TypeForCType(*c_signature.return_info()));
            for i in 0..c_arg_count {
                let type_ = *c_signature.argument_info(i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                builder.add_param(machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if c_signature.has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .stack_slot(size, align, false)
                .base;
                // isolate
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .store_off_heap(
                    stack_slot,
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .external_constant(ExternalReference::isolate_address()),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .adapt_local_argument(data_argument)
                .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .store_off_heap(
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                args.push_back(stack_slot);
                builder.add_param(MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    self.asm().graph_zone(),
                    builder.get(),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                self.asm().graph_zone(),
                Ptr::null(),
            );
            let c_call_result = self
                .wrap_fast_call::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(
                    call_descriptor,
                    callee,
                    frame_state,
                    context,
                    vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(args).to_vector(),
                );
            rt::object!(
                trigger_exception = Label::<LabelBase_2<false>>::construct_value_numbering_reducer(
                    self.p(),
                    LabelBaseLikelyness::Unknown,
                    SourceLocation::current_if_debug()
                )
            );
            let exception = V::<Object>::from_op_index(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .load(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .isolate_field(IsolateFieldId::Exception),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ),
            );
            goto_if_not!(
                self,
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .tagged_equal(
                        V::<MaybeObject>::from_v_object(exception),
                        V::<MaybeObject>::from_v_the_hole(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .load_root::<{ RootIndex::TheHoleValue as u16 }, TheHole>()
                        )
                    ),
                    BranchHint::True
                ),
                trigger_exception,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            );
            let fast_call_result = self.convert_return_value::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(c_signature, c_call_result);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
            )
            .set_variable(result, fast_call_result.base);
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE)),
            );
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_bind_label(trigger_exception, SourceLocation::current_if_debug())
            .parts();
            if frame_state.valid() {
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .call_runtime_lazy_frame_state_assembler(
                    OptionalV::from_v(frame_state),
                    context,
                    Ptr::to(&mut NoArguments { _empty: 0 }),
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .smi_constant(Smi::from_int(WasmPropagateException::FUNCTION))
                .base;
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .call_lazy_frame_state::<AnyOrNone>(
                    V::from_op_index(propagate_exception_builtin),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    Vector::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create::<
                        { WasmPropagateException::FUNCTION },
                        { WasmPropagateException::NEEDS_FRAME_STATE },
                    >(
                        StubCallMode::CallBuiltinPointer, self.asm().graph_zone(), LazyDeoptOnThrow::new(false), false
                    ),
                    WasmPropagateException::EFFECTS,
                );
            }
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .unreachable();
        }
        let is_bound_147 = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind_label(handle_error, SourceLocation::current_if_debug())
        .parts()
        .0;
        if is_bound_147 {
            rt::base_after!(self.asm(), AssemblerData, VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>).set_variable(result, self.default_return_value::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(c_signature).base);
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .control_flow_helper_goto(
                done,
                Ptr::to(&mut TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE)),
            );
        }
        let state = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .make_tuple_op_index(
                state.base,
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<WasmLoweringReducer<StringEscapeAnalysisReducer>>
                )
                .get_variable(result),
            )
            .base
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(
        &self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: Ptr<Label<LabelBase_2<false>>>,
    ) -> OpIndex {
        let flags = arg_type.get_flags();
        if (flags & c_type_info_flags::ENFORCE_RANGE_BIT) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .try_truncate_float64_to_int32(V::from_op_index(argument));
                    self.checked::<_, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .try_truncate_float64_to_uint32(V::from_op_index(argument));
                    self.checked::<_, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .try_truncate_float64_to_int64(V::from_op_index(argument));
                    self.checked::<_, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(result, handle_error).base
                }
                c_type_info_type::UINT64 => {
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .try_truncate_float64_to_uint64(V::from_op_index(argument));
                    self.checked::<_, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(result, handle_error).base
                }
                _ => {
                    goto_3!(self, handle_error, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer);
                    argument
                }
            }
        } else if (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            self.clamp_fast_call_argument::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(V::from_op_index(argument), arg_type.get_type())
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => {
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .adapt_local_argument(V::from_op_index(argument))
                    .base
                }
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq(self.asm().get(argument).outputs_rep().index(0).base, RegisterRepresentation::float32().base)
                    {
                        if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                            goto_if_not!(
                                self,
                                ConditionWithHint::new(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                    )
                                    .float32_is_finite(V::from_op_index(argument)),
                                    BranchHint::None
                                ),
                                handle_error,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            );
                        }
                        return argument;
                    }
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .truncate_float64_to_float32(ConstOrV::from_op_index(argument));
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                )
                                .float32_is_finite(result),
                                BranchHint::None
                            ),
                            handle_error,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        );
                    }
                    result.base
                }
                c_type_info_type::FLOAT64 => {
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            self,
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                )
                                .float64_is_finite(V::from_op_index(argument)),
                                BranchHint::None
                            ),
                            handle_error,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        );
                    }
                    argument
                }
                c_type_info_type::POINTER => {
                    // Check that the value is a HeapObject.
                    goto_if!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .object_is_smi(V::from_op_index(argument)),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    );
                    rt::object!(
                        done = Label::<LabelBase<false, Word64>>::construct_value_numbering_reducer(
                            self.p(),
                            LabelBaseLikelyness::Unknown,
                            SourceLocation::current_if_debug()
                        )
                    );
                    // Check if the value is null.
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .control_flow_helper_goto_if(
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .tagged_equal(
                                V::<MaybeObject>::from_op_index(argument),
                                V::<MaybeObject>::from_v_null(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                    )
                                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                                ),
                            ),
                            BranchHint::False,
                        ),
                        done,
                        Ptr::to(&mut TupleWord64::from_i32(0)),
                    );
                    // Check that the value is a JSExternalObject.
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .tagged_equal(
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                    )
                                    .load_map_field(V::from_op_index(argument), SharedFlag::new(false))
                                ),
                                V::from_v_map(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                    )
                                    .load_root::<{ RootIndex::ExternalMap as u16 }, Map>()
                                )
                            ),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    );
                    goto_2!(
                        self,
                        done,
                        rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                        )
                        .load_field::<Word64>(
                            V::<Object>::from_v_heap_object(V::cast_op_index(argument)),
                            Ptr::to(&mut AccessBuilder::for_js_external_object_value())
                        ),
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    );
                    let result = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .control_flow_helper_bind(done, SourceLocation::current_if_debug())
                    .parts()
                    .1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    goto_if!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .object_is_smi(V::from_op_index(argument)),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    );
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_map_field(V::from_v_heap_object(argument_obj), SharedFlag::new(false));
                    let instance_type = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_instance_type_field(map);
                    let encoding = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_bitwise_and(
                        ConstOrV::from_v(instance_type),
                        <ConstOrV<Word32, u32>>::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK),
                    );
                    goto_if_not!(
                        self,
                        ConditionWithHint::new(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(encoding),
                                <ConstOrV<Word32, u32>>::new(SEQ_ONE_BYTE_STRING_TAG)
                            ),
                            BranchHint::None
                        ),
                        handle_error,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    );
                    let length_in_bytes = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_field::<Word64>(
                        V::from_v_heap_object(argument_obj),
                        Ptr::to(&mut AccessBuilder::for_string_length()),
                    );
                    let data_ptr = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .get_element_start_pointer(
                        argument_obj,
                        Ptr::to(&mut AccessBuilder::for_seq_one_byte_string_character()),
                    );
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot = rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .stack_slot(size, align, false)
                    .base;
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .store_off_heap(stack_slot, data_ptr.base, MemoryRepresentation::uint_ptr(), 0);
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .store_off_heap(
                        stack_slot,
                        length_in_bytes.base,
                        MemoryRepresentation::uint32(),
                        size_of::<usize>() as i32,
                    );
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn build_allocate_js_external_object(&self, pointer: V<Word64>) -> V<HeapObject> {
        rt::object!(
            done = Label::<LabelBase<false, HeapObject>>::construct_value_numbering_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if the pointer is a null pointer.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .control_flow_helper_goto_if(
                ConditionWithHint::new(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_ptr_equal(ConstOrV::from_v(pointer), ConstOrV::<Word64, usize, optional_2<usize>>::new(0)),
                    BranchHint::None,
                ),
                done,
                Ptr::to(&mut TupleV::<V<HeapObject>>::from_value_2::<_, Null>(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_root::<{ RootIndex::NullValue as u16 }, Null>(),
                )),
            );
        let mut external = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .allocate::<HeapObject>(
            ConstOrV::<Word64, usize, optional_2<usize>>::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                external.p(),
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                V::from_v_map(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .load_root::<{ RootIndex::ExternalMap as u16 }, Map>(),
                ),
            );
        let empty_fixed_array = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .load_root::<{ RootIndex::EmptyFixedArray as u16 }, FixedArray>();
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                external.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
                V::from_v_fixed_array(empty_fixed_array),
            );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                external.p(),
                Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                V::from_v_fixed_array(empty_fixed_array),
            );
        let isolate_ptr = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .external_constant(ExternalReference::isolate_address());
        let builder = SignatureBuilder::<MachineSignature, MachineType>::new(self.asm().graph_zone(), 1, 2);
        builder.add_return(MachineType::Uint32());
        builder.add_param(MachineType::Pointer());
        builder.add_param(MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .external_constant(ExternalReference::allocate_and_initialize_young_external_pointer_table_entry());
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            self.asm().graph_zone(),
            builder.get(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .call(
            V::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list::of(&[isolate_ptr, pointer.base]),
            TSCallDescriptor::create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                self.asm().graph_zone(),
                Ptr::null(),
            ),
            OpEffects::new().can_call_anything(),
        )
        .base;
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer)
            .initialize_field_field_access(
                external.p(),
                Ptr::to(&mut AccessBuilder::for_js_external_object_pointer_handle()),
                V::from_op_index(handle),
            );
        goto!(
            self,
            done,
            rt::base_after!(
                self.asm(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .finish_initialization::<HeapObject>(external.p()),
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result
    }
}

rt::forward!(FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>> as Asm<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>: asm(&self) -> Ptr<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer> = Self::asm);
rt::forward!(FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> = Self::asm);

pub trait Asm<T>: Sized {
    unsafe fn asm(&self) -> Ptr<T>;
}

pub trait Construct<T, Reducer>: Sized {
    unsafe fn construct(&self, reducer: Ptr<Reducer>, likelyness: LabelBaseLikelyness, l: SourceLocation);
}

pub trait BuildAllocateJsExternalObject: Sized {
    unsafe fn build_allocate_js_external_object(&self, pointer: V<Word64>) -> V<HeapObject>;
}

rt::forward!(FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>> as BuildAllocateJsExternalObject: build_allocate_js_external_object(&self, pointer: V<Word64>) -> V<HeapObject> = Self::build_allocate_js_external_object);
rt::forward!(FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> as BuildAllocateJsExternalObject: build_allocate_js_external_object(&self, pointer: V<Word64>) -> V<HeapObject> = Self::build_allocate_js_external_object);
