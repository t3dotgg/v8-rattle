// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-api-call-lowering-reducer.h

use std::ptr;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, CTypeInfoType, FastApiCallbackOptions, FastOneByteString, Int64Representation,
    c_type_info_flags, c_type_info_type,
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
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    Asm, AssemblerData, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, AssemblerOpInterface,
    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, Bind, BitcastHeapObjectToWordPtr, BranchAndBind,
    ConditionWithHint, CurrentBlock, Data, EmitProjectionReducer, ExternalConstant, Float64Constant,
    GeneratingUnreachableOperations, Goto, GraphEmitter, HasRep_2, HeapConstant, InputGraph, Label, LabelBase,
    LabelBaseLikelyness, LabelBase_2, Load, LoadRootRegister, NewBlock, OutputGraph, Phi, ReduceCall,
    ReduceIfReachableChange, ReduceIfReachableFloatUnary, ReduceProjection, ReduceSelect, ReduceWith2Args, ReducerBase,
    Resolve, StackBottom, Store, Word32Constant, Word32ConstantI32, Word32Equal, WrapInTupleIfNeeded,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{BuiltinCallDescriptorDescriptor, WasmPropagateException};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_not;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, Float64, LazyFrameState, OpIndex, OptionalV, Tuple, V, Word32, Word32Pair, Word64,
    WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ConstantOp, ConstantOpKind, FastApiCallOp, FastApiCallParameters, LoadExternalPointerOp, LoadOpKind,
    OpEffects, Operation, TSCallDescriptor, TaggedBitcastOp, TryChangeOp, UnreachableOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::PropagateException;
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceConstantContinuation, UniformReducerAdapter};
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
use crate::src::utils::boxed_float::Float32;
use rt::offset_of;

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
    pub unsafe fn checked<const N: usize, U: Copy, V: Copy>(
        this: *mut Self,
        result: index::V<Tuple<WordWithBits<N>, Word32>>,
        otherwise: *mut Label<LabelBase_2<false>>,
    ) -> index::V<WordWithBits<N>>
    where
        U: GeneratingUnreachableOperations + ReduceProjection + CurrentBlock + NewBlock,
        Self: Asm<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: BranchAndBind + Word32Equal,
        index::V<WordWithBits<N>>: HasRep_2,
    {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::projection::<
            1,
            Tuple<WordWithBits<N>, Word32>,
            32,
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), result);
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if_not::<
            _,
            tuple_0,
            tuple_0,
            tuple_0,
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            ConditionWithHint::new(
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Equal>::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(result_state),
                    ConstOrV::<Word32, u32>::new(TryChangeOp::SUCCESS_VALUE),
                ),
                BranchHint::None,
            ),
            otherwise,
            rt::zeroed!(tuple_0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::projection::<
            0,
            Tuple<WordWithBits<N>, Word32>,
            N,
        >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), result)
    }

    #[inline]
    pub unsafe fn clamp_fast_call_argument<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        argument: index::V<Float64>,
        scalar_type: CTypeInfoType,
    ) -> OpIndex
    where
        U: GeneratingUnreachableOperations + NewBlock + CurrentBlock + Bind,
        SelectLoweringReducer<W>: ReduceSelect<(), (), (), (), (), ()>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32Constant
            + Float64LessThan
            + Float64Constant<X, Y, Z, T2_2, ()>
            + ReduceIfReachableFloatUnary<64, index::V<Float64>>
            + Resolve<Float64, f64, (), (), (), (), ()>
            + BranchAndBind
            + Float64IsNan
            + Phi<(), (), ()>
            + ReversibleFloat64ToInt32<X, Y, Z, T2>
            + ReversibleFloat64ToUint32<X, Y, Z, T2>
            + ReversibleFloat64ToInt64
            + ReduceIfReachableChange<Float64, FloatRepresentation, WordRepresentation, index::V<Float64>>
            + Goto,
        Self: Asm<U>,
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
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::conditional::<W>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Float64LessThan>::float64_less_than(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::new(min), ConstOrV::<Float64, f64>::from_v(argument))), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::conditional::<W>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Float64LessThan>::float64_less_than(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::from_v(argument), ConstOrV::<Float64, f64>::new(max))), argument, AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<X, Y, Z, T2_2, ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), max), BranchHint::None), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<X, Y, Z, T2_2, ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), min), BranchHint::None);
        rt::object!(
            Label<LabelBase<false, Float64>>,
            done = Label::<LabelBase<false, Float64>>::construct::<FastApiCallLoweringReducer<VariableReducer<T>>, U>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_round_ties_even(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            ConstOrV::<Float64, f64>::from_v(clamped),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto_if::<
            _,
            *const TupleConstOrV<ConstOrV<Float64, f64>>,
            TupleV<index::V<Float64>>,
            TupleConstOrV<ConstOrV<Float64, f64>>,
            (),
            V,
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            ConditionWithHint::new(
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Float64IsNan>::float64_is_nan(
                    rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                    rounded,
                ),
                BranchHint::None,
            ),
            done,
            &TupleConstOrV::<ConstOrV<Float64, f64>>::new_2(0.0),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_goto::<
            _,
            *const TupleConstOrV<ConstOrV<Float64, f64>>,
            TupleV<index::V<Float64>>,
            TupleConstOrV<ConstOrV<Float64, f64>>,
            (),
            V,
            V,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            done,
            &TupleConstOrV::<ConstOrV<Float64, f64>>::new(rounded),
        );
        let rounded_result =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::control_flow_helper_bind_float64(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        match scalar_type {
            c_type_info_type::INT32 => <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ReversibleFloat64ToInt32<X, Y, Z, T2>>::reversible_float64_to_int32(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::from_v(rounded_result)).base,
            c_type_info_type::UINT32 => <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ReversibleFloat64ToUint32<X, Y, Z, T2>>::reversible_float64_to_uint32(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::from_v(rounded_result)).base,
            c_type_info_type::INT64 => <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ReversibleFloat64ToInt64>::reversible_float64_to_int64(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::from_v(rounded_result)).base,
            c_type_info_type::UINT64 => AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::reversible_float64_to_uint64(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), ConstOrV::<Float64, f64>::from_v(rounded_result)).base,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn default_return_value<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
    ) -> index::V<Any>
    where
        U: Data + GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            HeapConstant<Undefined> + LoadRootRegister + Word32ConstantI32 + Float64Constant<Y, Z, T2, T2_2, ()> + Load,
        Self: Asm<U>,
        ReduceConstantContinuation<W>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, X, (), (), (), (), ()>
            + ReduceWith2Args<ConstantOpKind, Float32, OpIndex, X, (), (), (), (), ()>,
        EmitProjectionReducer<W>: WrapInTupleIfNeeded<ConstantOp>,
    {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)))),
            c_type_info_type::BOOL | c_type_info_type::INT32 | c_type_info_type::UINT32 => return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), 0)),
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_isize_isize::<W, X>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), 0));
                }
    // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<Y, Z, T2, T2_2, ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), 0.0));
            }
            c_type_info_type::FLOAT32 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_constant_f32::<W, EmitProjectionReducer<W>, U, ConstantOp, X>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), 0.0)),
            c_type_info_type::FLOAT64 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<Y, Z, T2, T2_2, ()>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)), 0.0)),
            c_type_info_type::POINTER => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root::<{ RootIndex::UndefinedValue as u16 }, Undefined>(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)))),
            c_type_info_type::ANY | c_type_info_type::SEQ_ONE_BYTE_STRING | c_type_info_type::V8_VALUE | c_type_info_type::API_OBJECT | c_type_info_type::UINT8 => {
                unreachable!();
            }
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn convert_return_value<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
        result: OpIndex,
    ) -> index::V<Any>
    where
        U: Data,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: HeapConstant<Undefined>
            + LoadRootRegister
            + Word32BitwiseAnd
            + ChangeInt64ToFloat64<W, X, Y, Z>
            + ReduceIfReachableChange<Word64, WordRepresentation, FloatRepresentation, index::V<Word64>>
            + Resolve<Word64, usize, (), (), (), (), ()>
            + Load,
        Self: Asm<U> + BuildAllocateJsExternalObject,
    {
        match (*CFunctionInfo::return_info(c_signature)).get_type() {
            c_type_info_type::VOID => {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::load_root::<
                        { RootIndex::UndefinedValue as u16 },
                        Undefined,
                    >(rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this))),
                );
            }
            c_type_info_type::BOOL => return index::V::from_v(<AssemblerOpInterface<
                ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            > as Word32BitwiseAnd>::word32_bitwise_and(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                ConstOrV::<Word32, u32>::from_op_index(result),
                ConstOrV::<Word32, u32>::new(0xFF),
            )),
            c_type_info_type::INT32
            | c_type_info_type::UINT32
            | c_type_info_type::FLOAT32
            | c_type_info_type::FLOAT64 => return index::V::from_op_index(result),
            c_type_info_type::INT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v(
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ChangeInt64ToFloat64<
                        W,
                        X,
                        Y,
                        Z,
                    >>::change_int64_to_float64(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(result),
                    ),
                );
            }
            c_type_info_type::UINT64 => {
                let repr = (*c_signature).get_int64_representation();
                if matches!(repr, Int64Representation::BigInt) {
                    return index::V::from_op_index(result);
                }
                // DCHECK_EQ(repr, CFunctionInfo::Int64Representation::kNumber);
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::change_uint64_to_float64(
                        rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(result),
                    ),
                );
            }
            c_type_info_type::POINTER => {
                return index::V::from_v(<Self as BuildAllocateJsExternalObject>::build_allocate_js_external_object(
                    this,
                    index::V::<Word64>::from_op_index(result),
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
    pub unsafe fn wrap_fast_call<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: index::V<LazyFrameState>,
        context: index::V<Context>,
        arguments: ConstVector<OpIndex>,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ExternalConstant<W, X, Z, T2_4, ()> + BitcastHeapObjectToWordPtr<W, X, Z, T2> + IntPtrConstant + Store,
        Self: Asm<U>,
        U: GeneratingUnreachableOperations,
        UniformReducerAdapter<Y>: ReduceCall<ConstVector<OpIndex>, T2_2, T2_3>,
    {
        // CPU profiler support.
        let target_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::isolate_field::<W, X, Z, T2_4, ()>(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                IsolateFieldId::FastApiCallTarget,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            target_address,
            callee,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        let context_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::isolate_field::<W, X, Z, T2_4, ()>(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                IsolateFieldId::Context,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            context_address,
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as BitcastHeapObjectToWordPtr<
                W,
                X,
                Z,
                T2,
            >>::bitcast_heap_object_to_word_ptr(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
                index::V::<HeapObject>::from_v(context),
            )
            .base,
            MemoryRepresentation::uint_ptr(),
            0,
        );
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::call_lazy_frame_state::<
            AnyOrNone,
            Y,
            T2_2,
            T2_3,
        >(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            index::V::from_op_index(callee),
            OptionalV::from_v(frame_state),
            arguments,
            descriptor,
            OpEffects::new().can_call_anything(),
        )
        .base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::store_off_heap(
            rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
            target_address,
            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as IntPtrConstant>::int_ptr_constant(
                rt::base_after::<AssemblerData, _, _>(<Self as Asm<U>>::asm(this)),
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

impl
    FastApiCallLoweringReducer<
        VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>,
    >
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
        // DCHECK_EQ(c_arg_count, arguments.size());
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            RegisterRepresentation::from_c_type_info(
                *CFunctionInfo::return_info(c_signature),
                (*c_signature).get_int64_representation(),
            )
            .base,
        );
        let callee = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            ConstantOp,
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL),
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            SmallVector::push_back(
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
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder::add_return(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    size,
                    align,
                    false,
                )
                .base;
                // isolate
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    stack_slot,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::isolate_address()
                    ),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::adapt_local_argument::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        TaggedBitcastOp,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_argument)
                    .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                SmallVector::push_back(args, stack_slot);
                SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                    SignatureBuilder::get(&raw const builder),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                ptr::null(),
            );
            let c_call_result =
                Self::wrap_fast_call::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    TaggedBitcastOp,
                    (),
                    (),
                    ConstantOp,
                >(
                    this, call_descriptor, callee, frame_state, context, vector_of::<_, OpIndex>(args).to_vector()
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::isolate_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), IsolateFieldId::Exception
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(exception), V::<MaybeObject>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer_the_hole_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::True), trigger_exception, rt::zeroed!(tuple_0));
            let fast_call_result = Self::convert_return_value::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                List1,
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ChangeOp,
            >(this, c_signature, c_call_result);
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                result,
                fast_call_result.base,
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1,
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE),
            );
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                trigger_exception,
                SourceLocation::current_if_debug(),
            )
            .parts();
            if frame_state.base.valid() {
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_runtime_lazy_frame_state::<
                    PropagateException,
                    Object,
                    { PropagateException::FUNCTION as i32 },
                    { PropagateException::CAN_TRIGGER_LAZY_DEOPT },
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    OptionalV::from_v(frame_state),
                    context,
                    &NoArguments { _empty: 0 },
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin =
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::smi_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Smi::from_int(WasmPropagateException::FUNCTION),
                    )
                    .base;
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_op_index(propagate_exception_builtin),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    ConstVector::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create::<
                        { WasmPropagateException::FUNCTION },
                        { WasmPropagateException::NEEDS_FRAME_STATE },
                    >(
                        StubCallMode::CallBuiltinPointer,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                        LazyDeoptOnThrow::new(false),
                        false,
                    ),
                    WasmPropagateException::EFFECTS,
                );
            }
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::unreachable::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                UnreachableOp,
                (),
                (),
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        }
        let is_bound_147 =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), handle_error, SourceLocation::current_if_debug()
            )
            .parts()
            .0;
        if is_bound_147 {
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::set_variable::<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                result,
                Self::default_return_value::<
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    List1,
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    (),
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                    EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                    ConstantOp,
                >(this, c_signature)
                .base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                _,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1,
                List1,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE),
            );
        }
        let state =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            state.base,
            VariableReducer::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
            >::get_variable(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result),
        )
        .base
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label<LabelBase_2<false>>,
    ) -> OpIndex {
        let flags = arg_type.get_flags();
        if (flags & c_type_info_flags::ENFORCE_RANGE_BIT) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::try_truncate_float64_to_int32::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TryChangeOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1>(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                c_type_info_type::UINT32 => {
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::try_truncate_float64_to_uint32::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TryChangeOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1>(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                c_type_info_type::INT64 => {
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::try_truncate_float64_to_int64::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TryChangeOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1>(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                c_type_info_type::UINT64 => {
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::try_truncate_float64_to_uint64::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TryChangeOp, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<_, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, List1>(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                _ => {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), handle_error, rt::zeroed!(tuple_0)
                    );
                    argument
                }
            }
        } else if (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            Self::clamp_fast_call_argument::<
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                List1,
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
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ChangeOp,
                ConstantOp,
            >(this, V::from_op_index(argument), arg_type.get_type())
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => {
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::adapt_local_argument::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        TaggedBitcastOp,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument)
                    )
                    .base
                }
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
                        if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::float32_is_finite(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_0));
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Float64, f64>::from_op_index(argument));
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::float32_is_finite(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::None), handle_error, rt::zeroed!(tuple_0));
                    }
                    result.base
                }
                c_type_info_type::FLOAT64 => {
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::float64_is_finite(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument)), BranchHint::None), handle_error, rt::zeroed!(tuple_0));
                    }
                    argument
                }
                c_type_info_type::POINTER => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    rt::object!(
                        Label<LabelBase<false, Word64>>,
                        done = Label::<LabelBase<false, Word64>>::construct::<
                            FastApiCallLoweringReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                                    >,
                                >,
                            >,
                            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if the value is null.
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1, List1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_op_index(argument), V::<MaybeObject>::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::False), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0));
                    // Check that the value is a JSExternalObject.
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::tagged_equal_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_map_field::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, LoadExternalPointerOp, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument), SharedFlag::new(false))), V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<{ RootIndex::ExternalMap as u16 }, Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::None), handle_error, rt::zeroed!(tuple_0));
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1, List1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(V::<HeapObject>::cast_op_index(argument)), &AccessBuilder::for_js_external_object_value())));
                    let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_map_field::<
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                        AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                        LoadExternalPointerOp,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::from_v(argument_obj),
                        SharedFlag::new(false),
                    );
                    let instance_type = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_instance_type_field_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), map);
                    let encoding =
                        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(instance_type),
                            ConstOrV::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK),
                        );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if_not::<_, tuple_0, tuple_0, tuple_0, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word32_equal_variable_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(encoding), ConstOrV::new(SEQ_ONE_BYTE_STRING_TAG)), BranchHint::None), handle_error, rt::zeroed!(tuple_0));
                    let length_in_bytes = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_field_select_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(argument_obj), &AccessBuilder::for_string_length());
                    let data_ptr = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::get_element_start_pointer::<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>, AssemblerDataViewLoweringReducerFastApiCallLoweringReducer, TaggedBitcastOp>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), argument_obj, &AccessBuilder::for_seq_one_byte_string_character());
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::stack_slot(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        size,
                        align,
                        false,
                    )
                    .base;
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        stack_slot,
                        data_ptr.base,
                        MemoryRepresentation::uint_ptr(),
                        0,
                    );
                    AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
    pub unsafe fn build_allocate_js_external_object(this: *mut Self, pointer: V<Word64>) -> V<HeapObject> {
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            done = Label::<LabelBase<false, HeapObject>>::construct::<
                FastApiCallLoweringReducer<
                    VariableReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                    >,
                >,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the pointer is a null pointer.
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto_if::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::word_ptr_equal_fast_api_call_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(pointer), ConstOrV::new(0)), BranchHint::None), done, &TupleV::<V<HeapObject>>::from_value_2::<_, Null>(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))));
        let mut external = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::allocate::<
            HeapObject,
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
            (),
            (),
            (),
            (),
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::from_v(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
                { RootIndex::ExternalMap as u16 },
                Map,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))),
        );
        let empty_fixed_array = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::load_root::<
            { RootIndex::EmptyFixedArray as u16 },
            FixedArray,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::from_v(empty_fixed_array),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_elements(),
            V::from_v(empty_fixed_array),
        );
        let isolate_ptr =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
                (),
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::isolate_address());
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
            1,
            2,
        );
        SignatureBuilder::add_return(&raw mut builder, MachineType::Uint32());
        SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
        SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry =
            AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::external_constant::<
                AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer,
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>,
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer,
                ConstantOp,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
            );
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
            SignatureBuilder::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list::of(&[isolate_ptr, pointer.base]),
            TSCallDescriptor::create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                AssemblerDataViewLoweringReducerFastApiCallLoweringReducer::graph_zone(Self::asm(this)),
                ptr::null(),
            ),
            OpEffects::new().can_call_anything(),
        )
        .base;
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_external_object_pointer_handle(),
            V::from_op_index(handle),
        );
        AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_goto::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::from_value(AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::finish_initialization_emit_projection_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut external)));
        let result = AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<HeapObject>>,
            List1,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }
}

impl FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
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
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this)),
        );
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).argument_count() as i32;
        // DCHECK_EQ(c_arg_count, arguments.size());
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            ConstantOp,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ExternalReference::create_usize(c_function.address, ExternalReferenceType::FAST_C_CALL),
        );
        rt::object!(SmallVector<OpIndex, 16>, args = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
            SmallVector::push_back(
                args,
                Self::adapt_fast_call_argument(this, *arguments.index(i as usize), type_, handle_error),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::generating_unreachable_operations(Self::asm(this))
        {
            let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).has_options() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder::add_return(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::return_info(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::argument_info(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder::add_param(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).has_options() {
                let align = align_of::<FastApiCallbackOptions>() as i32;
                let size = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::stack_slot_graph_visitor(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        size,
                        align,
                        false,
                    )
                    .base;
                // isolate
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    stack_slot,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::isolate_address()
                    ),
                    MemoryRepresentation::uint_ptr(),
                    offset_of!(FastApiCallbackOptions, isolate) as i32,
                );
                // data = data_argument
                let data_argument_to_pass =
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::adapt_local_argument::<
                        (),
                        (),
                        (),
                        (),
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), data_argument)
                    .base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data);
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    stack_slot,
                    data_argument_to_pass,
                    MemoryRepresentation::uint_ptr(),
                    data_offset as i32,
                );
                SmallVector::push_back(args, stack_slot);
                SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::create(
                Linkage::get_simplified_c_descriptor(
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                    SignatureBuilder::get(&raw const builder),
                    <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(if frame_state.base.valid() {
                        CallDescriptorFlag::NeedsFrameState
                    } else {
                        CallDescriptorFlag::NoFlags
                    }),
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
                ),
                CanThrow::new(true),
                LazyDeoptOnThrow::new(false),
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                ptr::null(),
            );
            let c_call_result =
                Self::wrap_fast_call::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    List1MachineLoweringReducer,
                    (),
                    (),
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    (),
                    (),
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    (),
                >(
                    this, call_descriptor, callee, frame_state, context, vector_of::<_, OpIndex>(args).to_vector()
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
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::isolate_field::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), IsolateFieldId::Exception
                    ),
                    LoadOpKind::raw_aligned(),
                    MemoryRepresentation::any_uncompressed_tagged(),
                    0,
                ));
            goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v(exception), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root_by_pointer_the_hole_value(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::True), trigger_exception);
            let fast_call_result = Self::convert_return_value::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
                _,
                _,
                _,
                _,
            >(this, c_signature, c_call_result);
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result, fast_call_result.base);
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                _,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1MachineLoweringReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::SUCCESS_VALUE),
            );
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                trigger_exception,
                SourceLocation::current_if_debug(),
            )
            .parts();
            if frame_state.base.valid() {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_runtime_lazy_frame_state::<
                    PropagateException,
                    Object,
                    { PropagateException::FUNCTION as i32 },
                    { PropagateException::CAN_TRIGGER_LAZY_DEOPT },
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    OptionalV::from_v(frame_state),
                    context,
                    &NoArguments { _empty: 0 },
                    LazyDeoptOnThrow::new(false),
                );
            } else {
                let propagate_exception_builtin = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::smi_constant_data_view_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Smi::from_int(WasmPropagateException::FUNCTION)).base;
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::from_op_index(propagate_exception_builtin),
                    OptionalV::from_index_op_index(OpIndex::invalid()),
                    ConstVector::new(),
                    BuiltinCallDescriptorDescriptor::<WasmPropagateException>::create::<
                        { WasmPropagateException::FUNCTION },
                        { WasmPropagateException::NEEDS_FRAME_STATE },
                    >(
                        StubCallMode::CallBuiltinPointer,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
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
                UnreachableOp,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        }
        let is_bound_147 =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
                _,
                TupleBool,
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)), handle_error, SourceLocation::current_if_debug()
            )
            .parts()
            .0;
        if is_bound_147 {
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
                    (),
                    (),
                    (),
                    (),
                >(this, c_signature)
                .base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `FAILURE_VALUE` properly.
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                _,
                *const TupleConstOrV<ConstOrV<Word32, u32>>,
                TupleV<V<Word32>>,
                TupleConstOrV<ConstOrV<Word32, u32>>,
                (),
                List1MachineLoweringReducer,
                List1MachineLoweringReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                done,
                &TupleConstOrV::<ConstOrV<Word32, u32>>::new_2(FastApiCallOp::FAILURE_VALUE),
            );
        }
        let state =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word32(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            state.base,
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                result,
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn checked_word32(
        this: *mut Self,
        result: V<Word32Pair>,
        otherwise: *mut Label<LabelBase_2<false>>,
    ) -> V<Word32> {
        let result_state = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection::<1, _, 32>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            result,
        );
        goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(result_state), ConstOrV::new(TryChangeOp::SUCCESS_VALUE)), BranchHint::None), otherwise);
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::projection_wasm_lowering_reducer(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            result,
        )
    }

    #[inline]
    pub unsafe fn adapt_fast_call_argument(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut Label<LabelBase_2<false>>,
    ) -> OpIndex {
        let flags = arg_type.get_flags();
        if (flags & c_type_info_flags::ENFORCE_RANGE_BIT) != 0 {
            match arg_type.get_type() {
                c_type_info_type::INT32 => {
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::try_truncate_float64_to_int32::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, TryChangeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked_word32(this, result, handle_error).base
                }
                c_type_info_type::UINT32 => {
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::try_truncate_float64_to_uint32::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, TryChangeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked_word32(this, result, handle_error).base
                }
                c_type_info_type::INT64 => {
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::try_truncate_float64_to_int64::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, TryChangeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<
                        _,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, result, handle_error)
                    .base
                }
                c_type_info_type::UINT64 => {
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::try_truncate_float64_to_uint64::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, TryChangeOp, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument));
                    Self::checked::<
                        _,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        List1MachineLoweringReducer,
                    >(this, result, handle_error)
                    .base
                }
                _ => {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), handle_error, rt::zeroed!(tuple_0)
                    );
                    argument
                }
            }
        } else if (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            Self::clamp_fast_call_argument::<
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                List1MachineLoweringReducer,
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                >,
                (),
                (),
                (),
                (),
                (),
            >(this, V::from_op_index(argument), arg_type.get_type())
        } else {
            match arg_type.get_type() {
                c_type_info_type::V8_VALUE => {
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::adapt_local_argument::<
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument)
                    )
                    .base
                }
                c_type_info_type::FLOAT32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if eq(
                        (*Operation::outputs_rep(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::get(
                            Self::asm(this),
                            argument,
                        ))
                        .index(0))
                        .base,
                        RegisterRepresentation::float32().base,
                    ) {
                        if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                            goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_is_finite(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument)), BranchHint::None), handle_error);
                        }
                        return argument;
                    }
                    let result =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::truncate_float64_to_float32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Float64, f64>::from_op_index(argument),
                        );
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_is_finite(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
                    if (flags & c_type_info_flags::IS_RESTRICTED_BIT) != 0 {
                        goto_if_not!(
                            this,
                            ConditionWithHint::new(
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_is_finite(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::from_op_index(argument)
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
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    rt::object!(
                        Label<LabelBase<false, Word64>>,
                        done = Label::<LabelBase<false, Word64>>::construct::<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(
                            this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug()
                        )
                    );
                    // Check if the value is null.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_op_index(argument), V::<MaybeObject>::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::False), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::from_i32(0));
                    // Check that the value is a JSExternalObject.
                    goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::tagged_equal_machine_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_op_index(argument), SharedFlag::new(false))), V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root::<{ RootIndex::ExternalMap as u16 }, Map>(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))), BranchHint::None), handle_error);
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleConstOrV<ConstOrV<Word64, usize>>, TupleV<V<Word64>>, TupleConstOrV<ConstOrV<Word64, usize>>, (), List1MachineLoweringReducer, List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleConstOrV::<ConstOrV<Word64, usize>>::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field_graph_visitor(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<Object>::from_v(V::<HeapObject>::cast_op_index(argument)), &AccessBuilder::for_js_external_object_value())));
                    let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_word64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()).parts().1;
                    result.base
                }
                c_type_info_type::SEQ_ONE_BYTE_STRING => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
                        _,
                        tuple_0,
                        tuple_0,
                        tuple_0,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConditionWithHint::new(
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is_smi(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                V::from_op_index(argument),
                            ),
                            BranchHint::None,
                        ),
                        handle_error,
                        rt::zeroed!(tuple_0),
                    );
                    let argument_obj = V::<HeapObject>::cast_op_index(argument);
                    let map = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_map_field_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::from_v(argument_obj), SharedFlag::new(false));
                    let instance_type =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_instance_type_field(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            map,
                        );
                    let encoding = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_bitwise_and_wasm_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(instance_type), ConstOrV::new(IS_NOT_STRING_MASK | STRING_REPRESENTATION_AND_ENCODING_MASK));
                    goto_if_not!(this, ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word32_equal_js_generic_lowering_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(encoding), ConstOrV::new(SEQ_ONE_BYTE_STRING_TAG)), BranchHint::None), handle_error);
                    let length_in_bytes =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_field_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::from_v(argument_obj),
                            &AccessBuilder::for_string_length(),
                        );
                    let data_ptr =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::get_element_start_pointer::<
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            argument_obj,
                            &AccessBuilder::for_seq_one_byte_string_character(),
                        );
                    let align = align_of::<FastOneByteString>() as i32;
                    let size = size_of::<FastOneByteString>() as i32;
                    let stack_slot =
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::stack_slot_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            size,
                            align,
                            false,
                        )
                        .base;
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        stack_slot,
                        data_ptr.base,
                        MemoryRepresentation::uint_ptr(),
                        0,
                    );
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::store_off_heap(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
    pub unsafe fn build_allocate_js_external_object(this: *mut Self, pointer: V<Word64>) -> V<HeapObject> {
        rt::object!(
            Label<LabelBase<false, HeapObject>>,
            done = Label::<LabelBase<false, HeapObject>>::construct::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Check if the pointer is a null pointer.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::word_ptr_equal_string_escape_analysis_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(pointer), ConstOrV::new(0)), BranchHint::None), done, &TupleV::<V<HeapObject>>::from_value_2::<_, Null>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))));
        let mut external = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::allocate::<
            HeapObject,
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::new(size_of::<JSExternalObject>()),
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            V::from_v(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root::<
                { RootIndex::ExternalMap as u16 },
                Map,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))),
        );
        let empty_fixed_array = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::load_root::<
            { RootIndex::EmptyFixedArray as u16 },
            FixedArray,
        >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_properties_or_hash(),
            V::from_v(empty_fixed_array),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_object_elements(),
            V::from_v(empty_fixed_array),
        );
        let isolate_ptr =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ConstantOp,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ExternalReference::isolate_address());
        let mut builder = SignatureBuilder::<MachineSignature, MachineType>::new(
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
            1,
            2,
        );
        SignatureBuilder::add_return(&raw mut builder, MachineType::Uint32());
        SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
        SignatureBuilder::add_param(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry =
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::external_constant::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                ConstantOp,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
            );
        let call_descriptor = Linkage::get_simplified_c_descriptor(
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
            SignatureBuilder::get(&raw const builder),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
        );
        let handle = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call::<AnyOrNone>(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::from_op_index(allocate_and_initialize_young_external_pointer_table_entry),
            initializer_list::of(&[isolate_ptr, pointer.base]),
            TSCallDescriptor::create(
                call_descriptor,
                CanThrow::new(false),
                LazyDeoptOnThrow::new(false),
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::graph_zone(Self::asm(this)),
                ptr::null(),
            ),
            OpEffects::new().can_call_anything(),
        )
        .base;
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::initialize_field_field_access(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            &raw mut external,
            &AccessBuilder::for_js_external_object_pointer_handle(),
            V::from_op_index(handle),
        );
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, TupleV<V<HeapObject>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::from_value(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::finish_initialization_select_lowering_reducer_heap_object(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut external)));
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<HeapObject>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result
    }
}

rt::forward!(FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>> as Asm<AssemblerDataViewLoweringReducerFastApiCallLoweringReducer>: asm(this: *mut Self) -> *mut AssemblerDataViewLoweringReducerFastApiCallLoweringReducer = Self::asm);
rt::forward!(FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = Self::asm);

pub trait Float64LessThan: Sized {
    unsafe fn float64_less_than(
        this: *mut Self,
        left: ConstOrV<Float64, f64>,
        right: ConstOrV<Float64, f64>,
    ) -> V<Word32>;
}

pub trait Float64IsNan: Sized {
    unsafe fn float64_is_nan(this: *mut Self, input: V<Float64>) -> V<Word32>;
}

pub trait ReversibleFloat64ToInt32<T, U, V, W>: Sized {
    unsafe fn reversible_float64_to_int32(this: *mut Self, input: ConstOrV<Float64, f64>) -> index::V<Word32>;
}

pub trait ReversibleFloat64ToUint32<T, U, V, W>: Sized {
    unsafe fn reversible_float64_to_uint32(this: *mut Self, input: ConstOrV<Float64, f64>) -> index::V<Word32>;
}

pub trait ReversibleFloat64ToInt64: Sized {
    unsafe fn reversible_float64_to_int64(this: *mut Self, input: ConstOrV<Float64, f64>) -> V<Word64>;
}

pub trait Word32BitwiseAnd: Sized {
    unsafe fn word32_bitwise_and(
        this: *mut Self,
        left: ConstOrV<Word32, u32>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word32>;
}

pub trait ChangeInt64ToFloat64<T, U, V, W>: Sized {
    unsafe fn change_int64_to_float64(this: *mut Self, input: ConstOrV<Word64, usize>) -> index::V<Float64>;
}

pub trait BuildAllocateJsExternalObject: Sized {
    unsafe fn build_allocate_js_external_object(this: *mut Self, pointer: V<Word64>) -> V<HeapObject>;
}

rt::forward!(FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerFastApiCallLoweringReducer>>> as BuildAllocateJsExternalObject: build_allocate_js_external_object(this: *mut Self, pointer: V<Word64>) -> V<HeapObject> = Self::build_allocate_js_external_object);
rt::forward!(FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer> as BuildAllocateJsExternalObject: build_allocate_js_external_object(this: *mut Self, pointer: V<Word64>) -> V<HeapObject> = Self::build_allocate_js_external_object);

pub trait IntPtrConstant: Sized {
    unsafe fn int_ptr_constant(this: *mut Self, value: isize) -> V<Word64>;
}
