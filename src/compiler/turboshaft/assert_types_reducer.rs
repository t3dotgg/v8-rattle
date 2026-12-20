// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::CanThrow;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterfaceAssertTypesReducer, EmitProjectionReducer,
    OutputsRep,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::index::{ConstOrV, LazyFrameState, OpIndex, V, Word32, Word64};
use crate::src::compiler::turboshaft::operations::OperationT;
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, RegisterRepresentationEnum};
use crate::src::compiler::turboshaft::type_inference_reducer::{TypeInferenceReducer, can_be_typed};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{ReduceInputGraphOperation, UniformReducerAdapter};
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
    pub base: UniformReducerAdapter<
        EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
    >,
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
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::construct::<(), (), AssemblerAssertTypesReducer, (), (), AssemblerAssertTypesReducer, ()>(
            this as *mut UniformReducerAdapter<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >,
        );
        (*this).isolate = PipelineData::isolate(AssemblerAssertTypesReducer::data(Self::asm(this)));
        (*this).type_assertions_allowed =
            !PipelineData::graph_has_lowered_fast_api_calls(AssemblerAssertTypesReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniformReducerAdapter::<
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
        >::destroy(
            this as *mut UniformReducerAdapter<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn no_context_constant(this: *mut Self) -> TaggedSmi { Smi::from_int(Context::NO_CONTEXT) }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_2<Op: Copy, Continuation: Copy, const N: u8, T: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, T, (), (), (), (), (), (), (), (), (), (), ()>
            + New<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >,
        Op: OutputsRep,
    {
        let og_index =
            <Continuation as ReduceInputGraph<Op, T, (), (), (), (), (), (), (), (), (), (), ()>>::reduce_input_graph(
                &mut <Continuation as New<
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                >>::new(
                    this as *mut EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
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
            let type_ = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::get_input_graph_type(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
        Continuation: ReduceInputGraphLoadRootRegisterOp<Op>
            + New<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >,
    {
        let og_index = <Continuation as ReduceInputGraphLoadRootRegisterOp<Op>>::reduce_input_graph(
            &mut <Continuation as New<
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
            >>::new(
                this as *mut EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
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
            AssemblerOpInterfaceAssertTypesReducer::unreachable_assert_types_reducer(rt::base_after::<
                AssemblerData,
                _,
                _,
            >(Self::asm(this)));
            return;
        }
        if Type::is_any(type_) {
            // Ignore any typed for now.
            return;
        }
        let generate_builtin_call = move |builtin: Builtin,
                                          original_value: OpIndex,
                                          actual_value_indices: *mut SmallVector<OpIndex, 6>,
                                          type_: *const Type| {
            let op_id = Smi::from_int(original_value.id() as i32);
            // Add expected type and operation id.
            let expected_type = Type::allocate_on_heap(type_, Self::factory(this));
            <SmallVector<OpIndex, 6>>::push_back(
                actual_value_indices,
                AssemblerOpInterfaceAssertTypesReducer::heap_constant_handle_2::<TurboshaftType>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    expected_type,
                )
                .base,
            );
            <SmallVector<OpIndex, 6>>::push_back(
                actual_value_indices,
                AssemblerOpInterfaceAssertTypesReducer::smi_constant_4::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), op_id)
                .base,
            );
            <SmallVector<OpIndex, 6>>::push_back(
                actual_value_indices,
                AssemblerOpInterfaceAssertTypesReducer::smi_constant_4::<
                    EmitProjectionReducer<
                        ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                    >,
                    TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), Self::no_context_constant(this)
                )
                .base,
            );
            AssemblerOpInterfaceAssertTypesReducer::call_builtin_builtin(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                builtin,
                V::<LazyFrameState>::from_op_index(OpIndex::invalid()),
                Vector::<OpIndex>::with_data(
                    <SmallVector<OpIndex, 6>>::data_mut(actual_value_indices),
                    <SmallVector<OpIndex, 6>>::size(actual_value_indices),
                ),
                CanThrow::new(false),
                (*this).isolate,
            );
        };
        match rep.value() {
            RegisterRepresentationEnum::Word32 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(
                        t.p(),
                        actual_value_indices,
                    );
                    generate_builtin_call(builtin::CheckTurboshaftWord32Type, value, t.live(), type_);
                }
            }
            RegisterRepresentationEnum::Word64 => {
                let value_high = AssemblerOpInterfaceAssertTypesReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(
                        AssemblerOpInterfaceAssertTypesReducer::word64_shift_right_logical(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word64, usize>::from_op_index(value),
                            ConstOrV::<Word32, u32>::new(32),
                        ),
                    ),
                )
                .base;
                let value_low = AssemblerOpInterfaceAssertTypesReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(value),
                )
                .base;
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value_high, value_low]), rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(
                        t.p(),
                        actual_value_indices,
                    );
                    generate_builtin_call(builtin::CheckTurboshaftWord64Type, value, t.live(), type_);
                }
            }
            RegisterRepresentationEnum::Float32 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(
                        t.p(),
                        actual_value_indices,
                    );
                    generate_builtin_call(builtin::CheckTurboshaftFloat32Type, value, t.live(), type_);
                }
            }
            RegisterRepresentationEnum::Float64 => {
                rt::object!(SmallVector<OpIndex, 6>, actual_value_indices = <SmallVector<OpIndex, 6>>::construct_with_init::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(initializer_list::of(&[value]), rt::zeroed!(allocator<OpIndex>)));
                {
                    rt::temp!(t, SmallVector<OpIndex, 6>);
                    <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>(
                        t.p(),
                        actual_value_indices,
                    );
                    generate_builtin_call(builtin::CheckTurboshaftFloat64Type, value, t.live(), type_);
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

rt::forward!(AssertTypesReducer as Construct<(), (), (), (), (), (), (), (), (), ()>: construct(this: *mut Self) = Self::construct);
rt::forward!(AssertTypesReducer as Destroy: destroy(this: *mut Self) = Self::destroy);

pub trait New<Next>: Sized {
    unsafe fn new(_this: *mut Next) -> Self;
}

pub trait ReduceInputGraph<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>: Sized {
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const T) -> OpIndex;
}

pub trait ReduceInputGraphLoadRootRegisterOp<T>: Sized {
    unsafe fn reduce_input_graph(this: *mut Self, ig_index: OpIndex, operation: *const T) -> OpIndex;
}

#[cfg(not(feature = "libv8.so"))]
impl<Op: Copy, Continuation: Copy, const N: u8, T: Copy>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        N,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AssertTypesReducer
where
    Continuation: ReduceInputGraph<Op, T, (), (), (), (), (), (), (), (), (), (), ()>
        + New<EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>>,
    Op: OutputsRep,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        AssertTypesReducer::reduce_input_graph_operation_2::<Op, Continuation, N, T>(this, ig_index, operation)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/assert_types_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
