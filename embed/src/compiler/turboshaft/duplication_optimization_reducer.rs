// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/duplication-optimization-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/duplication_optimization_reducer.rs, or alone.

use super::*;

impl<Next: Copy> DuplicationOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn maybe_duplicate_cond<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        cond: *const Operation,
        input_idx: OpIndex,
        new_cond: *mut index::V<Word32>,
    ) -> bool
    where
        U: Get + CurrentBlock + InputGraph,
        DisableValueNumbering: New<Next, Self>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        Self: MaybeDuplicateShift<W>,
    {
        let comp = Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(cond);
        if !comp.is_null() {
            *new_cond = Self::maybe_sink_comparison::<T, U, V>(this, comp, input_idx);
            if (*new_cond).base.valid() {
                return true;
            }
        }
        if (*cond).saturated_use_count.is(1) {
            return false;
        }
        match (*cond).opcode {
            Opcode::Comparison => {
                *new_cond =
                    Self::maybe_duplicate_comparison::<U, T, V>(this, Operation::cast::<ComparisonOp>(cond), input_idx);
            }
            Opcode::WordBinop => {
                *new_cond = index::V::<Word32>::from_op_index(Self::maybe_duplicate_word_binop::<U, T, V>(
                    this,
                    Operation::cast::<WordBinopOp>(cond),
                    input_idx,
                ));
            }
            Opcode::Shift => {
                *new_cond = index::V::<Word32>::from_op_index(<Self as MaybeDuplicateShift<W>>::maybe_duplicate_shift(
                    this,
                    Operation::cast::<ShiftOp>(cond),
                    input_idx,
                ));
            }
            _ => return false,
        }
        (*new_cond).base.valid()
    }
}

impl
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                List1GraphVisitor,
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            >(this, cond, BranchOp::condition(branch).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::branch_word32_4::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), new_cond, GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph((Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>, (*branch).if_true), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph((Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this) as *const u8).add(size_of::<AssemblerData>()) as *const GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>, (*branch).if_false), (*branch).hint);
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_branch_op_index_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            branch,
        ))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::input_graph(Self::asm::<
                    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                >(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                List1GraphVisitor,
                DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            >(this, cond, SelectOp::cond(select).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            return AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::select_any::<GrowableStacksReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), ConstOrV::<Word32, u32>::from_v(new_cond), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph_v::<Any, false, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), SelectOp::vtrue(select), -1), GraphVisitor::<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>::map_to_new_graph_v::<Any, false, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)), SelectOp::vfalse(select), -1), (*select).rep, (*select).hint, (*select).implem);
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_select_op_index_2::<
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
            StackCheckLoweringReducer<GrowableStacksReducer>,
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            ig_index.base,
            select,
        ))
    }
}

impl
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_input_graph_branch(this: *mut Self, ig_index: V<None_>, branch: *const BranchOp) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                BranchOp::condition(branch).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                MaglevAssertTypesReducer,
                AssemblerMaglevAssertTypesReducer,
                List1WasmJSLoweringReducer,
                MaglevAssertTypesReducer,
            >(this, cond, BranchOp::condition(branch).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            AssemblerOpInterfaceMaglevAssertTypesReducer::branch_word32_4::<
                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                new_cond,
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const GraphVisitor<MaglevAssertTypesReducer>,
                    (*branch).if_true,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph(
                    (Self::asm::<AssemblerMaglevAssertTypesReducer>(this) as *const u8).add(size_of::<AssemblerData>())
                        as *const GraphVisitor<MaglevAssertTypesReducer>,
                    (*branch).if_false,
                ),
                (*branch).hint,
            );
            return V::invalid();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_branch_op_index_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, AssemblerMaglevAssertTypesReducer>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, branch))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_select(this: *mut Self, ig_index: V<Any>, select: *const SelectOp) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let cond = Graph::get(
                AssemblerMaglevAssertTypesReducer::input_graph(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                SelectOp::cond(select).base,
            );
            let mut new_cond = V::<Word32>::new();
            if !Self::maybe_duplicate_cond::<
                MaglevAssertTypesReducer,
                AssemblerMaglevAssertTypesReducer,
                List1WasmJSLoweringReducer,
                MaglevAssertTypesReducer,
            >(this, cond, SelectOp::cond(select).base, &raw mut new_cond)
            {
                break 'no_change;
            }
            return AssemblerOpInterfaceMaglevAssertTypesReducer::select_any::<
                StoreStoreEliminationReducer<WasmJSLoweringReducer>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                ConstOrV::<Word32, u32>::from_v(new_cond),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v::<
                    Any,
                    false,
                    AssemblerMaglevAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    SelectOp::vtrue(select),
                    -1,
                ),
                GraphVisitor::<MaglevAssertTypesReducer>::map_to_new_graph_v::<
                    Any,
                    false,
                    AssemblerMaglevAssertTypesReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    SelectOp::vfalse(select),
                    -1,
                ),
                (*select).rep,
                (*select).hint,
                (*select).implem,
            );
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_select_op_index_2::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, MaglevAssertTypesReducer, StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>, ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, AssemblerMaglevAssertTypesReducer, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>, GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>, ig_index.base, select))
    }
}

impl<T: Copy, U: Copy>
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn maybe_duplicate_shift<V: Copy>(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex
    where
        T: InputGraph + Get,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableShift<Word, index::V<Word>> + Resolve<Word32, u32>,
    {
        if !Self::maybe_can_duplicate_generic_binop::<T, V>(
            this,
            input_idx,
            ShiftOp::left::<Word>(shift).base,
            ShiftOp::right(shift).base,
        ) {
            return OpIndex::invalid();
        }
        let _disable_gvn = rt::scoped(DisableValueNumbering::new::<T, U>(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_4(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            GraphVisitor::<V>::map_to_new_graph_v::<Word, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ShiftOp::left::<Word>(shift),
                -1,
            ),
            ConstOrV::<Word32, u32>::from_v(GraphVisitor::<V>::map_to_new_graph_v::<Word32, false, T>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                ShiftOp::right(shift),
                -1,
            )),
            (*shift).kind,
            (*shift).rep,
        )
        .base
    }
}

pub trait MaybeDuplicateShift<T>: Sized {
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex;
}

impl<T: Copy, U: Copy, V: Copy> MaybeDuplicateShift<V>
    for DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: InputGraph + Get,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableShift<Word, index::V<Word>> + Resolve<Word32, u32>,
{
    #[inline(always)]
    unsafe fn maybe_duplicate_shift(this: *mut Self, shift: *const ShiftOp, input_idx: OpIndex) -> OpIndex {
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::maybe_duplicate_shift::<V>(this, shift, input_idx)
    }
}
