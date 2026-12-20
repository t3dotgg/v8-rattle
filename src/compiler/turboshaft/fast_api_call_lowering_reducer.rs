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
use crate::lib::tuple::{TupleBoolV, TupleConstOrV, TupleV, tuple_0};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::{List1, List1MachineLoweringReducer};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{MachineSignature, SignatureBuilder};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, MAX_SAFE_INTEGER, MIN_SAFE_INTEGER, StubCallMode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    Asm_3, AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, Bind, BitcastHeapObjectToWordPtr, BitcastTaggedToWordPtr,
    BranchAndBind, Call, ConditionWithHint, CurrentBlock, Data, EmitProjectionReducer, ExternalConstant,
    GeneratingUnreachableOperations, Goto, GraphEmitter, GraphZone, HeapConstant, InputGraph, Label, LabelBase,
    LabelBaseLikelyness, LabelBase_2, Load, LoadExternalPointer, LoadInstanceTypeField, LoadMapField, LoadRootRegister,
    NewBlock, ObjectIs, PhiOpIndex, ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableFloatUnary,
    ReduceIfReachableWordBinop, ReducePhi, ReduceProjection, ReduceSelect, ReducerBase, Resolve, StackBottom, Store,
    Word32Constant,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{BuiltinCallDescriptorDescriptor, WasmPropagateException};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_not_3;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, CallTarget, ConstOrV, Float, Float32, LazyFrameState, OpIndex, OptionalV, Tuple, V, Word32, Word64,
    WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOpKind, OpEffects, Operation, TSCallDescriptor, TryChangeOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::runtime_call_descriptors::PropagateException;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAllocateContinuation, ReduceCallContinuation, ReduceConstantContinuation, ReduceOperationWith2Args,
    ReduceOperationWith3ArgsI32, ReduceOperationWith3ArgsWord64, ReduceOperationWith4ArgsOpIndex,
    ReduceOperationWith5ArgsCallTarget, ReduceStackSlotContinuation, ReduceTryChangeContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::tuple::TupleBool;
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
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler::{FloatIs, ReduceIfReachableShift};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::Word;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer<Next> {
    pub base: Next,
}

impl<T: Copy> FastApiCallLoweringReducer<VariableReducer<T>> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy>(this: *mut Self)
    where
        T: Construct<V, W, V, (), (), (), (), (), (), ()>,
        U: PhaseZone + InputGraph,
    {
        VariableReducer::<T>::construct::<U, (), (), V, W, (), V, (), (), ()>(this as *mut VariableReducer<T>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        VariableReducer::<T>::destroy(this as *mut VariableReducer<T>);
    }

    #[inline]
    pub unsafe fn asm<U: Copy>(this: *mut Self) -> *mut U {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut U
    }

    #[inline]
    pub unsafe fn checked<const N: usize, U: Copy, V: Copy>(
        this: *mut Self,
        result: index::V<Tuple<WordWithBits<N>, Word32>>,
        otherwise: *mut Label<LabelBase_2<false>>,
    ) -> index::V<WordWithBits<N>>
    where
        U: GeneratingUnreachableOperations + ReduceProjection + CurrentBlock + NewBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + Projection<Tuple<WordWithBits<N>, Word32>, N, 0>,
    {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::projection::<
            Tuple<WordWithBits<N>, Word32>,
            1,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result);
        goto_if_not_3!(
            this,
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<Word32, u32>::from_v(result_state),
                    ConstOrV::<Word32, u32>::new(TryChangeOp::SUCCESS_VALUE)
                ),
                BranchHint::None
            ),
            otherwise
        );
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Projection<
            Tuple<WordWithBits<N>, Word32>,
            N,
            0,
        >>::projection(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn adapt_fast_call_argument<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label<LabelBase_2<false>>,
    ) -> OpIndex
    where
        U: GeneratingUnreachableOperations + ReduceProjection + CurrentBlock + NewBlock + Get + Data + Bind,
        EmitProjectionReducer<W>: ReduceOperationWith4ArgsOpIndex<index::V<Float>, ReduceTryChangeContinuation<W>, X, Y, Z, (), (), ()>
            + ReduceOperationWith3ArgsI32<ReduceStackSlotContinuation<W>, X, Y, Z, Y, (), ()>
            + ReduceOperationWith2Args<Float64, ReduceConstantContinuation<W>, Y, X>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, Y, X>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: BranchAndBind
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + Resolve<Word32, u32>
            + Goto
            + ReduceIfReachableComparison<index::V<index::Float64>, FloatRepresentation>
            + Resolve<index::Float64, f64>
            + ReduceIfReachableFloatUnary<64, index::V<index::Float64>, T2_2, T2_3, (), (), (), ()>
            + FloatIs<T2_2, T2_3>
            + ReduceIfReachableChange<index::Float64, FloatRepresentation, WordRepresentation, index::V<index::Float64>>
            + BitcastTaggedToWordPtr<T2_2, T2_3, (), (), (), ()>
            + ReduceIfReachableChange<index::Float64, FloatRepresentation, FloatRepresentation, index::V<index::Float64>>
            + ObjectIs
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + HeapConstant<Null>
            + LoadRootRegister
            + LoadMapField
            + HeapConstant<Map>
            + LoadExternalPointer<T2_2, T2_3, (), (), (), ()>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + LoadInstanceTypeField
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + BitcastHeapObjectToWordPtr
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>
            + Resolve<Word64, usize>
            + Load
            + PhiOpIndex<(), (), ()>
            + Store,
        SelectLoweringReducer<T2>: ReduceSelect<(), (), (), (), ()>,
    {
        let flags = arg_type.get_flags() as u8;
        if (flags as i32 & CTypeInfoFlags::EnforceRangeBit as i32) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::try_truncate_float64_to_int32::<W, EmitProjectionReducer<W>, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<index::Float64>::from_op_index(argument));
                    Self::checked::<32, U, V>(this, result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::try_truncate_float64_to_uint32::<W, EmitProjectionReducer<W>, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<index::Float64>::from_op_index(argument));
                    Self::checked::<32, U, V>(this, result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::try_truncate_float64_to_int64::<W, EmitProjectionReducer<W>, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<index::Float64>::from_op_index(argument));
                    Self::checked::<64, U, V>(this, result, handle_error).base
                }
                c_type_info_type::UINT64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::try_truncate_float64_to_uint64::<W, EmitProjectionReducer<W>, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<index::Float64>::from_op_index(argument));
                    Self::checked::<64, U, V>(this, result, handle_error).base
                }
                _ => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), handle_error, rt::zeroed!(tuple_0)
                    );
                    argument
                }
            }
        } else if (flags as i32 & CTypeInfoFlags::ClampBit as i32) != 0 {
            Self::clamp_fast_call_argument::<U, V, T2, T2_2, T2_3, W, Y, X>(
                this,
                index::V::<index::Float64>::from_op_index(argument),
                arg_type.get_type(),
            )
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::adapt_local_argument::<
                        W,
                        X,
                        Y,
                        Z,
                        T2_2,
                        T2_3,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        index::V::<Object>::from_op_index(argument),
                    )
                    .base
                }
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq(
                        (*Operation::outputs_rep(<U as Get>::get(Self::asm::<U>(this), argument)).index(0)).base,
                        RegisterRepresentation::float32().base,
                    ) {
                        if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                            goto_if_not_3!(this, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_is_finite::<T2_2, T2_3>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<Float32>::from_op_index(argument)), BranchHint::None), handle_error);
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<index::Float64, f64>::from_op_index(argument));
                    if (flags as i32 & CTypeInfoFlags::IsRestrictedBit as i32) != 0 {
                        goto_if_not_3!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_is_finite::<
                                    T2_2,
                                    T2_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result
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
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_is_finite::<
                                    T2_2,
                                    T2_3,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    index::V::<index::Float64>::from_op_index(argument)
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                index::V::<Object>::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    rt::object!(
                        Label<LabelBase<false, Word64>>,
                        done = Label::<LabelBase<false, Word64>>::construct::<
                            FastApiCallLoweringReducer<VariableReducer<T>>,
                            U,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if the value is null.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
                        LabelBase<false, Word64>,
                        *const TupleConstOrV<ConstOrV<Word64, usize>>,
                        TupleV<index::V<Word64>>,
                        TupleConstOrV<ConstOrV<Word64, usize>>,
                        (),
                        (),
                        (),
                        (),
                        V,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                index::V::<MaybeObject>::from_op_index(argument),
                                index::V::<MaybeObject>::from_v::<Null>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                                >::load_root::<
                                    Null,
                                    { RootIndex::NullValue as u16 },
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                )),
                            ),
                            BranchHint::False,
                        ),
                        done,
                        &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0),
                    );
                    // Check that the value is a JSExternalObject.
                    goto_if_not_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::tagged_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                index::V::<MaybeObject>::from_v::<Map>(<AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                                > as LoadMapField>::load_map_field(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    index::V::<Object>::from_op_index(argument),
                                    SharedFlag::new(false)
                                )),
                                index::V::<MaybeObject>::from_v::<Map>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                                >::load_root::<
                                    Map,
                                    { RootIndex::ExternalMap as u16 },
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this))
                                ))
                            ),
                            BranchHint::None
                        ),
                        handle_error
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto::<
                        LabelBase<false, Word64>,
                        *const TupleConstOrV<ConstOrV<Word64, usize>>,
                        TupleV<index::V<Word64>>,
                        TupleConstOrV<ConstOrV<Word64, usize>>,
                        (),
                        (),
                        (),
                        (),
                        V,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        done,
                        &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                        >::load_field::<Word64, T2_2, T2_3, (), (), (), ()>(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            index::V::<Object>::from_v::<HeapObject>(index::V::<HeapObject>::cast_op_index(argument)),
                            &AccessBuilder::for_js_external_object_value(),
                        )),
                    );
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_bind::<LabelBase<false, Word64>, TupleBoolV<index::V<Word64>>, V, ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), done, SourceLocation::current_if_debug()).parts().1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
                        LabelBase_2<false>,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                index::V::<Object>::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    let argument_obj = index::V::<HeapObject>::cast_op_index(argument);
                    let map = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadMapField>::load_map_field(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<Object>::from_v::<HeapObject>(argument_obj), SharedFlag::new(false));
                    let instance_type = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as LoadInstanceTypeField>::load_instance_type_field(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), map);
                    let encoding =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::<Word32, u32>::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK),
                        );
                    goto_if_not_3!(
                        this,
                        ConditionWithHint::new(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                ConstOrV::<Word32, u32>::from_v(encoding),
                                ConstOrV::<Word32, u32>::new(SEQ_ONE_BYTE_STRING_TAG)
                            ),
                            BranchHint::None
                        ),
                        handle_error
                    );
                    let length_in_bytes =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_field::<
                            Word64,
                            T2_2,
                            T2_3,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            index::V::<Object>::from_v::<HeapObject>(argument_obj),
                            &AccessBuilder::for_string_length(),
                        );
                    let data_ptr =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::get_element_start_pointer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            argument_obj,
                            &AccessBuilder::for_seq_one_byte_string_character(),
                        );
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::stack_slot::<
                            W,
                            EmitProjectionReducer<W>,
                            X,
                            Y,
                            Z,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), size, align, false
                        )
                        .base;
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        stack_slot,
                        data_ptr.base,
                        MemoryRepresentation::uint_ptr(),
                        0,
                    );
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn clamp_fast_call_argument<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        argument: index::V<index::Float64>,
        scalar_type: CTypeInfoType,
    ) -> OpIndex
    where
        U: GeneratingUnreachableOperations + NewBlock + CurrentBlock + Bind,
        SelectLoweringReducer<W>: ReduceSelect<(), (), (), (), ()>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableComparison<index::V<index::Float64>, FloatRepresentation>
            + Resolve<index::Float64, f64>
            + ReduceIfReachableFloatUnary<64, index::V<index::Float64>, X, Y, (), (), (), ()>
            + FloatIs<X, Y>
            + Goto
            + ReduceIfReachableChange<index::Float64, FloatRepresentation, WordRepresentation, index::V<index::Float64>>
            + BranchAndBind
            + PhiOpIndex<(), (), ()>,
        EmitProjectionReducer<Z>: ReduceOperationWith2Args<Float64, ReduceConstantContinuation<Z>, T2, T2_2>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<Z>, T2, T2_2>,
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
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::conditional::<W, Z, T2, T2_2>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ConstOrV::<Word32, u32>::from_v(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<index::Float64, f64>::new(min),
                    ConstOrV::<index::Float64, f64>::from_v(argument),
                ),
            ),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::conditional::<W, Z, T2, T2_2>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ConstOrV::<Word32, u32>::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        ConstOrV::<index::Float64, f64>::from_v(argument),
                        ConstOrV::<index::Float64, f64>::new(max),
                    ),
                ),
                argument,
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64_2::<
                    Z,
                    EmitProjectionReducer<Z>,
                    T2,
                    T2_2,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), max),
                BranchHint::None,
            ),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64_2::<
                Z,
                EmitProjectionReducer<Z>,
                T2,
                T2_2,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), min),
            BranchHint::None,
        );
        rt::object!(
            Label<LabelBase<false, index::Float64>>,
            done = Label::<LabelBase<false, index::Float64>>::construct::<
                FastApiCallLoweringReducer<VariableReducer<T>>,
                U,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_round_ties_even::<
            X,
            Y,
            Z,
            EmitProjectionReducer<Z>,
            T2,
            T2_2,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ConstOrV::<index::Float64, f64>::from_v(clamped),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
            LabelBase<false, index::Float64>,
            *const TupleConstOrV<ConstOrV<index::Float64, f64>>,
            TupleV<index::V<index::Float64>>,
            TupleConstOrV<ConstOrV<index::Float64, f64>>,
            (),
            (),
            (),
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_is_nan::<X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    rounded,
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<index::Float64, f64>>::new_2(0.0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto::<
            LabelBase<false, index::Float64>,
            *const TupleConstOrV<ConstOrV<index::Float64, f64>>,
            TupleV<index::V<index::Float64>>,
            TupleConstOrV<ConstOrV<index::Float64, f64>>,
            (),
            (),
            (),
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            done,
            &TupleConstOrV::<ConstOrV<index::Float64, f64>>::new(rounded),
        );
        let rounded_result =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_bind::<
                LabelBase<false, index::Float64>,
                TupleBoolV<index::V<index::Float64>>,
                V,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        match scalar_type {
            c_type_info_type::INT32 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::reversible_float64_to_int32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<index::Float64, f64>::from_v(rounded_result),
                )
                .base
            }
            c_type_info_type::UINT32 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::reversible_float64_to_uint32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<index::Float64, f64>::from_v(rounded_result),
                )
                .base
            }
            c_type_info_type::INT64 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::reversible_float64_to_int64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<index::Float64, f64>::from_v(rounded_result),
                )
                .base
            }
            c_type_info_type::UINT64 => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::reversible_float64_to_uint64::<
                    Z,
                    EmitProjectionReducer<Z>,
                    T2,
                    T2_2,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<index::Float64, f64>::from_v(rounded_result),
                )
                .base
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn default_return_value<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
    ) -> index::V<Any>
    where
        U: Data + GeneratingUnreachableOperations,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            HeapConstant<Undefined> + LoadRootRegister + Word32Constant + Load,
        EmitProjectionReducer<W>: ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<Float64, ReduceConstantContinuation<W>, X, Y>
            + ReduceOperationWith2Args<boxed_float::Float32, ReduceConstantContinuation<W>, X, Y>,
    {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => {
                return index::V::<Any>::from_v::<Undefined>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ));
            }
            c_type_info_type::BOOL | c_type_info_type::INT32 | c_type_info_type::UINT32 => {
                return index::V::<Any>::from_v::<Word32>(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    0,
                ));
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_v::<Word64>(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                    >::word64_constant_isize::<W, X, Y>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        0,
                    ));
                }
                return index::V::from_v::<index::Float64>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::float64_constant_f64_2::<W, EmitProjectionReducer<W>, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    0.0,
                ));
            }
            c_type_info_type::FLOAT32 => {
                return index::V::<Any>::from_v::<Float32>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::float32_constant_f32_2::<W, EmitProjectionReducer<W>, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    0.0,
                ));
            }
            c_type_info_type::FLOAT64 => {
                return index::V::<Any>::from_v::<index::Float64>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::float64_constant_f64_2::<
                    W,
                    EmitProjectionReducer<W>,
                    X,
                    Y,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    0.0,
                ));
            }
            c_type_info_type::POINTER => {
                return index::V::<Any>::from_v::<Undefined>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn convert_return_value<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
        result: OpIndex,
    ) -> index::V<Any>
    where
        U: Data + NewBlock + GeneratingUnreachableOperations + GraphZone + CurrentBlock + Bind,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: HeapConstant<Undefined>
            + LoadRootRegister
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + Resolve<Word32, u32>
            + ReduceIfReachableChange<Word64, WordRepresentation, FloatRepresentation, index::V<Word64>>
            + Resolve<Word64, usize>
            + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
            + HeapConstant<Null>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Store
            + HeapConstant<Map>
            + HeapConstant<FixedArray>
            + Call<AnyOrNone>
            + Goto
            + BranchAndBind
            + Load,
        EmitProjectionReducer<W>: ReduceOperationWith3ArgsWord64<index::V<Word64>, ReduceAllocateContinuation<W>, X, Y, Z, Y, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, Y, X>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<W>, Y, X>,
        RequiredOptimizationReducer<T2>: ReducePhi<(), ()>,
    {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => {
                return index::V::<Any>::from_v::<Undefined>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::load_root::<Undefined, { RootIndex::UndefinedValue as u16 }>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ));
            }
            c_type_info_type::BOOL => {
                return index::V::<Any>::from_v::<Word32>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<Word32, u32>::from_op_index(result),
                    ConstOrV::<Word32, u32>::new(0xFF),
                ));
            }
            c_type_info_type::INT32
            | c_type_info_type::UINT32
            | c_type_info_type::FLOAT32
            | c_type_info_type::FLOAT64 => return index::V::<Any>::from_op_index(result),
            c_type_info_type::INT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                return index::V::from_v::<index::Float64>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::change_int64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<Word64, usize>::from_op_index(result),
                ));
            }
            c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                return index::V::from_v::<index::Float64>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                >::change_uint64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<Word64, usize>::from_op_index(result),
                ));
            }
            c_type_info_type::POINTER => {
                return index::V::<Any>::from_v::<HeapObject>(Self::build_allocate_js_external_object::<
                    U,
                    V,
                    W,
                    X,
                    Y,
                    Z,
                    T2,
                >(
                    this, index::V::<Word64>::from_op_index(result)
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn build_allocate_js_external_object<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        pointer: index::V<Word64>,
    ) -> index::V<HeapObject>
    where
        U: NewBlock + Data + GeneratingUnreachableOperations + GraphZone + CurrentBlock + Bind,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>
            + Resolve<Word64, usize>
            + HeapConstant<Null>
            + LoadRootRegister
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Resolve<Word32, u32>
            + Store
            + HeapConstant<Map>
            + HeapConstant<FixedArray>
            + Call<AnyOrNone>
            + Goto
            + BranchAndBind
            + Load,
        EmitProjectionReducer<W>: ReduceOperationWith3ArgsWord64<index::V<Word64>, ReduceAllocateContinuation<W>, X, Y, Z, Y, (), ()>
            + ReduceOperationWith2Args<usize, ReduceConstantContinuation<W>, Y, X>
            + ReduceOperationWith2Args<ExternalReference, ReduceConstantContinuation<W>, Y, X>,
        RequiredOptimizationReducer<T2>: ReducePhi<(), ()>,
    {
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            done = Label::<LabelBase<false, HeapObject>>::construct::<FastApiCallLoweringReducer<VariableReducer<T>>, U>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Check if the pointer is a null pointer.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
            LabelBase<false, HeapObject>,
            *const TupleV<index::V<HeapObject>>,
            TupleV<index::V<HeapObject>>,
            TupleV<index::V<HeapObject>>,
            (),
            (),
            (),
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ConditionWithHint::new(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_ptr_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    ConstOrV::<Word64, usize>::from_v(pointer),
                    ConstOrV::<Word64, usize>::new(0),
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::<index::V<HeapObject>>::from_u_2::<index::V<Null>, Null>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            >::load_root::<
                Null,
                { RootIndex::NullValue as u16 },
            >(rt::base_after::<
                AssemblerData,
                _,
                _,
            >(
                Self::asm::<
                U,
            >(
                this
            )
            ))),
        );
        let mut external = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::allocate::<
            HeapObject,
            W,
            EmitProjectionReducer<W>,
            X,
            Y,
            Z,
            Y,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ConstOrV::<Word64, usize>::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::initialize_field_field_access::<HeapObject>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            &raw mut external,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            index::V::<Any>::from_v::<Map>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root::<
                    Map,
                    { RootIndex::ExternalMap as u16 },
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this))),
            ),
        );
        let empty_fixed_array = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root::<
            FixedArray,
            { RootIndex::EmptyFixedArray as u16 },
        >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::initialize_field_field_access::<HeapObject>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_properties_or_hash(),
            index::V::<Any>::from_v::<FixedArray>(empty_fixed_array),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::initialize_field_field_access::<HeapObject>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_elements(),
            index::V::<Any>::from_v::<FixedArray>(empty_fixed_array),
        );
        let isolate_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::external_constant::<
            W,
            EmitProjectionReducer<W>,
            Y,
            X,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            ExternalReference::isolate_address(),
        );
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            <U as GraphZone>::graph_zone(Self::asm::<U>(this)),
            1,
            2,
        );
        SignatureBuilder::<MachineSignature, MachineType>::add_return(&raw mut builder, MachineType::Uint32());
        SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
        SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::external_constant::<
                W,
                EmitProjectionReducer<W>,
                Y,
                X,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
            );
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            <U as GraphZone>::graph_zone(Self::asm::<U>(this)),
            SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            index::V::<CallTarget>::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list::of(&[isolate_ptr, pointer.base]),
            TSCallDescriptor::create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                <U as GraphZone>::graph_zone(Self::asm::<U>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            ),
            OpEffects::new().can_call_anything(),
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::initialize_field_field_access::<HeapObject>(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            &raw mut external,
            &AccessBuilder::for_js_external_object_pointer_handle(),
            index::V::<Any>::from_op_index(handle),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto::<
            LabelBase<false, HeapObject>,
            *const TupleV<index::V<HeapObject>>,
            TupleV<index::V<HeapObject>>,
            TupleV<index::V<HeapObject>>,
            (),
            (),
            (),
            (),
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            done,
            &TupleV::<index::V<HeapObject>>::from_u(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::finish_initialization::<HeapObject>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    &raw mut external,
                ),
            ),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_bind::<
                LabelBase<false, HeapObject>,
                TupleBoolV<index::V<HeapObject>>,
                V,
                T2,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), done, SourceLocation::current_if_debug()
            )
            .parts()
            .1;
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn wrap_fast_call<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: index::V<LazyFrameState>,
        context: index::V<Context>,
        arguments: ConstVector<OpIndex>,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ExternalConstant<Z, T2, (), ()> + BitcastHeapObjectToWordPtr + IntPtrConstant + Store,
        U: GeneratingUnreachableOperations,
        EmitProjectionReducer<W>:
            ReduceOperationWith5ArgsCallTarget<ConstVector<OpIndex>, ReduceCallContinuation<W>, X, Y>,
    {
        // CPU profiler support.
        let target_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::isolate_field::<Z, T2, (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                IsolateFieldId::FastApiCallTarget,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            target_address,
            callee,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        let context_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::isolate_field::<Z, T2, (), ()>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                IsolateFieldId::Context,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), context_address, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::<HeapObject>::from_v::<Context>(context)).base, MemoryRepresentation::uint_ptr(), 0);
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::call_lazy_frame_state::<
            AnyOrNone,
            W,
            EmitProjectionReducer<W>,
            X,
            Y,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            index::V::<CallTarget>::from_op_index(callee),
            OptionalV::<LazyFrameState>::from_v(frame_state),
            arguments,
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
            target_address,
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as IntPtrConstant>::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                0,
            )
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        result
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Construct<U, V, W, (), (), (), (), (), (), ()>
    for FastApiCallLoweringReducer<VariableReducer<T>>
where
    T: Construct<V, W, V, (), (), (), (), (), (), ()>,
    U: PhaseZone + InputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        FastApiCallLoweringReducer::<VariableReducer<T>>::construct::<U, V, W>(this)
    }
}

impl<T: Copy> Destroy for FastApiCallLoweringReducer<VariableReducer<T>>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FastApiCallLoweringReducer::<VariableReducer<T>>::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl
    FastApiCallLoweringReducer<
        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>,
    >
{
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
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::data(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
        );
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).argument_count() as i32;
        rt::object!(
            Label<LabelBase_2<false>>,
            handle_error = Label::<LabelBase_2<false>>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let result = VariableReducer::<
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
        >::new_variable(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            RegisterRepresentation::from_c_type_info(
                *CFunctionInfo::return_info(c_signature),
                (*c_signature).get_int64_representation(),
            )
            .base,
        );
        let callee = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL),
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            <SmallVector<OpIndex, 16>>::push_back(
                args,
                Self::adapt_fast_call_argument::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                    (),
                    DataViewLoweringReducer<
                        FastApiCallLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                >(this, *arguments.index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::generating_unreachable_operations(Self::asm::<
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
        >(
            this
        )) {
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder::<MachineSignature, MachineType>::add_return(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot::<
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    size,
                    align,
                    false,
                )
                .base;
                // isolate
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    stack_slot,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        ExternalReference::isolate_address(),
                    ),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::adapt_local_argument::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        (),
                        (),
                        (),
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        data_argument,
                    )
                    .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                <SmallVector<OpIndex, 16>>::push_back(args, stack_slot);
                SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::wrap_fast_call::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                trigger_exception =
                    Label::<LabelBase_2<false>>::construct::<
                        FastApiCallLoweringReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                >,
                            >,
                        >,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let exception = V::<Object>::from_op_index(
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        IsolateFieldId::Exception,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        V::<MaybeObject>::from_v::<Object>(exception),
                        V::<MaybeObject>::from_v::<TheHole>(
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                                TheHole,
                                { RootIndex::TheHoleValue as u16 },
                            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                            >(
                                this
                            ))),
                        ),
                    ),
                    BranchHint::True,
                ),
                trigger_exception,
                rt::zeroed!(tuple_0),
            );
            let fast_call_result = Self::convert_return_value::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                (),
                (),
                (),
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >(this, c_signature, c_call_result);
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                result,
                fast_call_result.base,
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                trigger_exception,
                SourceLocation::current_if_debug(),
            )
            .parts();
            if frame_state.base.valid() {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_runtime_lazy_frame_state_no_arguments::<Object, { PropagateException::FUNCTION as i32 }, PropagateException, AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &NoArguments { _empty: 0 }, LazyDeoptOnThrow::new(false));
            } else {
                let propagate_exception_builtin =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(this)),
                        Smi::from_int(WasmPropagateException::FUNCTION),
                    )
                    .base;
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    >(this)),
                    V::<CallTarget>::from_op_index(propagate_exception_builtin),
                    OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                    ConstVector::<OpIndex>::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create(
                        StubCallMode::CallBuiltinPointer,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm::<
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(
                            this
                        )),
                        LazyDeoptOnThrow::new(false),
                        false,
                    ),
                    WasmPropagateException::EFFECTS,
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)));
        }
        let is_bound_147 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                handle_error,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_147 {
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                result,
                Self::default_return_value::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                >(this, c_signature)
                .base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE),
            );
        }
        let state = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::make_tuple_op_index::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this)),
            state.base,
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                >(this)),
                result,
            ),
        )
        .base
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> {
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
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this)),
        );
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).argument_count() as i32;
        rt::object!(
            Label<LabelBase_2<false>>,
            handle_error = Label::<LabelBase_2<false>>::construct::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        rt::object!(
            Label<LabelBase<false, Word32>>,
            done = Label::<LabelBase<false, Word32>>::construct::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_variable(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            RegisterRepresentation::from_c_type_info(
                *CFunctionInfo::return_info(c_signature),
                (*c_signature).get_int64_representation(),
            )
            .base,
        );
        let callee = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL),
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            <SmallVector<OpIndex, 16>>::push_back(
                args,
                Self::adapt_fast_call_argument::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    >,
                    (),
                    (),
                >(this, *arguments.index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::generating_unreachable_operations(Self::asm::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >(this))
        {
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder::<MachineSignature, MachineType>::add_return(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::stack_slot::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    ReducerBase<
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    size,
                    align,
                    false,
                )
                .base;
                // isolate
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    stack_slot,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        ExternalReference::isolate_address(),
                    ),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::adapt_local_argument::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                        ReducerBase<
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        data_argument,
                    )
                    .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                <SmallVector<OpIndex, 16>>::push_back(args, stack_slot);
                SignatureBuilder::<MachineSignature, MachineType>::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    SignatureBuilder::<MachineSignature, MachineType>::get(&raw const builder),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::wrap_fast_call::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                (),
                (),
            >(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                vector_of::<SmallVector<OpIndex, 16>, OpIndex>(args).to_op_index_vector(),
            );
            rt::object!(
                Label<LabelBase_2<false>>,
                trigger_exception =
                    Label::<LabelBase_2<false>>::construct::<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
            );
            let exception =
                V::<Object>::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::isolate_field::<(), (), (), ()>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        IsolateFieldId::Exception,
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ));
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if_not::<
                LabelBase_2<false>,
                tuple_0,
                tuple_0,
                tuple_0,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                ConditionWithHint::new(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        V::<MaybeObject>::from_v::<Object>(exception),
                        V::<MaybeObject>::from_v::<TheHole>(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root::<
                                TheHole,
                                { RootIndex::TheHoleValue as u16 },
                            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(
                                this
                            ))),
                        ),
                    ),
                    BranchHint::True,
                ),
                trigger_exception,
                rt::zeroed!(tuple_0),
            );
            let fast_call_result = Self::convert_return_value::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
                WasmLoweringReducer<StringEscapeAnalysisReducer>,
            >(this, c_signature, c_call_result);
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                result,
                fast_call_result.base,
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                trigger_exception,
                SourceLocation::current_if_debug(),
            )
            .parts();
            if frame_state.base.valid() {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_lazy_frame_state_no_arguments::<Object, { PropagateException::FUNCTION as i32 }, PropagateException, (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), OptionalV::<LazyFrameState>::from_v(frame_state), context, &NoArguments { _empty: 0 }, LazyDeoptOnThrow::new(false));
            } else {
                let propagate_exception_builtin =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        Smi::from_int(WasmPropagateException::FUNCTION),
                    )
                    .base;
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    V::<CallTarget>::from_op_index(propagate_exception_builtin),
                    OptionalV::<LazyFrameState>::from_index_op_index(OpIndex::invalid()),
                    ConstVector::<OpIndex>::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create(
                        StubCallMode::CallBuiltinPointer,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this
                        )),
                        LazyDeoptOnThrow::new(false),
                        false,
                    ),
                    WasmPropagateException::EFFECTS,
                );
            }
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::unreachable::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this)));
        }
        let is_bound_147 =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                LabelBase_2<false>,
                TupleBool,
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                handle_error,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .0;
        if is_bound_147 {
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                result,
                Self::default_return_value::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this, c_signature)
                .base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                LabelBase<false, Word32>,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                (),
                (),
                (),
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE),
            );
        }
        let state = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            LabelBase<false, Word32>,
            TupleBoolV<V<Word32>>,
            List1MachineLoweringReducer,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            done,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::make_tuple_op_index::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(
                Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this),
            ),
            state.base,
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                result,
            ),
        )
        .base
    }
}

impl<U: Copy, T: Copy> Asm_3<U> for FastApiCallLoweringReducer<VariableReducer<T>> {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut U { FastApiCallLoweringReducer::<VariableReducer<T>>::asm::<U>(this) }
}

pub trait Projection<T, const N: usize, const INDEX: u16>: Sized {
    unsafe fn projection(this: *mut Self, tuple: V<T>) -> V<WordWithBits<N>>;
}

pub trait IntPtrConstant: Sized {
    unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> V<Word64>;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/fast_api_call_lowering_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
