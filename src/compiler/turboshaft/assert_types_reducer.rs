// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::opaque::CanThrowTag;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterface, Construct, Destroy, EmitProjectionReducer,
    GraphEmitterAssertTypesReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrVWord32, ConstOrVWord64, LazyFrameState, OpIndex, V};
use crate::src::compiler::turboshaft::operations::{OperationT, OutputsRep};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::type_inference_reducer::{TypeInferenceReducerAssembler, can_be_typed};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    New, ReduceInputGraph, UniformReducerAdapterAssemblerAssertTypesReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::turboshaft_types::TurboshaftType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertTypesReducer {
    pub base: UniformReducerAdapterAssemblerAssertTypesReducer,
    pub isolate: *mut Isolate,
    /// We cannot emit type assertions in graphs that have lowered fast api
    /// calls that can throw, because a call to the type assertion builtin could
    /// be emitted between the throwing call and the branch to the handler. This
    /// will violate checks that we are not crossing runtime boundaries while an
    /// exception is still pending.
    pub type_assertions_allowed: bool,
}

impl AssertTypesReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UniformReducerAdapterAssemblerAssertTypesReducer::construct::<
            (),
            AssemblerAssertTypesReducer,
            (),
            AssemblerAssertTypesReducer,
            (),
        >(this as *mut UniformReducerAdapterAssemblerAssertTypesReducer);
        (*this).isolate = PipelineData::isolate(AssemblerAssertTypesReducer::data(Self::asm(this)));
        (*this).type_assertions_allowed =
            !PipelineData::graph_has_lowered_fast_api_calls(AssemblerAssertTypesReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapterAssemblerAssertTypesReducer::destroy(
            this as *mut UniformReducerAdapterAssemblerAssertTypesReducer,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn no_context_constant(this: *mut Self) -> TaggedSmi { Smi::from_int(Context::NO_CONTEXT) }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_2<Op: Copy, Continuation: Copy, const N: u8>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()>
            + New<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>>,
        Op: OutputsRep,
    {
        let og_index =
            <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
                &mut <Continuation as New<
                    EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>,
                >>::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !can_be_typed::<Op>(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Op>::is_block_terminator::<N>() {
            return og_index;
        }
        let reps = <Op as OutputsRep>::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducerAssembler::get_input_graph_type(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut TypeInferenceReducerAssembler,
                ig_index,
            );
            Self::insert_type_assert(this, *reps.index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<Op: Copy, Continuation: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()>
            + New<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>>,
    {
        let og_index =
            <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
                &mut <Continuation as New<
                    EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>,
                >>::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>
                ),
                ig_index,
                operation,
            );
        // Constants are constant by definition, so asserting their types doesn't
        // seem super useful. Additionally, they can appear before Parameters in
        // the graph, which leads to issues because asserting their types requires
        // inserting a Call in the graph, which can overwrite the value of
        // Parameters.
        og_index
    }

    #[inline]
    pub unsafe fn insert_type_assert(this: *mut Self, rep: RegisterRepresentation, value: OpIndex, type_: *const Type) {
        if !(*this).type_assertions_allowed {
            return;
        }
        if Type::is_none(type_) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::unreachable(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
            );
            return;
        }
        if Type::is_any(type_) {
            // Ignore any typed for now.
            return;
        }
        let generate_builtin_call = InsertTypeAssertClosure { this_: this };
        match rep.value() {
            RegisterRepresentationEnum::Word32 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::<OpIndex> { __begin: &[value] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 0>(
                        t.p(),
                        actual_value_indices,
                    );
                    InsertTypeAssertClosure::call(
                        &raw const generate_builtin_call,
                        builtin::CheckTurboshaftWord32Type,
                        value,
                        t.live(),
                        type_,
                    );
                }
            }
            RegisterRepresentationEnum::Word64 => {
                let value_high = AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::truncate_word64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::word64_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>, ConstOrVWord64::from_op_index(value), ConstOrVWord32::new(32)))).base;
                let value_low =
                    AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::truncate_word64_to_word32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                        ConstOrVWord64::from_op_index(value),
                    )
                    .base;
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::<OpIndex> { __begin: &[value_high, value_low] as *const [OpIndex; 2] as *const OpIndex, __size: 2 }, rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 0>(
                        t.p(),
                        actual_value_indices,
                    );
                    InsertTypeAssertClosure::call(
                        &raw const generate_builtin_call,
                        builtin::CheckTurboshaftWord64Type,
                        value,
                        t.live(),
                        type_,
                    );
                }
            }
            RegisterRepresentationEnum::Float32 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::<OpIndex> { __begin: &[value] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 0>(
                        t.p(),
                        actual_value_indices,
                    );
                    InsertTypeAssertClosure::call(
                        &raw const generate_builtin_call,
                        builtin::CheckTurboshaftFloat32Type,
                        value,
                        t.live(),
                        type_,
                    );
                }
            }
            RegisterRepresentationEnum::Float64 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::<OpIndex> { __begin: &[value] as *const [OpIndex; 1] as *const OpIndex, __size: 1 }, rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 0>(
                        t.p(),
                        actual_value_indices,
                    );
                    InsertTypeAssertClosure::call(
                        &raw const generate_builtin_call,
                        builtin::CheckTurboshaftFloat64Type,
                        value,
                        t.live(),
                        type_,
                    );
                }
            }
            RegisterRepresentationEnum::Tagged
            | RegisterRepresentationEnum::Compressed
            | RegisterRepresentationEnum::Simd128
            | RegisterRepresentationEnum::Simd256 => {
                // TODO(nicohartmann@): Handle remaining cases.
            }
        }
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }
}

impl Construct<(), (), (), (), (), ()> for AssertTypesReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { AssertTypesReducer::construct(this) }
}

impl Destroy for AssertTypesReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AssertTypesReducer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertTypeAssertClosure {
    pub this_: *mut AssertTypesReducer,
}

impl InsertTypeAssertClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        builtin: Builtin,
        original_value: OpIndex,
        actual_value_indices: *mut SmallVector<OpIndex, 6>,
        type_: *const Type,
    ) {
        let op_id = Smi::from_int(original_value.id() as i32);
        // Add expected type and operation id.
        let expected_type = Type::allocate_on_heap(type_, AssertTypesReducer::factory((*this).this_));
        <SmallVector<OpIndex, 6>>::push_back(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::heap_constant::<
                TurboshaftType,
                (),
                (),
                (),
            >(
                &raw mut (*AssertTypesReducer::asm((*this).this_)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                expected_type,
            )
            .base,
        );
        <SmallVector<OpIndex, 6>>::push_back(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::smi_constant(
                &raw mut (*AssertTypesReducer::asm((*this).this_)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                op_id,
            )
            .base,
        );
        <SmallVector<OpIndex, 6>>::push_back(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::smi_constant(
                &raw mut (*AssertTypesReducer::asm((*this).this_)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
                AssertTypesReducer::no_context_constant((*this).this_),
            )
            .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterAssertTypesReducer>>::call_builtin_builtin(
            &raw mut (*AssertTypesReducer::asm((*this).this_)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
            builtin,
            V::<LazyFrameState>::from_op_index(OpIndex::invalid()),
            Vector::<OpIndex>::with_data(
                <SmallVector<OpIndex, 6>>::data(actual_value_indices),
                <SmallVector<OpIndex, 6>>::size(actual_value_indices),
            ),
            StrongAlias::<CanThrowTag, bool>::from_move(false),
            (*(*this).this_).isolate,
        );
    }
}

pub trait ReduceInputGraphOperation<Op, Continuation, T, const N: u8, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, op: *const Op) -> OpIndex;
}

impl<Op: Copy, Continuation: Copy, const N: u8>
    ReduceInputGraphOperation<Op, Continuation, (), N, (), (), (), (), (), (), (), (), ()> for AssertTypesReducer
where
    Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()>
        + New<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducerAssembler>>>,
    Op: OutputsRep,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        AssertTypesReducer::reduce_input_graph_operation_2::<Op, Continuation, N>(this, ig_index, operation)
    }
}
